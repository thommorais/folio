package ui

import (
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"sort"
	"strings"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type interviewView struct {
	a             *App
	r             route
	visit         int
	interview     domain.Interview
	session       domain.InterviewSession
	chosen        string
	showTerms     bool
	sending       bool
	confirmFinish bool
	err           string
	body          *fyne.Container
	footer        *fyne.Container
	ctx           context.Context
	cancel        context.CancelFunc
	timer         *time.Timer
	stopped       bool
}

func interviewPage(a *App, r route) (fyne.CanvasObject, func()) {
	body := kit.Column(24)
	ctx, cancel := context.WithCancel(context.Background())
	v := &interviewView{a: a, r: r, visit: a.visit, body: body, footer: kit.Column(0), ctx: ctx, cancel: cancel}
	a.shell.SetFooter(kit.Inset(kit.Symmetric(0, 24), kit.MaxWidth(kit.ContentMaxWidth, v.footer)))
	async(a, func() (domain.Interview, error) {
		data, err := loadTicket(a, r)
		if err != nil {
			return domain.Interview{}, err
		}
		if !data.found {
			return domain.Interview{}, domain.ErrNotFound
		}
		i, err := a.deps.Interviews.Current(ctx, data.ticket.ID)
		if err == nil && i.ProjectID != data.scope.project.ID {
			err = domain.ErrNotFound
		}
		return i, err
	}, func(i domain.Interview, err error) {
		if !a.current(v.visit) || v.stopped {
			return
		}
		if errors.Is(err, domain.ErrNotFound) {
			body.Add(kit.Column(12, kit.NewWrappedText("No interview yet.", kit.TextHeading), kit.NewLink("Back to the ticket", kit.TextBody, func() { a.navigate(r.withTicket(r.ticket)) })))
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		v.interview = i
		v.loadSession()
		v.render()
		v.schedule()
	})
	sendShortcut := &desktop.CustomShortcut{KeyName: fyne.KeyReturn, Modifier: fyne.KeyModifierSuper}
	controlShortcut := &desktop.CustomShortcut{KeyName: fyne.KeyReturn, Modifier: fyne.KeyModifierControl}
	a.window.Canvas().AddShortcut(sendShortcut, func(fyne.Shortcut) { v.send(false) })
	a.window.Canvas().AddShortcut(controlShortcut, func(fyne.Shortcut) { v.send(false) })
	return body, func() {
		v.stopped = true
		cancel()
		if v.timer != nil {
			v.timer.Stop()
		}
		a.window.Canvas().RemoveShortcut(sendShortcut)
		a.window.Canvas().RemoveShortcut(controlShortcut)
	}
}

func (v *interviewView) sessionKey() string {
	return fmt.Sprintf("interview.%x", sha256.Sum256([]byte(v.a.session.Email+"\x00"+v.interview.ID)))
}
func (v *interviewView) loadSession() {
	v.session = domain.InterviewSession{}
	if raw := v.a.fyne.Preferences().String(v.sessionKey()); raw != "" {
		if err := json.Unmarshal([]byte(raw), &v.session); err != nil {
			v.err = "Could not restore interview drafts: " + err.Error()
		}
	}
}
func (v *interviewView) save() {
	data, err := json.Marshal(v.session)
	if err != nil {
		v.err = err.Error()
		return
	}
	v.a.fyne.Preferences().SetString(v.sessionKey(), string(data))
}
func (v *interviewView) schedule() {
	if v.stopped || v.interview.FinishedAt != nil {
		return
	}
	v.timer = time.AfterFunc(2*time.Second, func() {
		fyne.Do(func() {
			if v.stopped || !v.a.current(v.visit) {
				return
			}
			async(v.a, func() (domain.Interview, error) { return v.a.deps.Interviews.Current(v.ctx, v.interview.IssueID) }, func(next domain.Interview, err error) {
				if v.stopped || !v.a.current(v.visit) {
					return
				}
				if err != nil {
					if v.a.handle(err) {
						return
					}
					v.err = err.Error()
					v.renderFooter()
				} else {
					changed := !reflect.DeepEqual(v.interview, next)
					if v.interview.ID != next.ID {
						v.interview = next
						v.loadSession()
						v.chosen = ""
					} else {
						v.interview = next
					}
					if changed {
						v.err = ""
						v.render()
					} else {
						v.renderFooter()
					}
				}
				v.schedule()
			})
		})
	})
}
func (v *interviewView) stage(change func()) {
	if v.interview.FinishedAt != nil {
		return
	}
	change()
	v.save()
	v.render()
}
func (v *interviewView) send(finish bool) {
	if v.sending || v.stopped || !v.a.current(v.visit) || !v.interview.CanSend(v.session.Sent, time.Now()) {
		return
	}
	actions := v.session.Actions(v.interview.State.Questions)
	if finish {
		if v.interview.OpenQuestions() > 0 || len(v.interview.State.Questions) == 0 {
			return
		}
		actions = append(actions, domain.InterviewAction{Type: "finish"})
	}
	if len(actions) == 0 {
		return
	}
	v.sending = true
	v.err = ""
	v.renderFooter()
	interview, pending := v.interview, v.session.Sent
	async(v.a, func() (domain.InterviewSend, error) {
		return v.a.deps.Interviews.Send(v.ctx, interview, pending, actions)
	}, func(sent domain.InterviewSend, err error) {
		v.sending = false
		if v.stopped || !v.a.current(v.visit) {
			return
		}
		if err != nil {
			if v.a.handle(err) {
				return
			}
			v.err = err.Error()
			v.renderFooter()
			return
		}
		for _, action := range actions {
			if action.Type == "finish" {
				continue
			}
			stage := v.session.Staged[action.Q]
			switch action.Type {
			case "answer", "defer", "reopen":
				if stage.Decision != nil && *stage.Decision == action {
					stage.Decision = nil
				}
			case "explore":
				stage.Explore = false
			case "thread":
				for index, text := range stage.Thread {
					if text == action.Text {
						stage.Thread = append(stage.Thread[:index], stage.Thread[index+1:]...)
						break
					}
				}
			}
			v.session.Staged[action.Q] = stage
		}
		v.session.Sent = &sent
		v.confirmFinish = false
		v.save()
		v.render()
	})
}

func (v *interviewView) render() {
	i := v.interview
	state := "waiting for you"
	if i.Handled > 0 {
		state += fmt.Sprintf(", handled #%d", i.Handled)
	}
	if i.AgentStatus == "working" {
		state = "agent working since " + i.AgentSince.Local().Format("3:04 PM")
	}
	if i.FinishedAt != nil {
		state = "finished"
	}
	terms := kit.NewButton(fmt.Sprintf("Terms (%d)", len(i.State.Terms)), func() { v.showTerms = !v.showTerms; v.render() })
	terms.Variant, terms.Sizing = kit.ButtonGhost, kit.ButtonSmall
	header := kit.Column(8, kit.NewLink("Back to the ticket", kit.TextSmall, func() { v.a.navigate(v.r.withTicket(v.r.ticket)) }), kit.LeadingRow(16, kit.NewWrappedText(i.Topic, kit.TextTitle), terms), kit.Wrap(16, dimmer(state), dimmer(fmt.Sprintf("%d of %d settled", len(i.State.Questions)-i.OpenQuestions(), len(i.State.Questions)))))
	questions := i.State.Questions
	selected := v.chosen
	if !containsQuestion(questions, selected) {
		selected = domain.FirstOpenQuestion(questions)
	}
	v.chosen = selected
	nav := kit.Column(12)
	rounds := map[int][]domain.Question{}
	order := []int{}
	for _, q := range questions {
		if _, ok := rounds[q.Round]; !ok {
			order = append(order, q.Round)
		}
		rounds[q.Round] = append(rounds[q.Round], q)
	}
	sort.Ints(order)
	for _, round := range order {
		label := fmt.Sprintf("Round %d", round)
		if round == order[len(order)-1] {
			label += " (current)"
		}
		nav.Add(dimmer(label))
		for _, q := range rounds[round] {
			mark := q.Status
			if stage := v.session.Staged[q.ID]; stage.Decision != nil || stage.Explore || len(stage.Thread) > 0 {
				mark = "staged"
			} else if sent := i.Pending(v.session.Sent); sent != nil {
				for _, action := range sent.Actions {
					if action.Q == q.ID {
						mark = "sending"
						break
					}
				}
			}
			row := kit.NewListRow(kit.Column(4, kit.NewWrappedText(q.Title, kit.TextBody), dimmer(q.ID+" · "+mark)), func() { v.chosen = q.ID; v.render() })
			if q.ID == selected {
				rowContent := kit.NewSurface(kit.ColorAccent, row)
				nav.Add(rowContent)
			} else {
				nav.Add(row)
			}
		}
	}
	if len(questions) == 0 {
		nav.Add(dimmer("No questions yet."))
	}
	main, discussion := kit.Column(24), kit.Column(24)
	if i.FinishedAt != nil {
		main.Add(kit.NewBox(actionHint("Finished "+i.FinishedAt.Local().Format(dateTimeLayout)+". The interview is closed."), kit.Uniform(12)))
	}
	if i.State.Note != "" {
		main.Add(actionHint(i.State.Note))
	}
	if v.showTerms {
		for _, term := range i.State.Terms {
			parts := []fyne.CanvasObject{sectionHeading(term.Term), actionHint(term.Def)}
			if len(term.Avoid) > 0 {
				parts = append(parts, actionHint("Avoid: "+strings.Join(term.Avoid, ", ")))
			}
			main.Add(kit.NewBox(kit.Column(8, parts...), kit.Uniform(12)))
		}
	}
	for _, q := range questions {
		if q.ID == selected {
			main.Add(v.questionCard(q))
			discussion.Add(v.discussion(q))
		}
	}
	if selected == "" {
		main.Add(actionHint("The agent has not posted a round yet."))
	}
	v.body.Objects = []fyne.CanvasObject{header, kit.NewDivider(), container.New(&interviewColumns{}, nav, main, discussion)}
	v.renderFooter()
	v.body.Refresh()
}

func containsQuestion(questions []domain.Question, id string) bool {
	for _, q := range questions {
		if q.ID == id {
			return true
		}
	}
	return false
}

func (v *interviewView) questionCard(q domain.Question) fyne.CanvasObject {
	locked := v.interview.FinishedAt != nil
	stage := v.session.Staged[q.ID]
	meta := []fyne.CanvasObject{dimmer(q.ID), dimmer(fmt.Sprintf("round %d", q.Round))}
	if len(q.Deps) == 0 {
		meta = append(meta, dimmer("root"))
	} else {
		meta = append(meta, dimmer("after"))
		for _, dep := range q.Deps {
			meta = append(meta, kit.NewLink(dep, kit.TextSmall, func() { v.chosen = dep; v.render() }))
		}
	}
	if q.Durable {
		meta = append(meta, dimmer("durable"))
	}
	if q.Updated {
		meta = append(meta, dimmer("recommendation updated"))
	}
	parts := []fyne.CanvasObject{kit.Column(8, kit.Wrap(12, meta...), kit.NewWrappedText(q.Title, kit.TextTitle))}
	if q.Body != "" {
		parts = append(parts, kit.NewMarkdownBody(q.Body))
	}
	rows := []fyne.CanvasObject{}
	selected := ""
	if q.Answer != nil {
		selected = q.Answer.Option
		if q.Answer.Kind == "accept" {
			selected = q.Rec.Option
		}
	}
	if stage.Decision != nil && stage.Decision.Type == "answer" {
		selected = stage.Decision.Option
		if stage.Decision.Kind == "accept" {
			selected = q.Rec.Option
		}
	}
	for _, option := range q.Options {
		text := option.Key + " · " + option.Text
		if option.Key == q.Rec.Option {
			text += " (recommended)"
		}
		row := kit.NewListRow(kit.NewWrappedText(text, kit.TextBody), nil)
		if !locked {
			row.OnTapped = func() {
				v.stage(func() {
					if stage.Decision != nil && stage.Decision.Type == "answer" && selected == option.Key {
						v.session.ClearDecision(q.ID)
						return
					}
					kind := "option"
					if option.Key == q.Rec.Option {
						kind = "accept"
					}
					v.session.StageDecision(q.ID, domain.InterviewAction{Type: "answer", Kind: kind, Option: option.Key})
				})
			}
		}
		if selected == option.Key {
			rows = append(rows, kit.NewSurface(kit.ColorAccent, row))
		} else {
			rows = append(rows, row)
		}
	}
	if len(rows) > 0 {
		parts = append(parts, kit.NewBorderedList(rows...))
	} else if q.Rec.Text != "" {
		accept := kit.NewButton("Accept", func() {
			v.stage(func() {
				v.session.StageDecision(q.ID, domain.InterviewAction{Type: "answer", Kind: "text", Text: q.Rec.Text})
			})
		})
		accept.Variant, accept.Sizing = kit.ButtonOutline, kit.ButtonSmall
		if locked {
			accept.Disable()
		}
		parts = append(parts, kit.NewBox(kit.Column(8, dimmer("Recommended"), kit.NewWrappedText(q.Rec.Text, kit.TextBody), accept), kit.Uniform(12)))
	}
	if q.Answer != nil && q.Answer.Kind == "text" {
		parts = append(parts, kit.NewBox(kit.Column(8, dimmer("Your answer"), kit.NewWrappedText(q.Answer.Text, kit.TextBody)), kit.Uniform(12)))
	}
	if q.Rec.Why != "" {
		parts = append(parts, kit.Column(4, dimmer("Why"), actionHint(q.Rec.Why)))
	}
	if stage.Decision != nil {
		line := "Staged: " + stage.Decision.Type
		if stage.Decision.Kind != "" {
			line += " " + stage.Decision.Kind
		}
		if stage.Decision.Option != "" {
			line += " " + stage.Decision.Option
		}
		if stage.Decision.Text != "" {
			line += " · " + stage.Decision.Text
		}
		parts = append(parts, kit.Column(4, kit.NewWrappedText(line, kit.TextBody), kit.NewLink("Clear", kit.TextSmall, func() { v.stage(func() { v.session.ClearDecision(q.ID) }) })))
	}
	if sent := v.interview.Pending(v.session.Sent); sent != nil {
		for _, action := range sent.Actions {
			if action.Q == q.ID && action.Type != "thread" {
				line := "Sent: " + action.Type + " " + action.Option + " " + action.Text
				parts = append(parts, actionHint(line+". Waiting for the agent."))
			}
		}
	}
	if !locked {
		draft := multiline(v.session.Drafts[q.ID].Text)
		draft.SetMinRowsVisible(3)
		draft.SetPlaceHolder("Your answer")
		draft.OnChanged = func(text string) { v.session.SetDraft(q.ID, "text", text); v.save() }
		stageAnswer := kit.NewButton("Stage answer", func() {
			if strings.TrimSpace(draft.Text) == "" {
				return
			}
			v.stage(func() {
				v.session.StageDecision(q.ID, domain.InterviewAction{Type: "answer", Kind: "text", Text: strings.TrimSpace(draft.Text)})
				v.session.SetDraft(q.ID, "text", "")
			})
		})
		stageAnswer.Variant, stageAnswer.Sizing = kit.ButtonOutline, kit.ButtonSmall
		parts = append(parts, kit.Column(8, draft, stageAnswer))
		action, label := "reopen", "Reopen"
		if q.Open() {
			action, label = "defer", "Defer"
		}
		deferButton := kit.NewButton(label, func() {
			v.stage(func() {
				if stage.Decision != nil && stage.Decision.Type == action {
					v.session.ClearDecision(q.ID)
				} else {
					v.session.StageDecision(q.ID, domain.InterviewAction{Type: action})
				}
			})
		})
		deferButton.Variant, deferButton.Sizing = kit.ButtonOutline, kit.ButtonSmall
		buttons := kit.Row(8, deferButton)
		if len(q.Options) > 0 {
			explore := kit.NewButton("Explore deeper", func() { v.stage(func() { v.session.ToggleExplore(q.ID) }) })
			explore.Variant, explore.Sizing = kit.ButtonGhost, kit.ButtonSmall
			if stage.Explore {
				explore.Text = "Explore staged"
			}
			buttons.Add(explore)
		}
		parts = append(parts, buttons)
	}
	return kit.Column(24, parts...)
}

func (v *interviewView) discussion(q domain.Question) fyne.CanvasObject {
	parts := []fyne.CanvasObject{}
	if q.Explore != nil {
		rows := []fyne.CanvasObject{kit.Columns([]int{1, 3, 3}, 12, dimmer("Option"), dimmer("Pros"), dimmer("Cons"))}
		for _, row := range q.Explore.Rows {
			rows = append(rows, kit.Columns([]int{1, 3, 3}, 12, dimmer(row.Option), actionHint("• "+strings.Join(row.Pros, "\n• ")), actionHint("• "+strings.Join(row.Cons, "\n• "))))
		}
		parts = append(parts, kit.Column(12, sectionHeading("Pros and cons"), kit.NewBorderedList(rows...)))
	}
	parts = append(parts, sectionHeading(fmt.Sprintf("Thread (%d)", len(q.Thread))))
	for _, msg := range q.Thread {
		parts = append(parts, kit.Column(4, dimmer(msg.Who+" "+msg.At.Local().Format("3:04 PM")), kit.NewMarkdownBody(msg.Text)))
	}
	if sent := v.interview.Pending(v.session.Sent); sent != nil {
		for _, action := range sent.Actions {
			if action.Q == q.ID && action.Type == "thread" {
				parts = append(parts, kit.Column(4, dimmer("you, sending"), kit.NewWrappedText(action.Text, kit.TextBody)))
			}
		}
	}
	stage := v.session.Staged[q.ID]
	for index, text := range stage.Thread {
		parts = append(parts, kit.NewBox(kit.Column(4, kit.LeadingRow(8, dimmer("you, staged"), kit.NewLink("Remove", kit.TextSmall, func() { v.stage(func() { v.session.RemoveThread(q.ID, index) }) })), kit.NewWrappedText(text, kit.TextBody)), kit.Uniform(12)))
	}
	if len(q.Thread) == 0 && len(stage.Thread) == 0 {
		parts = append(parts, actionHint("Nothing yet. Ask anything about this question; the agent answers here."))
	}
	if v.interview.FinishedAt == nil {
		draft := multiline(v.session.Drafts[q.ID].Thread)
		draft.SetMinRowsVisible(3)
		draft.SetPlaceHolder("Dig deeper on " + q.ID)
		draft.OnChanged = func(text string) { v.session.SetDraft(q.ID, "thread", text); v.save() }
		add := kit.NewButton("Add to discussion", func() {
			if strings.TrimSpace(draft.Text) == "" {
				return
			}
			v.stage(func() { v.session.AddThread(q.ID, draft.Text); v.session.SetDraft(q.ID, "thread", "") })
		})
		add.Variant, add.Sizing = kit.ButtonOutline, kit.ButtonSmall
		parts = append(parts, kit.Column(8, draft, add))
	}
	return kit.Column(24, parts...)
}

func (v *interviewView) renderFooter() {
	i := v.interview
	count := v.session.Count()
	canSend := !v.sending && i.CanSend(v.session.Sent, time.Now())
	message := "Nothing staged. Pick an option or write in the discussion."
	if count > 0 {
		message = fmt.Sprintf("Staged: %d actions.", count)
	}
	if i.AgentStatus == "working" {
		message = "The agent is working. Send unlocks when it is waiting."
	}
	if i.Pending(v.session.Sent) != nil {
		message = "Sent. Tell the agent to continue."
	}
	if i.FinishedAt != nil {
		message = "This interview is finished."
	}
	if v.err != "" {
		message = v.err
	}
	status := actionHint(message)
	if v.err != "" {
		status.Color = kit.ColorDestructive
	}
	buttons := kit.Row(8)
	if v.confirmFinish {
		buttons.Add(actionHint("Close the interview after this Send?"))
		finish := kit.NewButton("Finish", func() { v.send(true) })
		if !canSend {
			finish.Disable()
		}
		buttons.Add(finish)
		cancel := kit.NewButton("Cancel", func() { v.confirmFinish = false; v.renderFooter() })
		cancel.Variant = kit.ButtonGhost
		buttons.Add(cancel)
	} else {
		finish := kit.NewButton("Finish", func() { v.confirmFinish = true; v.renderFooter() })
		finish.Variant, finish.Sizing = kit.ButtonOutline, kit.ButtonSmall
		if !canSend || i.OpenQuestions() > 0 || len(i.State.Questions) == 0 {
			finish.Disable()
		}
		sendLabel := "Send"
		if count > 0 {
			sendLabel = fmt.Sprintf("Send %d", count)
		}
		if v.sending {
			sendLabel = "Sending…"
		}
		send := kit.NewButton(sendLabel, func() { v.send(false) })
		send.Sizing = kit.ButtonSmall
		if !canSend || count == 0 {
			send.Disable()
		}
		buttons.Add(finish)
		buttons.Add(send)
	}
	v.footer.Objects = []fyne.CanvasObject{kit.NewDivider(), kit.Inset(kit.Symmetric(16, 0), kit.FillRow(16, 0, status, buttons))}
	v.footer.Refresh()
}

type interviewColumns struct{ width float32 }

func (l *interviewColumns) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	l.width = size.Width
	if size.Width < 900 {
		y := float32(0)
		for _, o := range objects {
			o.Move(fyne.NewPos(0, y))
			o.Resize(fyne.NewSize(size.Width, o.MinSize().Height))
			y += o.MinSize().Height + 24
		}
		return
	}
	widths := []float32{220, (size.Width - 268) * 2 / 3, (size.Width - 268) / 3}
	x := float32(0)
	for index, o := range objects {
		o.Move(fyne.NewPos(x, 0))
		o.Resize(fyne.NewSize(widths[index], size.Height))
		x += widths[index] + 24
	}
}
func (l *interviewColumns) MinSize(objects []fyne.CanvasObject) fyne.Size {
	if l.width > 0 && l.width < 900 {
		height := float32(48)
		for _, o := range objects {
			height += o.MinSize().Height
		}
		return fyne.NewSize(0, height)
	}
	height := float32(0)
	for _, o := range objects {
		height = max(height, o.MinSize().Height)
	}
	return fyne.NewSize(0, height)
}
