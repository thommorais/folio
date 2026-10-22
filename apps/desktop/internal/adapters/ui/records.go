package ui

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

func (r route) withPlan(id string) route {
	r.section, r.plan, r.ticket, r.entry = "plans", id, "", ""
	return r
}

func (r route) withEntry(section, ref string) route {
	r.section, r.entry, r.ticket, r.plan = section, ref, "", ""
	return r
}

func (a *App) contentFilter(r route) *domain.ContentFilter {
	if a.contentFilters == nil {
		a.contentFilters = map[string]*domain.ContentFilter{}
	}
	key := r.key() + "/" + r.section
	if a.contentFilters[key] == nil {
		a.contentFilters[key] = &domain.ContentFilter{}
	}
	return a.contentFilters[key]
}

type recordsData struct {
	scope   projectScope
	found   bool
	issues  []domain.Issue
	plans   []domain.Plan
	entries []domain.Entry
}

func loadRecords(a *App, r route) (recordsData, error) {
	scope, found, err := loadScope(a, r)
	if err != nil || !found {
		return recordsData{}, err
	}
	ctx := context.Background()
	data := recordsData{scope: scope, found: true}
	var kinds []domain.EntryKind
	if r.section == "logs" {
		kinds = []domain.EntryKind{domain.EntryLog}
	} else if r.section == "journal" {
		kinds = domain.JournalKinds
	}
	entries := make([][]domain.Entry, len(kinds))
	tasks := []func() error{
		func() (err error) { data.issues, err = a.deps.Content.Issues(ctx, scope.project.ID, false); return },
		func() (err error) { data.plans, err = a.deps.Content.Plans(ctx, scope.project.ID); return },
	}
	for i, kind := range kinds {
		tasks = append(tasks, func() (err error) {
			entries[i], err = a.deps.Content.Entries(ctx, scope.project.ID, domain.EntryFilter{Kind: kind})
			return
		})
	}
	if err := parallel(tasks...); err != nil {
		return recordsData{}, err
	}
	for _, kind := range entries {
		data.entries = append(data.entries, kind...)
	}
	return data, nil
}

func recordsPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(24, projectCrumbs(a, r, nil), projectNav(a, r))
	visit := a.visit
	async(a, func() (recordsData, error) { return loadRecords(a, r) }, func(data recordsData, err error) {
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
		view := &recordsView{a: a, r: r, data: data, filter: a.contentFilter(r), bar: container.NewStack(), list: kit.Column(24)}
		view.renderBar()
		view.renderList()
		body.Add(kit.Column(16, view.bar, view.list))
		body.Refresh()
	})
	return body
}

type recordsView struct {
	a      *App
	r      route
	data   recordsData
	filter *domain.ContentFilter
	bar    *fyne.Container
	list   *fyne.Container
	menu   *kit.Menu
}

func (v *recordsView) change(change func()) {
	change()
	v.renderBar()
	v.renderList()
}

