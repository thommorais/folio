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

type ticketData struct {
	scope      projectScope
	found      bool
	ticket     domain.Issue
	known      []domain.Issue
	plans      []domain.Plan
	logs       []domain.Entry
	resolution *domain.Entry
}

func findBySlug(issues []domain.Issue, slug string) (domain.Issue, bool) {
	for _, i := range issues {
		if i.Slug == slug {
			return i, true
		}
	}
	return domain.Issue{}, false
}

func loadTicket(a *App, r route) (ticketData, error) {
	scope, found, err := loadScope(a, r)
	if err != nil || !found {
		return ticketData{}, err
	}
	ctx := context.Background()
	content := a.deps.Content
	id := scope.project.ID

	known, err := content.Issues(ctx, id, false)
	if err != nil {
		return ticketData{}, err
	}
	ticket, ok := findBySlug(known, r.ticket)
	if !ok {
		archived, err := content.Issues(ctx, id, true)
		if err != nil {
			return ticketData{}, err
		}
		if ticket, ok = findBySlug(archived, r.ticket); !ok {
			return ticketData{scope: scope}, nil
		}
	}

	plans, err := content.Plans(ctx, id)
	if err != nil {
		return ticketData{}, err
	}
	logs, err := content.Entries(ctx, id, domain.EntryFilter{Kind: domain.EntryLog, IssueID: ticket.ID})
	if err != nil {
		return ticketData{}, err
	}
	data := ticketData{scope: scope, found: true, ticket: ticket, known: known, plans: plans, logs: logs}
	if ticket.Resolution != "" && ticket.ResolutionEntry != "" {
		resolutions, err := content.Entries(ctx, id, domain.EntryFilter{Kind: domain.EntryResolution, IssueID: ticket.ID})
		if err != nil {
			return ticketData{}, err
		}
		for i := range resolutions {
			if resolutions[i].ID == ticket.ResolutionEntry {
				data.resolution = &resolutions[i]
			}
		}
	}
	return data, nil
}

func ticketPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(kit.SpaceLarge, projectCrumbs(a, r, nil), projectNav(a, r))
	visit := a.visit

	async(a, func() (ticketData, error) { return loadTicket(a, r) }, func(data ticketData, err error) {
		if !a.current(visit) {
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		list := r
		list.ticket = ""
		if !data.found {
			body.Add(gone(r.ticket, "Back to tickets", func() { a.navigate(list) }))
			return
		}
		scope := data.scope
		body.Objects[0] = projectCrumbsWithLeaf(a, r, &scope, data.ticket.Title)
		body.Add(ticketView(a, r, data))
		body.Refresh()
	})
	return body
}

func (r route) withTicket(slug string) route {
	next := r
	next.section, next.ticket = sectionTickets, slug
	return next
}

func sectionHeading(title string) fyne.CanvasObject {
	t := kit.NewText(title, kit.TextBody)
	t.TextSize = 16
	return t
}

func ticketView(a *App, r route, data ticketData) fyne.CanvasObject {
	t := data.ticket
	sections := []fyne.CanvasObject{ticketHeader(a, r, data)}

	var children []domain.Issue
	for _, i := range data.known {
		if i.ParentID == t.ID {
			children = append(children, i)
		}
	}
	if len(children) > 0 {
		rows := make([]fyne.CanvasObject, len(children))
		for i, child := range children {
			var extra []fyne.CanvasObject
			if child.Wayfinder != "" {
				extra = append(extra, kit.NewBadge(child.Wayfinder, kit.BadgeMuted))
			}
			slug := child.Slug
			row := kit.NewListRow(issueLine(child, extra...), func() { a.navigate(r.withTicket(slug)) })
			rows[i] = row
		}
		sections = append(sections, kit.Column(kit.SpaceSmall, sectionHeading("Tickets"), kit.NewBorderedList(rows...)))
	}

	var plans []fyne.CanvasObject
	for _, p := range data.plans {
		if p.IssueID != t.ID {
			continue
		}
		status := kit.NewText(p.Status, kit.TextSmall)
		plans = append(plans, kit.Inset(kit.Symmetric(12, kit.SpaceMedium), kit.LeadingRow(kit.SpaceMedium, kit.NewTruncatedText(p.Title, kit.TextBody), status)))
	}
	if len(plans) > 0 {
		sections = append(sections, kit.Column(kit.SpaceSmall, sectionHeading("Plans"), kit.NewBorderedList(plans...)))
	}

	if log := workLog(data.logs); log != nil {
		sections = append(sections, log)
	}
	return kit.Column(kit.SpaceXLarge, sections...)
}

