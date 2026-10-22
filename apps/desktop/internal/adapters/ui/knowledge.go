package ui

import (
	"context"
	"errors"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
)

func knowledgePage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(24)
	visit := a.visit
	refresh := func() {
		body.Refresh()
		if a.current(visit) {
			a.shell.RefreshContent()
		}
	}
	backRoute := a.knowledgeReturn
	backLabel := "Back"
	if r.note != "" {
		backRoute = route{section: "knowledge"}
		backLabel = "Back to knowledge"
	}
	back := kit.NewButton("← "+backLabel, func() { a.navigate(backRoute) })
	back.Variant = kit.ButtonOutline
	back.Sizing = kit.ButtonSmall
	body.Add(kit.Row(0, back))
	if r.note != "" {
		async(a, func() (domain.Knowledge, error) { return a.deps.Records.Note(context.Background(), r.note) }, func(note domain.Knowledge, err error) {
			if !a.current(visit) {
				return
			}
			defer refresh()
			if errors.Is(err, domain.ErrNotFound) {
				body.Add(gone(r.note, "Back to knowledge", func() { a.navigate(route{section: "knowledge"}) }))
				return
			}
			if err != nil {
				body.Add(failure(a, r, err))
				return
			}
			meta := []fyne.CanvasObject{kit.NewText(note.Slug, kit.TextMono), dimmer(note.UpdatedAt.Local().Format("Jan 2, 2006"))}
			meta = append(meta, tagBadges(note.Tags)...)
			body.Add(kit.Column(12, kit.NewWrappedText(note.Title, kit.TextHeading), kit.Wrap(12, meta...)))
			if note.Body != "" {
				body.Add(kit.NewMarkdownBody(note.Body))
			} else {
				body.Add(dimmer("This note has no body."))
			}
		})
		return body
	}
	body.Add(pageTitle("Knowledge", "Tips, snippets and fixes worth keeping. Not scoped to a project, so anything here is findable from anywhere."))
	search := kit.NewSearchInput("Search knowledge...")
	search.Entry.SetText(a.knowledgeTerm)
	body.Add(kit.Fixed(320, 0, search))
	list := container.NewStack()
	body.Add(list)
	request := 0
	load := func(term string) {
		request++
		current := request
		async(a, func() ([]domain.Knowledge, error) { return a.deps.Records.Knowledge(context.Background(), term) }, func(notes []domain.Knowledge, err error) {
			if !a.current(visit) || current != request {
				return
			}
			defer refresh()
			if err != nil {
				list.Objects = []fyne.CanvasObject{kit.NewLoadError(err.Error(), func() { a.navigate(r) })}
				if a.handle(err) {
					return
				}
				list.Refresh()
				return
			}
			rows := []fyne.CanvasObject{}
			for _, note := range notes {
				meta := append(tagBadges(note.Tags), dimmer(note.UpdatedAt.Local().Format("Jan 2")))
				row := kit.FillRow(12, 0, kit.NewTruncatedText(note.Title, kit.TextBody), kit.Row(12, meta...))
				rows = append(rows, kit.NewListRow(row, func() { a.navigate(route{section: "knowledge", note: note.Slug}) }))
			}
			if len(rows) > 0 {
				list.Objects = []fyne.CanvasObject{kit.NewBorderedList(rows...)}
			} else if term != "" {
				list.Objects = []fyne.CanvasObject{dimmer("No notes match.")}
			} else {
				list.Objects = []fyne.CanvasObject{kit.NewEmptyState("No notes yet.", `folio kb add "<title>"`)}
			}
			list.Refresh()
		})
	}
	search.Entry.OnSubmitted = func(term string) {
		a.cancelInput()
		a.knowledgeTerm = term
		load(term)
	}
	search.Entry.OnChanged = func(term string) {
		a.knowledgeTerm = term
		request++
		if term == "" {
			a.cancelInput()
			load("")
		} else {
			a.debounceInput(visit, func() { load(term) })
		}
	}
	load(a.knowledgeTerm)
	return body
}