func (v *recordsView) renderBar() {
	f := v.filter
	placeholder := "Search plans..."
	if v.r.section == "logs" {
		placeholder = "Search the logs..."
	} else if v.r.section == "journal" {
		placeholder = "Search the journal..."
	}
	search := kit.NewSearchInput(placeholder)
	search.Entry.SetText(f.Search)
	search.Entry.OnChanged = func(term string) { f.Search = term; v.renderList() }
	filter := kit.NewLink("", kit.TextDim, nil)
	filter.Icon = kit.IconListFilter
	filter.OnTapped = func() { v.menu = kit.ShowMenu(v.a.window.Canvas(), filter, 240, v.filterItems()...) }
	search.Trailing = container.NewCenter(filter)
	items := []fyne.CanvasObject{kit.Fixed(320, 0, search)}
	chip := func(text string, clear func()) {
		items = append(items, container.NewCenter(kit.NewChip(text, func() { v.change(clear) })))
	}
	if v.r.section == "plans" {
		if f.Statuses == nil {
			chip("Hiding done, abandoned", func() { f.Statuses = slices.Clone(domain.PlanStatuses) })
		}
		for _, s := range f.Statuses {
			chip(capitalize(s), func() { f.Statuses = toggleValue(f.Statuses, s) })
		}
	}
	if len(f.Kinds) > 0 {
		names := []string{}
		for _, k := range f.Kinds {
			names = append(names, entryKindLabel(k))
		}
		chip(strings.Join(names, ", "), func() { f.Kinds = nil })
	}
	if len(f.Tags) > 0 {
		chip(strings.Join(f.Tags, ", "), func() { f.Tags = nil })
	}
	if f.TicketID != "" {
		label := f.TicketID
		if t, ok := issueByID(v.data.issues, f.TicketID); ok {
			label = t.Title
		}
		chip(label, func() { f.TicketID = "" })
	}
	if f.PlanID != "" {
		label := f.PlanID
		for _, p := range v.data.plans {
			if p.ID == f.PlanID {
				label = p.Title
			}
		}
		chip(label, func() { f.PlanID = "" })
	}
	sortButton := kit.NewButton("Newest", nil)
	sortButton.Variant, sortButton.Icon = kit.ButtonOutlineMuted, kit.IconListSort
	if f.Sort != nil {
		arrow := "↑"
		if f.Sort.Desc {
			arrow = "↓"
		}
		sortButton.Text = capitalize(f.Sort.Field) + " " + arrow
	}
	sortButton.OnTapped = func() {
		v.menu = kit.ShowMenu(v.a.window.Canvas(), sortButton, 180, v.sortItems()...)
		v.menu.SetSideOffset(6)
	}
	items = append(items, kit.Spacer(), sortButton)
	v.bar.Objects = []fyne.CanvasObject{kit.FillRow(8, len(items)-2, items...)}
	v.bar.Refresh()
}

func (v *recordsView) filterItems() []fyne.CanvasObject {
	items := []fyne.CanvasObject{}
	add := func(label string, build func() []fyne.CanvasObject) {
		item := kit.NewMenuItem(label, nil)
		item.Trailing = "›"
		item.OnTapped = func() { v.submenu(label, build) }
		items = append(items, item)
	}
	if v.r.section == "plans" {
		add("Status", v.statusItems)
	}
	if v.r.section == "journal" {
		add("Type", v.kindItems)
	}
	add("Ticket", v.ticketItems)
	if v.r.section == "logs" {
		add("Plan", v.planItems)
	} else {
		add("Tags", v.tagItems)
	}
	return items
}

func (v *recordsView) submenu(label string, build func() []fyne.CanvasObject) {
	back := kit.NewMenuItem("‹ "+label, func() { v.menu.SetItems(v.filterItems()...) })
	contents := kit.Column(4, build()...)
	scroll := container.NewVScroll(contents)
	scroll.SetMinSize(fyne.NewSize(0, min(300, contents.MinSize().Height)))
	v.menu.SetItems(back, kit.NewDivider(), scroll)
}

func (v *recordsView) statusItems() []fyne.CanvasObject {
	statuses := v.filter.Statuses
	if statuses == nil {
		statuses = domain.DefaultPlanStatuses
	}
	items := []fyne.CanvasObject{}
	for _, s := range domain.PlanStatuses {
		items = append(items, kit.NewCheckItem(capitalize(s), slices.Contains(statuses, s), func() {
			v.change(func() { v.filter.Statuses = toggleValue(statuses, s) })
			v.submenu("Status", v.statusItems)
		}))
	}
	return items
}

func (v *recordsView) kindItems() []fyne.CanvasObject {
	items := []fyne.CanvasObject{}
	for _, k := range domain.JournalKinds {
		items = append(items, kit.NewCheckItem(entryKindLabel(k), slices.Contains(v.filter.Kinds, k), func() {
			v.change(func() { v.filter.Kinds = toggleValue(v.filter.Kinds, k) })
			v.submenu("Type", v.kindItems)
		}))
	}
	return items
}