func workLog(entries []domain.Entry) fyne.CanvasObject {
	if len(entries) == 0 {
		return nil
	}
	rows := make([]fyne.CanvasObject, len(entries))
	for i, e := range entries {
		rows[i] = kit.Inset(kit.Symmetric(12, kit.SpaceMedium), kit.Column(4,
			kit.NewMarkdownBody(e.Body),
			dimmer(e.CreatedAt.Local().Format(dateTimeLayout)),
		))
	}
	return kit.Column(kit.SpaceSmall, sectionHeading("Work log"), kit.NewBorderedList(rows...))
}

func parentLine(a *App, r route, data ticketData) fyne.CanvasObject {
	t := data.ticket
	label, target := "Tickets", r.withTicket("")
	if parent, ok := issueByID(data.known, t.ParentID); ok && t.ParentID != "" {
		label, target = parent.Title, r.withTicket(parent.Slug)
	} else if t.PlanID != "" {
		for _, p := range data.plans {
			if p.ID == t.PlanID {
				label = p.Title
			}
		}
	}
	link := kit.NewLink(label, kit.TextSmall, func() { a.navigate(target) })
	arrow := kit.NewIcon(kit.IconArrowUp)
	arrow.Side, arrow.Color = 12, kit.ColorDim
	return kit.Row(6, container.NewCenter(arrow), link)
}

func ticketHeader(a *App, r route, data ticketData) fyne.CanvasObject {
	t := data.ticket
	actions := &ticketActions{a: a, r: r, data: data, visit: a.visit}
	heading := kit.NewWrappedText(t.Title, kit.TextHeading)

	meta := []fyne.CanvasObject{
		actions.status(),
	}
	if a.deps.Tickets != nil && domain.NeedsAnswer(t) && !t.Status.Terminal() {
		resolve := kit.NewButton("Record the answer", actions.resolve)
		resolve.Variant, resolve.Sizing = kit.ButtonOutline, kit.ButtonSmall
		meta = append(meta, resolve)
	}
	meta = append(meta, kit.Row(6, priorityGlyph(t.Priority, false), kit.NewText(capitalize(string(t.Priority)), kit.TextSmall)))
	if t.Archived {
		meta = append(meta, kit.NewBadge("Archived", kit.BadgeNeutral))
	}
	if t.Wayfinder != "" {
		meta = append(meta, kit.NewBadge(t.Wayfinder, kit.BadgeNeutral))
	}
	if t.ExternalRef != "" {
		ref := kit.NewBadge(t.ExternalRef, kit.BadgeMuted)
		ref.Mono = true
		meta = append(meta, ref)
	}
	meta = append(meta, tagBadges(t.Tags)...)
	for i, m := range meta {
		meta[i] = container.NewCenter(m)
	}

	tools := kit.Row(8, copyID(a, t.ID))
	if a.deps.Tickets != nil {
		tools.Add(actions.menu())
	}
	parts := []fyne.CanvasObject{
		parentLine(a, r, data),
		kit.FillRow(kit.SpaceMedium, 0, heading, tools),
		kit.Wrap(kit.SpaceSmall, meta...),
	}
	if strings.TrimSpace(t.Body) != "" {
		parts = append(parts, kit.NewMarkdownBody(t.Body))
	}
	if t.Resolution != "" {
		parts = append(parts, answerBox(t, data.resolution))
	}
	if waiting := domain.OpenBlockers(t, data.known); waiting > 0 {
		parts = append(parts, dimmer("waits on "+strconv.Itoa(waiting)))
	}
	return kit.Column(12, parts...)
}

func answerBox(t domain.Issue, detail *domain.Entry) fyne.CanvasObject {
	label := kit.NewText("Answer", kit.TextSmall)
	answer := kit.NewWrappedText(t.Resolution, kit.TextBody)
	answer.TextSize = 16
	rows := []fyne.CanvasObject{label, answer}
	if detail != nil && strings.TrimSpace(detail.Body) != "" {
		rows = append(rows, kit.Inset(kit.Insets{Top: 4}, kit.NewDivider()), kit.NewMarkdownBody(detail.Body))
	}
	return kit.NewBox(kit.Column(kit.SpaceSmall, rows...), kit.Symmetric(12, kit.SpaceMedium))
}

func copyID(a *App, id string) fyne.CanvasObject {
	b := kit.NewButton("Copy ID", nil)
	b.Variant, b.Sizing, b.Icon = kit.ButtonOutline, kit.ButtonSmall, kit.IconCopy
	b.OnTapped = func() {
		a.fyne.Clipboard().SetContent(id)
		b.Text, b.Icon = "Copied", kit.IconCheck
		b.Refresh()
	}
	return b
}

func capitalize(s string) string {
	if s == "" {
		return s
	}
	return strings.ToUpper(s[:1]) + s[1:]
}
