package ui

import (
	"context"
	"strconv"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type ticketActions struct {
	a         *App
	r         route
	data      ticketData
	visit     int
	busy      bool
	sharePlan domain.Plan
}

func (v *ticketActions) sheet(title string, content fyne.CanvasObject, footer ...fyne.CanvasObject) *kit.Sheet {
	sheet := kit.ShowSheet(v.a.window.Canvas(), title, content, 480, footer...)
	v.a.activeSheet = sheet
	content.Refresh()
	previous := v.a.stop
	v.a.stop = func() {
		sheet.Hide()
		if previous != nil {
			previous()
		}
	}
	return sheet
}

func (v *ticketActions) run(work func() error, done func(), buttons ...*kit.Button) {
	if v.busy || !v.a.current(v.visit) {
		return
	}
	v.busy = true
	for _, button := range buttons {
		button.SetLoading(true)
	}
	async(v.a, func() (struct{}, error) { return struct{}{}, work() }, func(_ struct{}, err error) {
		v.busy = false
		for _, button := range buttons {
			button.SetLoading(false)
		}
		if !v.a.current(v.visit) {
			return
		}
		if err != nil {
			if !v.a.handle(err) {
				v.a.showError(err)
			}
			return
		}
		done()
	})
}

func (v *ticketActions) reload() { v.a.navigate(v.r) }

func (v *ticketActions) status() fyne.CanvasObject {
	t := v.data.ticket
	if t.Status == domain.StatusCancelled || v.a.deps.Tickets == nil {
		return kit.Row(6, statusGlyph(t.Status), kit.NewText(statusLabel(t.Status), kit.TextSmall))
	}
	b := kit.NewButton(statusLabel(t.Status), nil)
	b.Variant, b.Sizing = kit.ButtonGhost, kit.ButtonSmall
	label := kit.NewText(statusLabel(t.Status), kit.TextSmall)
	chevron := kit.NewIcon(kit.IconChevronDown)
	chevron.Side, chevron.Color = 14, kit.ColorDim
	b.Content = kit.Row(6, statusGlyph(t.Status), label, chevron)
	b.OnTapped = func() {
		open := 0
		for _, child := range v.data.known {
			if child.ParentID == t.ID && !child.Status.Terminal() {
				open++
			}
		}
		var menu *kit.Menu
		var items []fyne.CanvasObject
		for _, status := range domain.IssueStatuses {
			reason := domain.StatusHold(t, status, open)
			item := statusChoice(status, status == t.Status, reason)
			if reason != "" {
				items = append(items, item)
				continue
			}
			item.OnTapped = func() {
				if v.busy {
					return
				}
				if status == t.Status {
					menu.Hide()
					return
				}
				apply := func(button *kit.Button) {
					button.LoadingText = "Updating…"
					v.run(func() error { return v.a.deps.Tickets.SetStatus(context.Background(), t, status, open) }, func() {
						menu.Hide()
						v.reload()
						v.a.notify("Status updated to " + strings.ToLower(statusLabel(status)) + ".")
					}, button)
				}
				if status == domain.StatusCancelled {
					v.confirm(menu, "Cancel this issue? It cannot be reopened.", "Cancel issue", apply)
				} else {
					apply(b)
				}
			}
			items = append(items, item)
		}
		menu = kit.ShowStartMenu(v.a.window.Canvas(), b, items...)
	}
	return kit.Inset(kit.Insets{Left: -8}, b)
}

func statusChoice(status domain.IssueStatus, checked bool, reason string) *kit.MenuItem {
	item := kit.NewCheckItem(statusLabel(status), checked, nil)
	icon := statusGlyph(status)
	label := kit.NewText(statusLabel(status), kit.TextBody)
	check := kit.NewIcon(kit.IconCheck)
	check.Side = 16
	if !checked {
		check.Hide()
	}
	text := kit.Column(0, label)
	if reason != "" {
		item.Muted = true
		icon.alpha = 0.5
		label.Color = kit.ColorDimmer
		description := kit.NewWrappedText(reason, kit.TextSmall)
		description.Color = kit.ColorDimmer
		text.Add(kit.Fixed(224, 0, description))
	}
	item.Content = kit.FillRow(8, 1, icon, text, kit.Fixed(16, 0, check))
	return item
}

func (v *ticketActions) confirm(menu *kit.Menu, message, action string, apply func(*kit.Button)) {
	previous := menu.Items()
	keep := kit.NewButton("Keep", func() {
		if !v.busy {
			menu.SetItems(previous...)
		}
	})
	keep.Variant, keep.Sizing = kit.ButtonGhost, kit.ButtonSmall
	accept := kit.NewButton(action, nil)
	accept.OnTapped = func() { apply(accept) }
	accept.Variant, accept.Sizing = kit.ButtonDestructive, kit.ButtonSmall
	menu.SetItems(kit.Inset(kit.Uniform(8), kit.Column(8, kit.NewWrappedText(message, kit.TextBody), kit.Row(8, kit.Spacer(), keep, accept))))
}

func (v *ticketActions) menu() fyne.CanvasObject {
	b := kit.NewIconButton(kit.IconEllipsis, nil)
	b.Variant = kit.ButtonGhost
	b.OnTapped = func() {
		var menu *kit.Menu
		t := v.data.ticket
		edit := actionMenuItem("Edit", kit.IconPencil, false, func() { menu.Hide(); v.edit() })
		items := []fyne.CanvasObject{edit}
		if t.Wayfinder == "grilling" && v.a.deps.Interviews != nil {
			items = append(items, actionMenuItem("Interview", kit.IconClipboardList, false, func() { menu.Hide(); target := v.r; target.section = "interview"; v.a.navigate(target) }))
		}
		share := actionMenuItem("Share", kit.IconLink, false, func() { menu.Hide(); v.share() })
		label := "Archive"
		archiveIcon := kit.IconArchive
		if t.Archived {
			label = "Restore"
			archiveIcon = kit.IconArchiveRestore
		}
		archive := actionMenuItem(label, archiveIcon, false, func() {
			menu.Hide()
			v.run(func() error { return v.a.deps.Tickets.ArchiveIssue(context.Background(), t.ID, !t.Archived) }, func() {
				menu.Hide()
				if t.Archived {
					v.reload()
					v.a.notify("Restored.")
				} else {
					v.a.navigate(v.r.withTicket(""))
					v.a.notify("Archived.")
				}
			}, b)
		})
		remove := actionMenuItem("Delete", kit.IconTrash, true, func() {
			v.confirm(menu, "Delete this issue?", "Delete", func(button *kit.Button) {
				button.LoadingText = "Deleting…"
				v.run(func() error { return v.a.deps.Tickets.DeleteIssue(context.Background(), t.ID) }, func() { menu.Hide(); v.a.navigate(v.r.withTicket("")); v.a.notify("Deleted.") }, button)
			})
		})
		items = append(items, share, archive, remove)
		menu = kit.ShowMenu(v.a.window.Canvas(), b, 128, items...)
	}
	return b
}

func actionMenuItem(text string, name kit.IconName, destructive bool, onTapped func()) *kit.MenuItem {
	item := kit.NewMenuItem(text, onTapped)
	icon := kit.NewIcon(name)
	label := kit.NewText(text, kit.TextBody)
	if destructive {
		icon.Color = kit.ColorDestructive
		label.Color = kit.ColorDestructive
	}
	item.Content = kit.FillRow(8, 1, icon, label)
	return item
}

func formField(label string, input fyne.CanvasObject, hint string) fyne.CanvasObject {
	parts := []fyne.CanvasObject{kit.LabelFor(kit.NewText(label, kit.TextSmall), input), input}
	if hint != "" {
		parts = append(parts, actionHint(hint))
	}
	return kit.Column(8, parts...)
}

func actionHint(text string) *kit.WrappedText {
	hint := kit.NewWrappedText(text, kit.TextSmall)
	hint.Color = kit.ColorDim
	return hint
}

func multiline(value string) *kit.Input {
	e := kit.NewInput("")
	e.MultiLine = true
	e.Wrapping = fyne.TextWrapWord
	e.SetMinRowsVisible(8)
	e.SetText(value)
	return e
}

func (v *ticketActions) resolve() {
	answer := kit.NewInput("")
	answerField := newRequiredInput(answer, "Enter an answer.")
	detail := multiline("")
	errorText := kit.NewWrappedText("", kit.TextSmall)
	errorText.Color = kit.ColorDestructive
	resolve, ruleOut := kit.NewButton("Resolve", nil), kit.NewButton("Rule out of scope", nil)
	resolve.LoadingText, ruleOut.LoadingText = "Resolving…", "Recording…"
	ruleOut.Variant = kit.ButtonGhost
	var sheet *kit.Sheet
	alive, saving := true, false
	update := func() {
		if saving {
			resolve.Disable()
			ruleOut.Disable()
		} else {
			resolve.Enable()
			ruleOut.Enable()
		}
	}
	submit := func(status domain.IssueStatus) {
		if saving || !alive {
			return
		}
		if !answerField.validate(v.a.window.Canvas()) {
			return
		}
		saving = true
		resolve.SetLoading(status == domain.StatusDone)
		ruleOut.SetLoading(status == domain.StatusCancelled)
		answer.Disable()
		detail.Disable()
		update()
		text, reasoning := strings.TrimSpace(answer.Text), detail.Text
		async(v.a, func() (struct{}, error) {
			return struct{}{}, v.a.deps.Tickets.Resolve(context.Background(), v.data.ticket, text, reasoning, status)
		}, func(_ struct{}, err error) {
			saving = false
			resolve.SetLoading(false)
			ruleOut.SetLoading(false)
			answer.Enable()
			detail.Enable()
			if !v.a.current(v.visit) {
				return
			}
			if err != nil {
				if !v.a.handle(err) && alive {
					errorText.Text = err.Error()
					errorText.Refresh()
					update()
				}
				return
			}
			sheet.Hide()
			v.reload()
			if status == domain.StatusDone {
				v.a.notify("Answer recorded.")
			} else {
				v.a.notify("Ruled out.")
			}
		})
	}
	resolve.OnTapped = func() { submit(domain.StatusDone) }
	ruleOut.OnTapped = func() { submit(domain.StatusCancelled) }
	answer.OnChanged = func(string) { answerField.refresh() }
	update()
	sheet = v.sheet("Record the answer", kit.Column(24,
		formField("Answer", answerField.content, "One line. A map lists it next to the ticket title."),
		formField("Reasoning", detail, "Optional. Markdown. Kept as a resolution entry linked from the ticket.")),
		kit.Column(8, errorText, resolve, ruleOut, actionHint("Ruling out cancels the ticket, and the answer says why. A cancelled ticket cannot be reopened.")))
	sheet.OnClose = func() { alive = false }
	sheet.CanClose = func() bool { return !saving }
	answer.OnSubmitted = func(string) { resolve.OnTapped() }
	v.a.window.Canvas().Focus(answer)
}

func (v *ticketActions) edit() {
	v.issueForm(false)
}

func (v *ticketActions) issueForm(creating bool) {
	t := v.data.ticket
	caption, action, hint := "Edit ticket", "Save", "The slug stays "+t.Slug+"."
	if creating {
		t.Priority = domain.PriorityMedium
		caption, action, hint = "Create ticket", "Create", "The slug is derived from it."
	}
	title, body := kit.NewInput(""), multiline(t.Body)
	if creating {
		title.SetPlaceHolder("What needs doing?")
	}
	title.SetText(t.Title)
	titleField := newRequiredInput(title, "Enter a title.")
	priority := kit.NewSelect([]string{"low", "medium", "high"}, nil)
	priority.SetSelected(string(t.Priority))
	size := kit.NewSelect([]string{"Unsized", "1", "2", "3", "5", "8"}, nil)
	size.SetSelected("Unsized")
	if t.Size != 0 {
		size.SetSelected(strconv.Itoa(t.Size))
	}
	errText := kit.NewWrappedText("", kit.TextSmall)
	errText.Color = kit.ColorDestructive
	save := kit.NewButton(action, nil)
	save.LoadingText = "Saving…"
	if creating {
		save.LoadingText = "Creating…"
	}
	var sheet *kit.Sheet
	alive, saving := true, false
	update := func() {
		save.SetLoading(saving)
		if saving {
			save.Disable()
		} else {
			save.Enable()
		}
	}
	title.OnChanged = func(string) { titleField.refresh() }
	save.OnTapped = func() {
		if saving || !alive {
			return
		}
		if !titleField.validate(v.a.window.Canvas()) {
			return
		}
		points, _ := strconv.Atoi(size.Selected)
		edit := domain.IssueEdit{Title: strings.TrimSpace(title.Text), Body: body.Text, Priority: domain.Priority(priority.Selected), Size: points}
		saving = true
		update()
		title.Disable()
		body.Disable()
		priority.Disable()
		size.Disable()
		async(v.a, func() (struct{}, error) {
			if creating {
				_, err := v.a.deps.Tickets.CreateTicket(context.Background(), v.data.scope.project.ID, edit)
				return struct{}{}, err
			}
			return struct{}{}, v.a.deps.Tickets.EditIssue(context.Background(), t.ID, edit)
		}, func(_ struct{}, err error) {
			saving = false
			save.SetLoading(false)
			title.Enable()
			body.Enable()
			priority.Enable()
			size.Enable()
			if !v.a.current(v.visit) {
				return
			}
			if err != nil {
				if !v.a.handle(err) && alive {
					errText.Text = err.Error()
					errText.Refresh()
					update()
				}
				return
			}
			sheet.Hide()
			v.reload()
			if creating {
				v.a.notify("Ticket created.")
			} else {
				v.a.notify("Saved.")
			}
		})
	}
	update()
	sheet = v.sheet(caption, kit.Column(24,
		formField("Title", titleField.content, hint), formField("Description", body, "Markdown."),
		container.NewGridWithColumns(2, formField("Priority", kit.SelectInput(priority), ""), formField("Size", kit.SelectInput(size), ""))), kit.Column(8, errText, save))
	sheet.OnClose = func() { alive = false }
	sheet.CanClose = func() bool { return !saving }
	title.OnSubmitted = func(string) { save.OnTapped() }
	v.a.window.Canvas().Focus(title)
}

func (v *ticketActions) share() {
	label := kit.NewInput("Who is this link for?")
	labelField := newRequiredInput(label, "Enter a name for this link.")
	errText := kit.NewWrappedText("", kit.TextSmall)
	errText.Color = kit.ColorDestructive
	links := kit.Column(8, actionHint("Loading links…"))
	create := kit.NewButton("Create link", nil)
	create.LoadingText = "Creating…"
	alive, busy := true, false
	update := func() {
		if busy {
			create.Disable()
		} else {
			create.Enable()
		}
	}
	label.OnChanged = func(string) { labelField.refresh() }
	active := func() bool { return alive && v.a.current(v.visit) }
	showError := func(err error) {
		if !v.a.handle(err) && active() {
			errText.Color = kit.ColorDestructive
			errText.Text = err.Error()
			errText.Refresh()
		}
	}
	var load func()
	load = func() {
		async(v.a, func() ([]domain.ShareLink, error) {
			if v.sharePlan.ID != "" {
				return v.a.deps.Tickets.PlanShares(context.Background(), v.sharePlan.ProjectID, v.sharePlan.ID)
			}
			return v.a.deps.Tickets.Shares(context.Background(), v.data.ticket.ProjectID, v.data.ticket.ID)
		}, func(found []domain.ShareLink, err error) {
			if !active() {
				return
			}
			if err != nil {
				showError(err)
				return
			}
			links.Objects = nil
			if len(found) == 0 {
				links.Add(actionHint("No links yet."))
			}
			for _, link := range found {
				copy := kit.NewButton("Copy", nil)
				copy.Variant, copy.Sizing = kit.ButtonGhost, kit.ButtonSmall
				copy.OnTapped = func() {
					v.a.fyne.Clipboard().SetContent(v.a.deps.Tickets.ShareURL(link.Token))
					copy.Text = "Copied"
					copy.Refresh()
					v.a.notify("Link copied.")
				}
				revoke := kit.NewButton("Revoke", nil)
				revoke.Variant, revoke.Sizing = kit.ButtonGhost, kit.ButtonSmall
				keep := kit.NewButton("Keep", nil)
				keep.Variant, keep.Sizing = kit.ButtonGhost, kit.ButtonSmall
				keep.Hide()
				confirming := false
				keep.OnTapped = func() {
					if busy {
						return
					}
					confirming = false
					keep.Hide()
					copy.Show()
					revoke.Text = "Revoke"
					revoke.Variant = kit.ButtonGhost
					revoke.Refresh()
				}
				revoke.OnTapped = func() {
					if busy {
						return
					}
					if !confirming {
						confirming = true
						copy.Hide()
						keep.Show()
						revoke.Text = "Confirm revoke"
						revoke.Variant = kit.ButtonDestructive
						revoke.Refresh()
						return
					}
					busy = true
					revoke.LoadingText = "Revoking…"
					revoke.SetLoading(true)
					update()
					async(v.a, func() (struct{}, error) {
						return struct{}{}, v.a.deps.Tickets.RevokeShare(context.Background(), link.ID)
					}, func(_ struct{}, err error) {
						busy = false
						revoke.SetLoading(false)
						if !active() {
							return
						}
						update()
						if err != nil {
							showError(err)
							return
						}
						errText.Text = ""
						errText.Refresh()
						load()
						v.a.notify("Link revoked.")
					})
				}
				visit := "never opened"
				if !link.LastAccessedAt.IsZero() {
					visit = "opened " + link.LastAccessedAt.Local().Format(dateTimeLayout)
				}
				links.Add(kit.NewBox(kit.Column(8, kit.NewWrappedText(link.Label, kit.TextBody), actionHint("Created "+link.CreatedAt.Local().Format("Jan 2, 2006")+" · "+visit), kit.Row(8, copy, keep, revoke)), kit.Uniform(12)))
			}
			links.Refresh()
		})
	}
	create.OnTapped = func() {
		if busy || !active() {
			return
		}
		if !labelField.validate(v.a.window.Canvas()) {
			return
		}
		busy = true
		create.SetLoading(true)
		label.Disable()
		update()
		text := strings.TrimSpace(label.Text)
		async(v.a, func() (domain.ShareLink, error) {
			if v.sharePlan.ID != "" {
				return v.a.deps.Tickets.CreatePlanShare(context.Background(), v.sharePlan.ID, text)
			}
			return v.a.deps.Tickets.CreateShare(context.Background(), v.data.ticket.ID, text)
		}, func(link domain.ShareLink, err error) {
			busy = false
			create.SetLoading(false)
			label.Enable()
			if !active() {
				return
			}
			update()
			if err != nil {
				showError(err)
				return
			}
			v.a.fyne.Clipboard().SetContent(v.a.deps.Tickets.ShareURL(link.Token))
			labelField.reset()
			label.SetText("")
			errText.Text = "Link created and copied."
			errText.Color = kit.ColorDim
			errText.Refresh()
			load()
			v.a.notify("Link created and copied.")
		})
	}
	update()
	what := "ticket, with its tickets, plans, docs and journal,"
	if v.sharePlan.ID != "" {
		what = "plan and its tickets"
	}
	sheet := v.sheet("Share", kit.Column(24,
		actionHint("Anyone with a link can read this "+what+" without signing in, until you revoke it."),
		kit.Column(8, labelField.content, create), errText, kit.Column(8, sectionHeading("Links"), links)))
	sheet.OnClose = func() { alive = false }
	sheet.CanClose = func() bool { return !busy }
	load()
	v.a.window.Canvas().Focus(label)
}
