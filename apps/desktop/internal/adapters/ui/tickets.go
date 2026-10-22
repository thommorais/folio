package ui

import (
	"context"
	"fmt"
	"image/color"
	"slices"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

const (
	sectionTickets = "tickets"
	treeIndent     = 22
	treeElbow      = 20
)

var contextTags = []string{"api", "backend", "cli", "db", "design", "docs", "frontend", "infra", "mcp", "mobile", "tui", "web"}
var kindTags = []string{"bug", "chore", "decision", "deploy", "dx", "perf", "refactor", "release", "security", "spike", "test"}

var sortLabels = map[string]string{
	"title": "Title", "status": "Status", "priority": "Priority", "size": "Size",
	"position": "Position", "created": "Created", "updated": "Updated",
}

const defaultSortLabel = "Status, priority"

type ticketsState struct {
	filter   domain.TicketFilter
	expanded map[string]bool
}

func (a *App) ticketsState(projectKey string) *ticketsState {
	if a.tickets == nil {
		a.tickets = map[string]*ticketsState{}
	}
	s, ok := a.tickets[projectKey]
	if !ok {
		s = &ticketsState{expanded: map[string]bool{}}
		a.tickets[projectKey] = s
	}
	return s
}

func (r route) key() string { return r.client + "/" + r.domain + "/" + r.project }

type ticketsData struct {
	scope  projectScope
	found  bool
	issues []domain.Issue
}

func ticketsPage(a *App, r route) fyne.CanvasObject {
	state := a.ticketsState(r.key())
	body := kit.Column(kit.SpaceLarge, projectCrumbs(a, r, nil), projectNav(a, r))
	visit := a.visit
	archived := state.filter.Archived

	async(a, func() (ticketsData, error) {
		scope, found, err := loadScope(a, r)
		if err != nil || !found {
			return ticketsData{}, err
		}
		issues, err := a.deps.Content.Issues(context.Background(), scope.project.ID, archived)
		return ticketsData{scope: scope, found: true, issues: issues}, err
	}, func(data ticketsData, err error) {
		if !a.current(visit) {
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		if !data.found {
			body.Add(gone(r.project, "Back to "+r.domain, func() { a.navigate(route{client: r.client, domain: r.domain}) }))
			return
		}
		body.Objects[0] = projectCrumbs(a, r, &data.scope)
		view := &ticketsView{app: a, route: r, state: state, scope: data.scope, issues: data.issues, list: kit.Column(0)}
		body.Add(kit.Column(kit.SpaceMedium, view.filterBar(), view.list))
		view.renderList()
		body.Refresh()
	})
	return body
}

type ticketsView struct {
	app    *App
	route  route
	state  *ticketsState
	scope  projectScope
	issues []domain.Issue
	bar    *fyne.Container
	list   *fyne.Container
	menu   *kit.Menu

	onMenuChange func()
}

func (v *ticketsView) apply(change func(f *domain.TicketFilter)) {
	before := v.state.filter.Archived
	change(&v.state.filter)
	if v.state.filter.Archived != before {
		if v.menu != nil {
			v.menu.Hide()
		}
		v.app.navigate(v.route)
		return
	}
	v.renderBar()
	v.renderList()
}

func toggleValue[T comparable](values []T, value T) []T {
	if slices.Contains(values, value) {
		out := slices.DeleteFunc(slices.Clone(values), func(v T) bool { return v == value })
		if len(out) == 0 {
			return nil
		}
		return out
	}
	return append(slices.Clone(values), value)
}

func statusNames(statuses []domain.IssueStatus) string {
	names := make([]string, len(statuses))
	for i, s := range statuses {
		names[i] = strings.ToLower(statusLabel(s))
	}
	return strings.Join(names, ", ")
}

func (v *ticketsView) chips() []fyne.CanvasObject {
	f := v.state.filter
	var chips []fyne.CanvasObject
	if hidden := f.HiddenStatuses(); len(hidden) > 0 {
		chips = append(chips, kit.NewChip("Hiding "+statusNames(hidden), func() {
			v.apply(func(f *domain.TicketFilter) { f.Statuses = slices.Clone(domain.IssueStatuses) })
		}))
	}
	for _, s := range f.Statuses {
		chips = append(chips, kit.NewChip(statusLabel(s), func() {
			v.apply(func(f *domain.TicketFilter) { f.Statuses = toggleValue(f.Statuses, s) })
		}))
	}
	if f.Archived {
		chips = append(chips, kit.NewChip("Archived", func() { v.apply(func(f *domain.TicketFilter) { f.Archived = false }) }))
	}
	if f.Priority != "" {
		chips = append(chips, kit.NewChip(string(f.Priority), func() { v.apply(func(f *domain.TicketFilter) { f.Priority = "" }) }))
	}
	if len(f.Tags) > 0 {
		chips = append(chips, kit.NewChip(strings.Join(f.Tags, ", "), func() { v.apply(func(f *domain.TicketFilter) { f.Tags = nil }) }))
	}
	return chips
}

func (v *ticketsView) filterBar() fyne.CanvasObject {
	v.bar = container.NewStack()
	v.renderBar()
	return v.bar
}

func (v *ticketsView) renderBar() {
	f := v.state.filter
	search := kit.NewSearchInput("Search...")
	search.Icon, search.IconColor = kit.IconListSearch, kit.ColorDim
	search.Entry.SetText(f.Search)
	search.Entry.OnSubmitted = func(text string) {
		v.apply(func(f *domain.TicketFilter) { f.Search = text })
	}
	search.Entry.OnChanged = func(text string) {
		if text == "" && v.state.filter.Search != "" {
			v.apply(func(f *domain.TicketFilter) { f.Search = "" })
		}
	}
	chips := v.chips()
	filter := kit.NewLink("", kit.TextDim, nil)
	filter.Icon = kit.IconListFilter
	if len(chips) == 0 {
		filter.Color = kit.ColorDimmer
	}
	filter.OnTapped = func() { v.openFilterMenu(filter) }
	search.Trailing = container.NewCenter(filter)

	sortButton := kit.NewButton(defaultSortLabel, nil)
	sortButton.Variant, sortButton.Icon = kit.ButtonOutlineMuted, kit.IconListSort
	if f.Sort != nil {
		arrow, icon := "↑", kit.IconListSortAsc
		if f.Sort.Desc {
			arrow, icon = "↓", kit.IconListSortDesc
		}
		sortButton.Text, sortButton.Icon = sortLabels[f.Sort.Field]+" "+arrow, icon
	}
	sortButton.OnTapped = func() { v.openSortMenu(sortButton) }

	items := []fyne.CanvasObject{kit.Fixed(320, 0, search)}
	for _, c := range chips {
		items = append(items, container.NewCenter(c))
	}
	items = append(items, kit.Spacer(), sortButton)
	flex := len(items) - 2
	if v.app.deps.Tickets != nil {
		create := kit.NewIconButton(kit.IconPlus, func() {
			actions := &ticketActions{a: v.app, r: v.route, data: ticketData{scope: v.scope}, visit: v.app.visit}
			actions.issueForm(true)
		})
		items = append(items, create)
	}
	v.bar.Objects = []fyne.CanvasObject{kit.FillRow(kit.SpaceSmall, flex, items...)}
	v.bar.Refresh()
}

func (v *ticketsView) openFilterMenu(anchor fyne.CanvasObject) {
	v.menu = kit.ShowMenu(v.app.window.Canvas(), anchor, 220, v.filterRoot()...)
	v.onMenuChange = func() { v.menu.SetItems(v.filterRoot()...) }
}

func (v *ticketsView) filterRoot() []fyne.CanvasObject {
	sub := func(label string, items func() []fyne.CanvasObject) fyne.CanvasObject {
		item := kit.NewMenuItem(label, nil)
		item.Trailing = "›"
		item.OnTapped = func() { v.showSubmenu(label, items) }
		return item
	}
	archived := kit.NewCheckItem("Archived", v.state.filter.Archived, func() {
		v.apply(func(f *domain.TicketFilter) { f.Archived = !f.Archived })
	})
	return []fyne.CanvasObject{
		sub("Status", v.statusItems),
		sub("Priority", v.priorityItems),
		archived,
		sub("Tags", v.tagItems),
	}
}

func (v *ticketsView) showSubmenu(label string, items func() []fyne.CanvasObject) {
	back := kit.NewMenuItem("‹ "+label, func() { v.menu.SetItems(v.filterRoot()...) })
	back.Muted = true
	v.onMenuChange = func() {
		v.menu.SetItems(append([]fyne.CanvasObject{back, kit.NewDivider()}, items()...)...)
	}
	v.onMenuChange()
}

func (v *ticketsView) statusItems() []fyne.CanvasObject {
	statuses := v.state.filter.EffectiveStatuses()
	var out []fyne.CanvasObject
	for _, s := range domain.IssueStatuses {
		out = append(out, kit.NewCheckItem(statusLabel(s), slices.Contains(statuses, s), func() {
			v.apply(func(f *domain.TicketFilter) { f.Statuses = toggleValue(f.EffectiveStatuses(), s) })
			v.onMenuChange()
		}))
	}
	return out
}

func (v *ticketsView) priorityItems() []fyne.CanvasObject {
	var out []fyne.CanvasObject
	for _, p := range domain.Priorities {
		out = append(out, kit.NewCheckItem(string(p), v.state.filter.Priority == p, func() {
			v.apply(func(f *domain.TicketFilter) {
				if f.Priority == p {
					f.Priority = ""
				} else {
					f.Priority = p
				}
			})
			v.onMenuChange()
		}))
	}
	return out
}

func (v *ticketsView) tagItems() []fyne.CanvasObject {
	var out []fyne.CanvasObject
	for _, tag := range append(slices.Clone(contextTags), kindTags...) {
		out = append(out, kit.NewCheckItem(tag, slices.Contains(v.state.filter.Tags, tag), func() {
			v.apply(func(f *domain.TicketFilter) { f.Tags = toggleValue(f.Tags, tag) })
			v.onMenuChange()
		}))
	}
	scroll := container.NewVScroll(kit.Column(kit.SpaceXSmall, out...))
	scroll.SetMinSize(fyne.NewSize(0, 300))
	return []fyne.CanvasObject{scroll}
}

func (v *ticketsView) openSortMenu(anchor fyne.CanvasObject) {
	v.menu = kit.ShowMenu(v.app.window.Canvas(), anchor, 180, v.sortItems()...)
	v.onMenuChange = func() { v.menu.SetItems(v.sortItems()...) }
}

func (v *ticketsView) sortItems() []fyne.CanvasObject {
	current := v.state.filter.Sort
	var out []fyne.CanvasObject
	for _, field := range domain.TicketSortFields {
		item := kit.NewCheckItem(sortLabels[field], current != nil && current.Field == field, func() {
			next := domain.NextSort(v.state.filter.Sort, field)
			v.apply(func(f *domain.TicketFilter) { f.Sort = &next })
			v.onMenuChange()
		})
		if current != nil && current.Field == field {
			item.Trailing = "↑"
			if current.Desc {
				item.Trailing = "↓"
			}
		}
		out = append(out, item)
	}
	if current != nil {
		reset := kit.NewCheckItem("Reset to "+strings.ToLower(defaultSortLabel), false, func() {
			v.apply(func(f *domain.TicketFilter) { f.Sort = nil })
			v.onMenuChange()
		})
		reset.Muted = true
		out = append(out, reset)
	}
	return out
}

func (v *ticketsView) renderList() {
	f := v.state.filter
	var content fyne.CanvasObject
	switch {
	case f.Filtered():
		matches := domain.MatchTickets(v.issues, f)
		if len(matches) == 0 {
			content = kit.NewText("No tickets match.", kit.TextDim)
			break
		}
		var context []domain.Issue
		if !f.Archived {
			context = v.issues
		}
		content = v.tree(domain.BuildIssueTree(matches, context))
	default:
		roots := domain.Roots(v.issues, f)
		if len(roots) == 0 {
			content = kit.NewEmptyState("No tickets yet.", fmt.Sprintf(`folio ticket create "<title>" -p %s`, v.route.project))
			break
		}
		content = v.roots(roots)
	}
	v.list.Objects = []fyne.CanvasObject{content}
	v.list.Refresh()
}

func (v *ticketsView) tree(rows []domain.IssueRow) fyne.CanvasObject {
	items := make([]fyne.CanvasObject, 0, len(rows)*2)
	for i, row := range rows {
		if i > 0 && row.Depth == 0 {
			items = append(items, kit.NewDivider())
		}
		items = append(items, v.row(row, 0, nil, false))
	}
	return framed(items)
}

func (v *ticketsView) roots(roots []domain.Issue) fyne.CanvasObject {
	counts := domain.ChildCounts(v.issues, v.state.filter)
	var items []fyne.CanvasObject
	var walk func(issues []domain.Issue, depth int, guides []bool)
	walk = func(issues []domain.Issue, depth int, guides []bool) {
		for i, issue := range issues {
			if len(items) > 0 {
				items = append(items, kit.NewDivider())
			}
			last := i == len(issues)-1
			row := domain.IssueRow{Issue: issue, Depth: depth, IsLast: last, Guides: guides}
			var toggle func()
			if counts[issue.ID] > 0 {
				id := issue.ID
				toggle = func() {
					v.state.expanded[id] = !v.state.expanded[id]
					v.renderList()
				}
			}
			items = append(items, v.row(row, counts[issue.ID], toggle, v.state.expanded[issue.ID]))
			if counts[issue.ID] > 0 && v.state.expanded[issue.ID] {
				walk(domain.Children(v.issues, issue.ID, v.state.filter), depth+1, append(slices.Clone(guides), !last))
			}
		}
	}
	walk(roots, 0, nil)
	return framed(items)
}

func (v *ticketsView) row(row domain.IssueRow, children int, toggle func(), expanded bool) *ticketRow {
	t := newTicketRowWith(row, children, toggle, expanded)
	slug := row.Issue.Slug
	t.onTapped = func() { v.app.navigate(v.route.withTicket(slug)) }
	return t
}

func framed(items []fyne.CanvasObject) fyne.CanvasObject {
	box := kit.NewSurface("", kit.Column(0, items...))
	box.Stroke = kit.ColorBorder
	return box
}

type ticketRow struct {
	widget.BaseWidget
	row      domain.IssueRow
	children int
	toggle   func()
	expanded bool
	hovered  bool
	onTapped func()
}

func (t *ticketRow) Tapped(*fyne.PointEvent) {
	if t.onTapped != nil {
		t.onTapped()
	}
}

func (t *ticketRow) Cursor() desktop.Cursor { return desktop.PointerCursor }

func newTicketRowWith(row domain.IssueRow, children int, toggle func(), expanded bool) *ticketRow {
	t := &ticketRow{row: row, children: children, toggle: toggle, expanded: expanded}
	t.ExtendBaseWidget(t)
	return t
}

func (t *ticketRow) MouseIn(*desktop.MouseEvent) {
	t.hovered = true
	t.Refresh()
}

func (t *ticketRow) MouseMoved(*desktop.MouseEvent) {}

func (t *ticketRow) MouseOut() {
	t.hovered = false
	t.Refresh()
}

func (t *ticketRow) content() fyne.CanvasObject {
	issue := t.row.Issue
	opts := lineOptions{muted: issue.Status.Terminal() || t.row.IsContext, hideTags: t.row.IsContext}
	if t.children > 0 {
		opts.titleBadge = kit.NewBadge(fmt.Sprint(t.children), kit.BadgeMuted)
	}
	if !t.row.IsContext {
		if issue.Wayfinder != "" {
			opts.extra = append(opts.extra, kit.NewBadge(issue.Wayfinder, kit.BadgeMuted))
		}
		if issue.ExternalRef != "" {
			ref := kit.NewBadge(issue.ExternalRef, kit.BadgeMuted)
			ref.Mono = true
			opts.extra = append(opts.extra, ref)
		}
	}
	parts := []fyne.CanvasObject{issueLineWith(issue, opts)}
	if !t.row.IsContext && strings.TrimSpace(issue.Body) != "" {
		parts = append(parts, kit.Inset(kit.Insets{Left: 52}, kit.NewPreview(issue.Body, 1, kit.SizeNameTextSmall)))
	}
	return kit.Inset(kit.Symmetric(10, kit.SpaceMedium), kit.Column(4, parts...))
}

func (t *ticketRow) CreateRenderer() fyne.WidgetRenderer {
	r := &ticketRowRenderer{row: t, bg: canvas.NewRectangle(color.Transparent), body: t.content()}
	if t.toggle != nil {
		r.toggle = newExpander(t.expanded, t.toggle)
	}
	r.guides = guideLines(t.row)
	r.Refresh()
	return r
}

type ticketRowRenderer struct {
	row    *ticketRow
	bg     *canvas.Rectangle
	guides []*guide
	toggle *expander
	body   fyne.CanvasObject
}

type guide struct {
	rect     *canvas.Rectangle
	x        float32
	toElbow  bool
	vertical bool
}

func guideLines(row domain.IssueRow) []*guide {
	if row.Depth == 0 {
		return nil
	}
	var out []*guide
	for level, continues := range row.Guides {
		if continues {
			out = append(out, &guide{rect: canvas.NewRectangle(nil), x: float32(level*treeIndent + treeIndent/2), vertical: true})
		}
	}
	trunk := float32((row.Depth-1)*treeIndent + treeIndent/2)
	out = append(out,
		&guide{rect: canvas.NewRectangle(nil), x: trunk, vertical: true, toElbow: row.IsLast},
		&guide{rect: canvas.NewRectangle(nil), x: trunk},
	)
	return out
}

func (r *ticketRowRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	for _, g := range r.guides {
		switch {
		case g.vertical && g.toElbow:
			g.rect.Move(fyne.NewPos(g.x, -1))
			g.rect.Resize(fyne.NewSize(1, treeElbow+1))
		case g.vertical:
			g.rect.Move(fyne.NewPos(g.x, -1))
			g.rect.Resize(fyne.NewSize(1, size.Height+2))
		default:
			g.rect.Move(fyne.NewPos(g.x, treeElbow))
			g.rect.Resize(fyne.NewSize(8, 1))
		}
	}
	x := float32(r.row.row.Depth * treeIndent)
	if r.toggle != nil {
		r.toggle.Move(fyne.NewPos(x, 0))
		r.toggle.Resize(fyne.NewSize(40, size.Height))
		x += 40
	}
	r.body.Move(fyne.NewPos(x, 0))
	r.body.Resize(fyne.NewSize(size.Width-x, size.Height))
}

func (r *ticketRowRenderer) MinSize() fyne.Size {
	m := r.body.MinSize()
	extra := float32(r.row.row.Depth * treeIndent)
	if r.toggle != nil {
		extra += 40
	}
	return fyne.NewSize(m.Width+extra, m.Height)
}

func (r *ticketRowRenderer) Refresh() {
	r.bg.FillColor = color.Transparent
	if r.row.hovered {
		r.bg.FillColor = kit.WithAlpha(kit.Color(kit.ColorAccent), 0.4)
	}
	r.bg.Refresh()
	for _, g := range r.guides {
		g.rect.FillColor = kit.Color(kit.ColorBorder)
		g.rect.Refresh()
	}
}

func (r *ticketRowRenderer) Objects() []fyne.CanvasObject {
	out := []fyne.CanvasObject{r.bg}
	for _, g := range r.guides {
		out = append(out, g.rect)
	}
	if r.toggle != nil {
		out = append(out, r.toggle)
	}
	return append(out, r.body)
}

func (r *ticketRowRenderer) Destroy() {}

type expander struct {
	widget.BaseWidget
	open     bool
	onTapped func()
	hovered  bool
}

func newExpander(open bool, onTapped func()) *expander {
	e := &expander{open: open, onTapped: onTapped}
	e.ExtendBaseWidget(e)
	return e
}

func (e *expander) Tapped(*fyne.PointEvent) { e.onTapped() }
func (e *expander) Cursor() desktop.Cursor  { return desktop.PointerCursor }

func (e *expander) MouseIn(*desktop.MouseEvent) {
	e.hovered = true
	e.Refresh()
}

func (e *expander) MouseMoved(*desktop.MouseEvent) {}

func (e *expander) MouseOut() {
	e.hovered = false
	e.Refresh()
}

func (e *expander) CreateRenderer() fyne.WidgetRenderer {
	icon := kit.NewIcon(kit.IconChevronRight)
	r := &expanderRenderer{exp: e, bg: canvas.NewRectangle(color.Transparent), border: canvas.NewRectangle(color.Transparent), icon: icon}
	r.Refresh()
	return r
}

type expanderRenderer struct {
	exp    *expander
	bg     *canvas.Rectangle
	border *canvas.Rectangle
	icon   *kit.Icon
}

func (r *expanderRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.border.Move(fyne.NewPos(size.Width-1, 0))
	r.border.Resize(fyne.NewSize(1, size.Height))
	r.icon.Move(fyne.NewPos((size.Width-16)/2, 12))
	r.icon.Resize(fyne.NewSquareSize(16))
}

func (r *expanderRenderer) MinSize() fyne.Size { return fyne.NewSize(40, 0) }

func (r *expanderRenderer) Refresh() {
	r.bg.FillColor = color.Transparent
	r.icon.Color = kit.ColorDim
	if r.exp.hovered {
		r.bg.FillColor = kit.Color(kit.ColorAccent)
		r.icon.Color = theme.ColorNameForeground
	}
	r.icon.Name = kit.IconChevronRight
	if r.exp.open {
		r.icon.Name = kit.IconChevronDown
	}
	r.bg.Refresh()
	r.border.FillColor = kit.Color(kit.ColorBorder)
	r.border.Refresh()
	r.icon.Refresh()
}

func (r *expanderRenderer) Objects() []fyne.CanvasObject {
	return []fyne.CanvasObject{r.bg, r.border, r.icon}
}

func (r *expanderRenderer) Destroy() {}
