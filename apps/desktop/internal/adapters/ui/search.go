package ui

import (
	"context"
	"strings"
	"time"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
)

type searchCatalog struct {
	dir      directory
	projects []domain.Project
}

func (a *App) showSearch() {
	if a.deps.Records == nil || a.shell == nil {
		return
	}
	if a.searchSheet != nil {
		a.searchSheet.Hide()
		return
	}
	visit := a.visit
	input := kit.NewSearchInput("Find anything...")
	results := kit.Column(8)
	status := kit.NewText("", kit.TextSmall)
	content := kit.Column(16, input, results, status)
	view := &ticketActions{a: a, r: a.route, visit: visit}
	sheet := view.sheet("Search", content)
	a.searchSheet = sheet
	alive := true
	var timer *time.Timer
	var cancel context.CancelFunc
	request := 0
	sheet.OnClose = func() {
		alive = false
		a.searchSheet = nil
		if timer != nil {
			timer.Stop()
		}
		if cancel != nil {
			cancel()
		}
	}
	active := func() bool { return alive && a.current(visit) }
	catalog := searchCatalog{}
	open := func(target route) { sheet.Hide(); a.navigate(target) }
	var render func(string, []domain.SearchHit)
	render = func(term string, hits []domain.SearchHit) {
		results.Objects = nil
		if target, ok := a.location(term); ok && strings.TrimSpace(term) != "" {
			results.Add(kit.NewListRow(kit.NewText("Open pasted link", kit.TextBody), func() { open(target) }))
		}
		if strings.TrimSpace(term) == "" {
			results.Add(dimmer("Shortcuts"))
			results.Add(kit.NewListRow(kit.NewText("View clients", kit.TextBody), func() { open(route{}) }))
		} else {
			places := domain.MatchPlaces(term, catalog.dir.clients, catalog.dir.domains, catalog.projects)
			for _, kind := range []string{"domain", "project"} {
				var rows []fyne.CanvasObject
				for _, p := range places {
					if p.Kind != kind {
						continue
					}
					rows = append(rows, kit.NewListRow(kit.LeadingRow(12, kit.NewTruncatedText(p.Title, kit.TextBody), kit.NewText(p.Context, kit.TextSmall)), func() { open(route{client: p.Client, domain: p.Domain, project: p.Project}) }))
				}
				if len(rows) > 0 {
					results.Add(kit.Column(4, dimmer(capitalize(kind)+"s"), kit.NewBorderedList(rows...)))
				}
			}
			for _, kind := range []string{"knowledge", "ticket", "plan", "doc", "journal"} {
				var rows []fyne.CanvasObject
				for _, hit := range hits {
					if hit.Kind != kind {
						continue
					}
					target := route{client: hit.ClientSlug, domain: hit.DomainSlug, project: hit.ProjectSlug}
					switch hit.Kind {
					case "knowledge":
						target = route{section: "knowledge", note: hit.Slug}
					case "ticket":
						target = target.withTicket(hit.Slug)
					case "plan":
						target = target.withPlan(hit.ID)
					default:
						target = target.withEntry("journal", hit.Slug)
					}
					row := kit.Column(4, kit.LeadingRow(12, kit.NewTruncatedText(hit.Title, kit.TextBody), kit.NewText(hit.ProjectSlug, kit.TextSmall)))
					if hit.Snippet != "" {
						row.Add(kit.NewPreview(hit.Snippet, 1, kit.SizeNameTextSmall))
					}
					rows = append(rows, kit.NewListRow(row, func() { open(target) }))
				}
				if len(rows) > 0 {
					label := capitalize(kind)
					switch kind {
					case "ticket":
						label = "Tickets"
					case "plan":
						label = "Plans"
					case "doc":
						label = "Docs"
					}
					results.Add(kit.Column(4, dimmer(label), kit.NewBorderedList(rows...)))
				}
			}
			if len(results.Objects) == 0 {
				results.Add(dimmer("No results found."))
			}
		}
		results.Refresh()
		content.Refresh()
	}
	render("", nil)
	var currentHits []domain.SearchHit
	async(a, func() (searchCatalog, error) {
		dir, err := loadDirectory(a)
		if err != nil {
			return searchCatalog{}, err
		}
		projects, err := a.deps.Projects.List(context.Background(), false)
		return searchCatalog{dir: dir, projects: projects}, err
	}, func(data searchCatalog, err error) {
		if !active() {
			return
		}
		if err != nil {
			if !a.handle(err) {
				status.SetText(err.Error())
			}
			return
		}
		catalog = data
		render(input.Entry.Text, currentHits)
	})
	load := func(term string) {
		request++
		seq := request
		if timer != nil {
			timer.Stop()
		}
		if cancel != nil {
			cancel()
		}
		currentHits = nil
		render(term, nil)
		if strings.TrimSpace(term) == "" {
			status.SetText("")
			return
		}
		status.SetText("Searching…")
		ctx, stop := context.WithCancel(context.Background())
		cancel = stop
		timer = time.AfterFunc(200*time.Millisecond, func() {
			fyne.Do(func() {
				if !active() || seq != request {
					return
				}
				async(a, func() ([]domain.SearchHit, error) { return a.deps.Records.Search(ctx, term) }, func(hits []domain.SearchHit, err error) {
					if !active() || seq != request {
						return
					}
					if err != nil {
						if !a.handle(err) {
							status.SetText(err.Error())
						}
						return
					}
					status.SetText("")
					currentHits = hits
					render(term, hits)
				})
			})
		})
	}
	input.Entry.OnChanged = load
	input.Entry.OnSubmitted = load
	footer := kit.NewText("⌘K to close · Esc to close", kit.TextSmall)
	content.Add(container.NewCenter(footer))
	a.window.Canvas().Focus(input.Entry)
}