func (v *recordsView) ticketItems() []fyne.CanvasObject {
	items := []fyne.CanvasObject{}
	for _, t := range v.data.issues {
		items = append(items, kit.NewCheckItem(t.Title, v.filter.TicketID == t.ID, func() {
			v.change(func() {
				if v.filter.TicketID == t.ID {
					v.filter.TicketID = ""
				} else {
					v.filter.TicketID = t.ID
				}
				if v.r.section == "logs" {
					v.filter.PlanID = ""
				}
			})
			v.submenu("Ticket", v.ticketItems)
		}))
	}
	if len(items) == 0 {
		items = append(items, kit.NewText("No tickets found", kit.TextSmall))
	}
	return items
}

func (v *recordsView) planItems() []fyne.CanvasObject {
	items := []fyne.CanvasObject{}
	for _, p := range v.data.plans {
		items = append(items, kit.NewCheckItem(p.Title, v.filter.PlanID == p.ID, func() {
			v.change(func() {
				if v.filter.PlanID == p.ID {
					v.filter.PlanID = ""
				} else {
					v.filter.PlanID = p.ID
				}
				v.filter.TicketID = ""
			})
			v.submenu("Plan", v.planItems)
		}))
	}
	if len(items) == 0 {
		items = append(items, kit.NewText("No plans found", kit.TextSmall))
	}
	return items
}

func (v *recordsView) tagItems() []fyne.CanvasObject {
	items := []fyne.CanvasObject{}
	for _, tag := range append(slices.Clone(contextTags), kindTags...) {
		items = append(items, kit.NewCheckItem(tag, slices.Contains(v.filter.Tags, tag), func() {
			v.change(func() { v.filter.Tags = toggleValue(v.filter.Tags, tag) })
			v.submenu("Tags", v.tagItems)
		}))
	}
	return items
}

func (v *recordsView) sortItems() []fyne.CanvasObject {
	fields := []string{"title", "status", "created", "updated"}
	if v.r.section == "logs" {
		fields = []string{"created", "updated"}
	} else if v.r.section == "journal" {
		fields = []string{"title", "slug", "created", "updated"}
	}
	items := []fyne.CanvasObject{}
	for _, field := range fields {
		item := kit.NewCheckItem(capitalize(field), v.filter.Sort != nil && v.filter.Sort.Field == field, func() {
			v.change(func() { s := domain.NextSort(v.filter.Sort, field); v.filter.Sort = &s })
			v.menu.SetItems(v.sortItems()...)
		})
		if v.filter.Sort != nil && v.filter.Sort.Field == field {
			item.Trailing = "↑"
			if v.filter.Sort.Desc {
				item.Trailing = "↓"
			}
		}
		items = append(items, item)
	}
	if v.filter.Sort != nil {
		items = append(items, kit.NewCheckItem("Reset to newest", false, func() { v.change(func() { v.filter.Sort = nil }); v.menu.SetItems(v.sortItems()...) }))
	}
	return items
}

