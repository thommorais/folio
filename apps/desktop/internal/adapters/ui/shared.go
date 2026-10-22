package ui

import (
	"context"
	"errors"
	"fmt"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
	"fyne.io/fyne/v2"
)

func routeFromLocation(l domain.Location) route {
	r := route{client: l.Client, domain: l.Domain, project: l.Project, section: l.Section}
	switch l.Section {
	case "share":
		r.shared = l.Record
	case "knowledge":
		r.note = l.Record
	case "plans":
		r.plan = l.Record
	case "tickets", "interview":
		r.ticket = l.Record
	case "logs", "journal":
		r.entry = l.Record
	}
	return r
}
func (a *App) location(text string) (route, bool) {
	origins := []string{a.session.URL}
	if a.deps.Tickets != nil {
		origins = append(origins, a.deps.Tickets.ShareURL(""))
	}
	l, ok := domain.ParseLocation(text, origins...)
	return routeFromLocation(l), ok
}

func (a *App) openSharedLink() {
	input := kit.NewInput("Paste a shared link")
	errorText := kit.NewWrappedText("", kit.TextSmall)
	errorText.Color = kit.ColorDestructive
	var sheet *kit.Sheet
	open := kit.NewButton("Open link", func() {
		r, ok := a.location(input.Text)
		if !ok || r.section != "share" || r.shared == "" {
			errorText.Text = "Enter a shared link from this Folio workspace."
			input.SetValidationError(errors.New(errorText.Text))
			errorText.Refresh()
			a.window.Canvas().Focus(input)
			return
		}
		sheet.Hide()
		if a.shell == nil {
			a.shell = kit.NewShell([]fyne.CanvasObject{kit.NewLink("Back to sign in", kit.TextBody, a.showLogin)}, nil)
			a.window.SetContent(a.shell)
		}
		a.navigate(r)
	})
	sheet = kit.ShowSheet(a.window.Canvas(), "Open shared link", kit.Column(16, input, errorText, open), 480)
	a.activeSheet = sheet
	input.OnSubmitted = func(string) { open.OnTapped() }
	input.OnChanged = func(string) {
		input.SetValidationError(nil)
		errorText.Text = ""
		errorText.Refresh()
	}
	a.window.Canvas().Focus(input)
}

func sharedPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(32)
	visit := a.visit
	async(a, func() (domain.Shared, error) { return a.deps.Records.Shared(context.Background(), r.shared) }, func(item domain.Shared, err error) {
		if !a.current(visit) {
			return
		}
		if errors.Is(err, domain.ErrNotFound) {
			body.Add(pageTitle("Link not found", "This link is wrong or has been revoked. Ask whoever sent it for a new one."))
			return
		}
		if err != nil {
			body.Add(kit.NewLoadError(err.Error(), func() { a.navigate(r) }))
			return
		}
		body.Add(kit.LeadingRow(16, kit.NewText("folio", kit.TextBrand), kit.Row(8, kit.NewText("Shared with "+item.Label, kit.TextSmall), kit.NewBadge("Read-only", kit.BadgeMuted))))
		if item.Kind == "issue" {
			t := item.Issue
			meta := []fyne.CanvasObject{kit.NewText(statusLabel(t.Status), kit.TextSmall), kit.NewText(string(t.Priority), kit.TextMono)}
			if t.ExternalRef != "" {
				meta = append(meta, kit.NewBadge(t.ExternalRef, kit.BadgeMuted))
			}
			meta = append(meta, tagBadges(t.Tags)...)
			body.Add(kit.Column(12, kit.NewWrappedText(t.Title, kit.TextHeading), kit.Wrap(8, meta...)))
			if t.Body != "" {
				body.Add(kit.NewMarkdownBody(t.Body))
			}
			if len(item.Plans) > 0 {
				rows := []fyne.CanvasObject{}
				for _, p := range item.Plans {
					rows = append(rows, kit.Inset(kit.Uniform(12), kit.LeadingRow(16, kit.NewTruncatedText(p.Title, kit.TextBody), dimmer(capitalize(p.Status)))))
				}
				body.Add(kit.Column(8, sectionHeading("Plans"), kit.NewBorderedList(rows...)))
			}
		} else {
			p := item.Plan
			progress := "no tickets"
			if p.Progress.Total > 0 {
				progress = fmt.Sprintf("%d of %d done", p.Progress.Done, p.Progress.Total)
			}
			meta := []fyne.CanvasObject{kit.NewBadge(capitalize(p.Status), kit.BadgeNeutral), dimmer(progress), dimmer("Updated " + p.UpdatedAt.Local().Format("Jan 2, 2006"))}
			meta = append(meta, tagBadges(p.Tags)...)
			body.Add(kit.Column(12, kit.NewWrappedText(p.Title, kit.TextHeading), kit.Wrap(12, meta...)))
			if p.Goal != "" {
				body.Add(kit.NewMarkdownBody(p.Goal))
			} else {
				body.Add(dimmer("This plan has no goal yet."))
			}
		}
		if len(item.Tickets) > 0 {
			rows := []fyne.CanvasObject{}
			for _, t := range item.Tickets {
				rows = append(rows, kit.Inset(kit.Uniform(12), kit.LeadingRow(12, issueLine(t), dimmer(statusLabel(t.Status)))))
			}
			body.Add(kit.Column(8, sectionHeading("Tickets"), kit.NewBorderedList(rows...)))
		}
		for _, group := range []struct {
			label   string
			entries []domain.Entry
		}{{"Docs", item.Docs}, {"Journal", item.Journal}} {
			if len(group.entries) == 0 {
				continue
			}
			rows := []fyne.CanvasObject{}
			for _, e := range group.entries {
				parts := []fyne.CanvasObject{kit.LeadingRow(16, kit.NewWrappedText(e.Title, kit.TextBody), dimmer(e.CreatedAt.Local().Format("Jan 2, 2006")))}
				if e.Body != "" {
					parts = append(parts, kit.NewMarkdownBody(e.Body))
				}
				rows = append(rows, kit.Inset(kit.Uniform(12), kit.Column(8, parts...)))
			}
			body.Add(kit.Column(8, sectionHeading(group.label), kit.NewBorderedList(rows...)))
		}
		body.Refresh()
	})
	return kit.MaxWidth(768, body)
}
