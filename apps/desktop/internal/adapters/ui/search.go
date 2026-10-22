package ui

import (
	"context"
	"fmt"
	"strings"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type searchCatalog struct {
	dir      directory
	projects []domain.Project
}

type searchView struct {
	a              *App
	visit          int
	modal          *kit.Modal
	input          *kit.SearchInput
	results        *fyne.Container
	scroll         *container.Scroll
	status         *kit.WrappedText
	activity       *widget.Activity
	clear          *kit.Button
	catalog        searchCatalog
	hits           []domain.SearchHit
	targets        []route
	rows           []*kit.ListRow
	selected       int
	loading        bool
	catalogLoading bool
	err            string
	catalogErr     string
	request        int
	timer          *time.Timer
	ctx            context.Context
	cancel         context.CancelFunc
	cancelQuery    context.CancelFunc
	closed         bool
}

func (a *App) showSearch() {
	if a.deps.Records == nil || a.shell == nil {
		return
	}
	if a.searchModal != nil {
		a.searchModal.Hide()
		return
	}
	ctx, cancel := context.WithCancel(context.Background())
	v := &searchView{a: a, visit: a.visit, input: kit.NewSearchInput("Find anything..."), results: kit.Column(4), status: kit.NewWrappedText("", kit.TextSmall), activity: widget.NewActivity(), ctx: ctx, cancel: cancel, catalogLoading: true}
	v.input.Clearable = false
	v.clear = kit.NewIconButton(kit.IconX, func() { v.input.Entry.SetText(""); a.window.Canvas().Focus(v.input.Entry) })
	v.clear.Variant, v.clear.Sizing = kit.ButtonGhost, kit.ButtonXSmall
	v.clear.Hide()
	close := kit.NewButton("Esc", func() { v.modal.Hide() })
	close.Variant, close.Sizing = kit.ButtonGhost, kit.ButtonXSmall
	v.input.Trailing = kit.Row(4, v.clear, close)
	v.scroll = container.NewVScroll(kit.Inset(kit.Uniform(8), v.results))
	status := kit.Inset(kit.Symmetric(8, 12), kit.FillRow(8, 1, kit.Fixed(16, 16, v.activity), v.status))
	footer := kit.Inset(kit.Symmetric(10, 12), kit.LeadingRow(16, kit.NewText("folio", kit.TextBrand), kit.NewText("↑ ↓ Navigate   ↵ Open   Esc Close", kit.TextSmall)))
	bottom := kit.Column(0, status, kit.NewDivider(), footer)
	content := container.NewBorder(kit.Inset(kit.Uniform(12), v.input), bottom, nil, nil, v.scroll)
	v.modal = kit.ShowModal(a.window.Canvas(), content, 740, 520)
	a.searchModal = v.modal
	v.modal.OnClose = func() {
		v.closed = true
		cancel()
		if v.cancelQuery != nil {
			v.cancelQuery()
		}
		if v.timer != nil {
			v.timer.Stop()
		}
		v.activity.Stop()
		a.searchModal = nil
	}
	v.input.Entry.OnKey = func(key *fyne.KeyEvent) bool {
		switch key.Name {
		case fyne.KeyEscape:
			v.modal.Hide()
			return true
		case fyne.KeyDown:
			v.selectRow(v.selected + 1)
			return true
		case fyne.KeyUp:
			v.selectRow(v.selected - 1)
			return true
		}
		return false
	}
	v.input.Entry.OnSubmitted = func(string) {
		if v.selected >= 0 && v.selected < len(v.targets) {
			v.open(v.targets[v.selected])
		}
	}
	v.input.Entry.OnChanged = func(term string) { v.query(term, false) }
	v.render(true)
	async(a, func() (searchCatalog, error) {
		clients, err := a.deps.Directory.Clients(ctx)
		if err != nil {
			return searchCatalog{}, err
		}
		domains, err := a.deps.Directory.Domains(ctx)
		if err != nil {
			return searchCatalog{}, err
		}
		projects, err := a.deps.Projects.List(ctx, false)
		return searchCatalog{dir: directory{clients: clients, domains: domains}, projects: projects}, err
	}, func(catalog searchCatalog, err error) {
		if !v.active() {
			return
		}
		v.catalogLoading = false
		if err != nil {
			if a.handle(err) {
				return
			}
			v.catalogErr = err.Error()
		} else {
			v.catalog = catalog
		}
		v.render(false)
	})
	a.window.Canvas().Focus(v.input.Entry)
}

func (v *searchView) active() bool      { return !v.closed && v.a.current(v.visit) }
func (v *searchView) open(target route) { v.modal.Hide(); v.a.navigate(target) }

func (v *searchView) query(term string, immediate bool) {
	v.request++
	request := v.request
	if v.timer != nil {
		v.timer.Stop()
	}
	if v.cancelQuery != nil {
		v.cancelQuery()
	}
	v.hits = nil
	v.err = ""
	v.loading = strings.TrimSpace(term) != ""
	if term == "" {
		v.clear.Hide()
	} else {
		v.clear.Show()
	}
	v.input.Refresh()
	v.render(true)
	if !v.loading {
		return
	}
	ctx, cancel := context.WithCancel(v.ctx)
	v.cancelQuery = cancel
	run := func() {
		if !v.active() || v.request != request {
			return
		}
		async(v.a, func() ([]domain.SearchHit, error) { return v.a.deps.Records.Search(ctx, term) }, func(hits []domain.SearchHit, err error) {
			if !v.active() || v.request != request {
				return
			}
			v.loading = false
			if err != nil {
				if v.a.handle(err) {
					return
				}
				v.err = err.Error()
			} else {
				v.hits = hits
			}
			v.render(false)
		})
	}
	if immediate {
		run()
		return
	}
	delay := 200 * time.Millisecond
	if len(strings.Fields(term)) > 1 {
		delay = 700 * time.Millisecond
	}
	v.timer = time.AfterFunc(delay, func() { fyne.Do(run) })
}

func (v *searchView) render(reset bool) {
	previous := route{}
	hadSelection := v.selected >= 0 && v.selected < len(v.targets)
	if hadSelection {
		previous = v.targets[v.selected]
	}
	v.results.Objects = nil
	v.targets = nil
	v.rows = nil
	add := func(title, context, snippet string, target route) {
		index := len(v.targets)
		parts := kit.Column(4, kit.LeadingRow(12, kit.NewTruncatedText(title, kit.TextBody), kit.NewText(context, kit.TextSmall)))
		if snippet != "" {
			parts.Add(kit.NewPreview(snippet, 1, kit.SizeNameTextSmall))
		}
		row := kit.NewListRow(parts, func() { v.open(target) })
		row.OnHovered = func() { v.selectRow(index) }
		v.targets = append(v.targets, target)
		v.rows = append(v.rows, row)
		v.results.Add(row)
	}
	term := v.input.Entry.Text
	if target, ok := v.a.location(term); ok && strings.TrimSpace(term) != "" {
		add("Open pasted link", "↵", "", target)
	}
	if strings.TrimSpace(term) == "" {
		v.results.Add(kit.Inset(kit.Symmetric(6, 16), dimmer("Shortcuts")))
		add("View clients", "", "", route{})
	} else {
		places := domain.MatchPlaces(term, v.catalog.dir.clients, v.catalog.dir.domains, v.catalog.projects)
		for _, kind := range []string{"domain", "project"} {
			heading := false
			for _, place := range places {
				if place.Kind != kind {
					continue
				}
				if !heading {
					v.results.Add(kit.Inset(kit.Symmetric(6, 16), dimmer(capitalize(kind)+"s")))
					heading = true
				}
				add(place.Title, place.Context, "", route{client: place.Client, domain: place.Domain, project: place.Project})
			}
		}
		labels := map[string]string{"knowledge": "Knowledge", "ticket": "Tickets", "plan": "Plans", "doc": "Docs", "journal": "Journal"}
		for _, kind := range []string{"knowledge", "ticket", "plan", "doc", "journal"} {
			heading := false
			for _, hit := range v.hits {
				if hit.Kind != kind {
					continue
				}
				if !heading {
					v.results.Add(kit.Inset(kit.Symmetric(6, 16), dimmer(labels[kind])))
					heading = true
				}
				target := route{client: hit.ClientSlug, domain: hit.DomainSlug, project: hit.ProjectSlug}
				switch kind {
				case "knowledge":
					target = route{section: "knowledge", note: hit.Slug}
				case "ticket":
					target = target.withTicket(hit.Slug)
				case "plan":
					target = target.withPlan(hit.ID)
				default:
					target = target.withEntry("journal", hit.Slug)
				}
				add(hit.Title, hit.ProjectSlug, hit.Snippet, target)
			}
		}
		if len(v.targets) == 0 && !v.loading && !v.catalogLoading && v.err == "" {
			v.results.Add(kit.Inset(kit.Uniform(16), actionHint("No results for “"+strings.TrimSpace(term)+"”. Try a different title or keyword.")))
		}
		if v.err != "" {
			retry := kit.NewButton("Retry search", func() { v.query(v.input.Entry.Text, true) })
			retry.Variant, retry.Sizing = kit.ButtonOutline, kit.ButtonSmall
			v.results.Add(kit.Inset(kit.Uniform(12), retry))
		}
	}
	v.selected = 0
	if !reset && hadSelection {
		for index, target := range v.targets {
			if target == previous {
				v.selected = index
				break
			}
		}
	}
	for index, row := range v.rows {
		row.Selected = index == v.selected
	}
	v.results.Refresh()
	if reset {
		v.scroll.ScrollToTop()
	}
	if v.loading || v.catalogLoading {
		v.activity.Show()
		v.activity.Start()
	} else {
		v.activity.Stop()
		v.activity.Hide()
	}
	status := "Type to search tickets, plans, journal and knowledge."
	if v.loading {
		status = "Searching…"
	} else if strings.TrimSpace(term) != "" {
		status = fmt.Sprintf("%d results", len(v.targets))
	}
	v.status.Color = kit.ColorDim
	if v.err != "" {
		status = v.err
		v.status.Color = kit.ColorDestructive
	} else if v.catalogErr != "" {
		status = "Some locations could not be loaded. " + v.catalogErr
	}
	v.status.Text = status
	v.status.Refresh()
}

func (v *searchView) selectRow(index int) {
	if len(v.rows) == 0 {
		return
	}
	v.selected = (index + len(v.rows)) % len(v.rows)
	for index, row := range v.rows {
		row.Selected = index == v.selected
		row.Refresh()
	}
	row := v.rows[v.selected]
	position := v.a.fyne.Driver().AbsolutePositionForObject(row)
	viewport := v.a.fyne.Driver().AbsolutePositionForObject(v.scroll)
	if position.Y < viewport.Y {
		v.scroll.ScrollToOffset(fyne.NewPos(0, max(0, v.scroll.Offset.Y+position.Y-viewport.Y)))
	} else if bottom := position.Y + row.Size().Height; bottom > viewport.Y+v.scroll.Size().Height {
		v.scroll.ScrollToOffset(fyne.NewPos(0, v.scroll.Offset.Y+bottom-viewport.Y-v.scroll.Size().Height))
	}
}