func (v *recordsView) renderList() {
	v.list.Objects = nil
	if v.r.section == "plans" {
		groups := domain.GroupPlans(domain.MatchPlans(v.data.plans, *v.filter), v.data.issues)
		for _, group := range groups {
			parts := []fyne.CanvasObject{}
			if group.Ticket != nil {
				t := *group.Ticket
				parts = append(parts, kit.NewLink("Ticket · "+t.Title, kit.TextSmall, func() { v.a.navigate(v.r.withTicket(t.Slug)) }))
			} else if len(groups) > 1 {
				parts = append(parts, dimmer("No parent"))
			}
			rows := []fyne.CanvasObject{}
			for _, p := range group.Plans {
				rows = append(rows, planListRow(p, func() { v.a.navigate(v.r.withPlan(p.ID)) }))
			}
			parts = append(parts, kit.NewBorderedList(rows...))
			v.list.Add(kit.Column(8, parts...))
		}
	} else {
		rows := []fyne.CanvasObject{}
		for _, e := range domain.MatchEntries(v.data.entries, *v.filter, v.r.section == "logs") {
			ref := e.Slug
			if v.r.section == "logs" {
				ref = e.ID
			}
			rows = append(rows, entryListRow(e, v.r.section == "logs", v.data.issues, v.data.plans, func() { v.a.navigate(v.r.withEntry(v.r.section, ref)) }))
		}
		if len(rows) > 0 {
			v.list.Add(kit.NewBorderedList(rows...))
		}
	}
	if len(v.list.Objects) == 0 {
		message, command := "No active plans.", fmt.Sprintf(`folio plan create "<title>" -p %s`, v.r.project)
		if v.r.section == "logs" {
			message, command = "No logs yet.", fmt.Sprintf(`folio worklog write "<what happened>" -p %s`, v.r.project)
		}
		if v.r.section == "journal" {
			message, command = "No entries yet.", fmt.Sprintf(`folio journal write "<title>" -p %s`, v.r.project)
		}
		if v.filter.Filtered() {
			noun := "plans"
			if v.r.section == "logs" {
				noun = "logs"
			}
			if v.r.section == "journal" {
				noun = "entries"
			}
			v.list.Add(dimmer("No " + noun + " match."))
		} else {
			v.list.Add(kit.NewEmptyState(message, command))
		}
	}
	v.list.Refresh()
}

func planListRow(p domain.Plan, onTap func()) fyne.CanvasObject {
	title := kit.NewTruncatedText(p.Title, kit.TextBody)
	if p.Status == "done" {
		title.Color = kit.ColorDim
	}
	parts := []fyne.CanvasObject{kit.LeadingRow(16, title, kit.NewText(capitalize(p.Status), kit.TextSmall))}
	if strings.TrimSpace(p.Goal) != "" {
		parts = append(parts, kit.NewPreview(p.Goal, 2, kit.SizeNameTextSmall))
	}
	if len(p.Tags) > 0 {
		parts = append(parts, kit.Wrap(8, tagBadges(p.Tags)...))
	}
	return kit.NewListRow(kit.Column(8, parts...), onTap)
}

func entryKindLabel(kind domain.EntryKind) string {
	if kind == domain.EntryDoc {
		return "Doc"
	}
	return capitalize(string(kind))
}

func entryMeta(e domain.Entry) []fyne.CanvasObject {
	items := []fyne.CanvasObject{}
	if e.Branch != "" {
		items = append(items, kit.NewText(e.Branch, kit.TextMono))
	}
	if e.ExternalRef != "" {
		items = append(items, kit.NewBadge(e.ExternalRef, kit.BadgeMuted))
	}
	if e.PR != "" {
		items = append(items, kit.NewText("#"+e.PR, kit.TextMono))
	}
	return append(items, tagBadges(e.Tags)...)
}

func entryListRow(e domain.Entry, logs bool, issues []domain.Issue, plans []domain.Plan, onTap func()) fyne.CanvasObject {
	parts := []fyne.CanvasObject{}
	if !logs {
		parts = append(parts, kit.LeadingRow(16, kit.NewTruncatedText(e.Title, kit.TextBody), kit.Row(12, kit.NewBadge(entryKindLabel(e.Kind), kit.BadgeMuted), dimmer(e.CreatedAt.Local().Format("Jan 2")))))
	}
	if strings.TrimSpace(e.Body) != "" {
		lines := 2
		if logs {
			lines = 3
		}
		parts = append(parts, kit.NewPreview(e.Body, lines, kit.SizeNameTextSmall))
	}
	if logs {
		meta := e.CreatedAt.Local().Format("Jan 2, 3:04 PM")
		if t, ok := issueByID(issues, e.IssueID); ok {
			meta += " · " + t.Title
		} else if e.IssueID == "" {
			for _, p := range plans {
				if p.ID == e.PlanID {
					meta += " · " + p.Title
				}
			}
		}
		if e.Branch != "" {
			meta += " · " + e.Branch
		}
		parts = append(parts, actionHint(meta))
	} else if meta := entryMeta(e); len(meta) > 0 {
		parts = append(parts, kit.Wrap(8, meta...))
	}
	return kit.NewListRow(kit.Column(8, parts...), onTap)
}

type recordDetail struct {
	data  recordsData
	plan  domain.Plan
	entry domain.Entry
	logs  []domain.Entry
}

func loadRecordDetail(a *App, r route) (recordDetail, error) {
	scope, found, err := loadScope(a, r)
	if err != nil || !found {
		return recordDetail{}, err
	}
	ctx := context.Background()
	data := recordDetail{data: recordsData{scope: scope, found: true}}
	if r.section == "plans" {
		data.plan, err = a.deps.Records.Plan(ctx, r.plan)
		if err == nil && data.plan.ProjectID != scope.project.ID {
			err = domain.ErrNotFound
		}
	} else {
		if r.section == "logs" {
			data.entry, err = a.deps.Records.Entry(ctx, r.entry)
		} else {
			data.entry, err = a.deps.Records.EntryBySlug(ctx, scope.project.ID, r.entry)
		}
		if err == nil && (data.entry.ProjectID != scope.project.ID || (r.section == "logs" && data.entry.Kind != domain.EntryLog) || (r.section == "journal" && !slices.Contains(domain.JournalKinds, data.entry.Kind))) {
			err = domain.ErrNotFound
		}
	}
	if err != nil {
		return data, err
	}
	var active, archived []domain.Issue
	err = parallel(
		func() (err error) { active, err = a.deps.Content.Issues(ctx, scope.project.ID, false); return },
		func() (err error) { archived, err = a.deps.Content.Issues(ctx, scope.project.ID, true); return },
		func() (err error) { data.data.plans, err = a.deps.Content.Plans(ctx, scope.project.ID); return },
		func() (err error) {
			if r.section == "plans" {
				data.logs, err = a.deps.Content.Entries(ctx, scope.project.ID, domain.EntryFilter{Kind: domain.EntryLog, PlanID: data.plan.ID})
			}
			return
		},
	)
	data.data.issues = append(active, archived...)
	return data, err
}

func recordDetailPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(24, projectCrumbs(a, r, nil), projectNav(a, r))
	visit := a.visit
	async(a, func() (recordDetail, error) { return loadRecordDetail(a, r) }, func(data recordDetail, err error) {
		if !a.current(visit) {
			return
		}
		if errors.Is(err, domain.ErrNotFound) || (err == nil && !data.data.found) {
			ref := r.plan
			if ref == "" {
				ref = r.entry
			}
			back := r
			back.plan, back.entry = "", ""
			body.Add(gone(ref, "Back to "+r.section, func() { a.navigate(back) }))
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		label := data.plan.Title
		if r.section != "plans" {
			label = data.entry.Title
			if r.section == "logs" {
				label = "Log, " + data.entry.CreatedAt.Local().Format("Jan 2, 2006, 3:04 PM")
			}
		}
		body.Objects[0] = projectCrumbsWithLeaf(a, r, &data.data.scope, label)
		if r.section == "plans" {
			body.Add(planDetailView(a, r, data))
		} else {
			body.Add(entryDetailView(a, r, data, label))
		}
		body.Refresh()
	})
	return body
}

func parentLink(a *App, r route, label string, target route) fyne.CanvasObject {
	return kit.Row(6, container.NewCenter(kit.NewIcon(kit.IconArrowUp)), kit.NewLink(label, kit.TextSmall, func() { a.navigate(target) }))
}

func planDetailView(a *App, r route, data recordDetail) fyne.CanvasObject {
	p := data.plan
	target, label := r.withPlan(""), "Plans"
	if t, ok := issueByID(data.data.issues, p.IssueID); ok {
		target, label = r.withTicket(t.Slug), t.Title
	}
	steps := []domain.Issue{}
	for _, t := range data.data.issues {
		if t.PlanID == p.ID && !t.Archived {
			steps = append(steps, t)
		}
	}
	progress := domain.StepProgress(steps)
	meta := []fyne.CanvasObject{kit.NewBadge(capitalize(p.Status), kit.BadgeNeutral), dimmer("Updated " + p.UpdatedAt.Local().Format("Jan 2, 2006"))}
	if progress.Total > 0 {
		meta = append(meta, dimmer(fmt.Sprintf("%d of %d done", progress.Done, progress.Total)))
	}
	meta = append(meta, tagBadges(p.Tags)...)
	heading := fyne.CanvasObject(kit.NewWrappedText(p.Title, kit.TextHeading))
	if a.deps.Tickets != nil {
		share := kit.NewButton("Share", func() { (&ticketActions{a: a, r: r, visit: a.visit, sharePlan: p}).share() })
		share.Variant, share.Sizing, share.Icon = kit.ButtonOutline, kit.ButtonSmall, kit.IconLink
		heading = kit.FillRow(16, 0, heading, share)
	}
	parts := []fyne.CanvasObject{kit.Column(12, parentLink(a, r, label, target), heading, kit.Wrap(12, meta...))}
	if strings.TrimSpace(p.Goal) == "" {
		parts = append(parts, dimmer("This plan has no goal yet."))
	} else {
		parts = append(parts, kit.NewMarkdownBody(p.Goal))
	}
	if len(steps) > 0 {
		rows := []fyne.CanvasObject{}
		for _, step := range domain.SortIssues(steps, nil) {
			rows = append(rows, kit.NewListRow(issueLine(step), func() { a.navigate(r.withTicket(step.Slug)) }))
		}
		parts = append(parts, kit.Column(8, sectionHeading("Tickets"), kit.NewBorderedList(rows...)))
	}
	if log := linkedWorkLog(a, r, data.logs); log != nil {
		parts = append(parts, log)
	}
	return kit.Column(32, parts...)
}

func entryDetailView(a *App, r route, data recordDetail, title string) fyne.CanvasObject {
	e := data.entry
	meta := []fyne.CanvasObject{}
	if r.section == "journal" {
		meta = append(meta, kit.NewBadge(entryKindLabel(e.Kind), kit.BadgeMuted), kit.NewText(e.Slug, kit.TextMono), dimmer(e.CreatedAt.Local().Format("Jan 2, 2006")))
	}
	meta = append(meta, entryMeta(e)...)
	header := kit.Column(12, kit.NewWrappedText(title, kit.TextHeading))
	if len(meta) > 0 {
		header.Add(kit.Wrap(12, meta...))
	}
	if t, ok := issueByID(data.data.issues, e.IssueID); ok {
		header.Add(parentLink(a, r, "under "+t.Title, r.withTicket(t.Slug)))
	} else if e.IssueID == "" {
		for _, p := range data.data.plans {
			if p.ID == e.PlanID {
				header.Add(parentLink(a, r, "under "+p.Title, r.withPlan(p.ID)))
			}
		}
	}
	body := fyne.CanvasObject(dimmer("This entry is empty."))
	if r.section == "logs" {
		body = dimmer("This log is empty.")
	}
	if strings.TrimSpace(e.Body) != "" {
		body = kit.NewMarkdownBody(e.Body)
	}
	return kit.Column(32, header, body)
}

func linkedWorkLog(a *App, r route, entries []domain.Entry) fyne.CanvasObject {
	if len(entries) == 0 {
		return nil
	}
	rows := []fyne.CanvasObject{}
	for _, e := range entries {
		rows = append(rows, kit.NewListRow(kit.Column(4, kit.NewMarkdownBody(e.Body), dimmer(e.CreatedAt.Local().Format(dateTimeLayout))), func() { a.navigate(r.withEntry("logs", e.ID)) }))
	}
	return kit.Column(8, sectionHeading("Work log"), kit.NewBorderedList(rows...))
}
