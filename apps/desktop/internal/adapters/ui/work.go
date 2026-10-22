package ui

import (
	"context"
	"fmt"
	"image/color"
	"math"
	"strconv"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

const (
	workWindowDays = 30
	workWeeks      = 12
	dateTimeLayout = "1/2/2006, 3:04:05 PM"
)

type projectScope struct {
	client  domain.Client
	domain  domain.Domain
	project domain.Project
}

func loadScope(a *App, r route) (projectScope, bool, error) {
	dir, err := loadDirectory(a)
	if err != nil {
		return projectScope{}, false, err
	}
	client, ok := dir.client(r.client)
	if !ok {
		return projectScope{}, false, nil
	}
	for _, d := range dir.domainsOf(client) {
		if d.Slug != r.domain {
			continue
		}
		projects, err := a.deps.Projects.InDomain(context.Background(), d.ID)
		if err != nil {
			return projectScope{}, false, err
		}
		for _, p := range projects {
			if p.Slug == r.project {
				return projectScope{client: client, domain: d, project: p}, true, nil
			}
		}
	}
	return projectScope{}, false, nil
}

var projectSections = []struct {
	id    string
	label string
	built bool
}{
	{sectionTickets, "Tickets", true},
	{"plans", "Plans", true},
	{"journal", "Journal", true},
	{"logs", "Logs", true},
}

func projectNav(a *App, r route) fyne.CanvasObject {
	labels := make([]string, len(projectSections))
	current := -1
	for i, s := range projectSections {
		labels[i] = s.label
		if s.id == r.section {
			current = i
		}
	}
	tabs := kit.NewTabs(kit.TabsUnderline, labels...)
	tabs.Selected = current
	tabs.OnChanged = func(index int) {
		if index < 0 {
			return
		}
		if !projectSections[index].built {
			tabs.Select(current)
			return
		}
		next := route{client: r.client, domain: r.domain, project: r.project}
		next.section = projectSections[index].id
		a.navigate(next)
	}
	return kit.Column(0, kit.Row(0, tabs), kit.NewDivider())
}

func sectionLabel(id string) string {
	for _, s := range projectSections {
		if s.id == id {
			return s.label
		}
	}
	return ""
}

func projectCrumbs(a *App, r route, scope *projectScope) fyne.CanvasObject {
	return projectCrumbsWithLeaf(a, r, scope, "")
}

func projectCrumbsWithLeaf(a *App, r route, scope *projectScope, leaf string) fyne.CanvasObject {
	clientLabel, domainLabel := r.client, r.domain
	if scope != nil {
		clientLabel, domainLabel = scope.client.Name, scope.domain.Name
	}
	items := []kit.Crumb{
		{Label: clientLabel, OnTapped: func() { a.navigate(route{client: r.client}) }},
		{Label: domainLabel, OnTapped: func() { a.navigate(route{client: r.client, domain: r.domain}) }},
		{Label: r.project, OnTapped: func() { a.navigate(route{client: r.client, domain: r.domain, project: r.project}) }},
	}
	if label := sectionLabel(r.section); label != "" && r.section != "logs" {
		section := route{client: r.client, domain: r.domain, project: r.project, section: r.section}
		items = append(items, kit.Crumb{Label: label, OnTapped: func() { a.navigate(section) }})
	}
	if leaf != "" && r.section != "logs" {
		items = append(items, kit.Crumb{Label: leaf})
	} else if r.ticket != "" {
		items = append(items, kit.Crumb{Label: r.ticket})
	} else if r.entry != "" && r.section == "journal" {
		items = append(items, kit.Crumb{Label: r.entry})
	}
	return crumbs(a, items...)
}

type workData struct {
	route    route
	scope    projectScope
	found    bool
	issues   []domain.Issue
	entries  []domain.Entry
	handoffs []domain.Entry
	plans    []domain.Plan
}

func loadWork(a *App, r route) (workData, error) {
	scope, found, err := loadScope(a, r)
	if err != nil || !found {
		return workData{found: false}, err
	}
	ctx := context.Background()
	content := a.deps.Content
	id := scope.project.ID

	var issues []domain.Issue
	var logs, resolutions, handoffs []domain.Entry
	var plans []domain.Plan
	err = parallel(
		func() (err error) { issues, err = content.Issues(ctx, id, false); return },
		func() (err error) {
			logs, err = content.Entries(ctx, id, domain.EntryFilter{Kind: domain.EntryLog})
			return
		},
		func() (err error) {
			resolutions, err = content.Entries(ctx, id, domain.EntryFilter{Kind: domain.EntryResolution})
			return
		},
		func() (err error) {
			handoffs, err = content.Entries(ctx, id, domain.EntryFilter{Kind: domain.EntryHandoff})
			return
		},
		func() (err error) { plans, err = content.Plans(ctx, id); return },
	)
	if err != nil {
		return workData{}, err
	}
	return workData{
		route: r, scope: scope, found: true, issues: issues,
		entries: append(logs, resolutions...), handoffs: handoffs, plans: plans,
	}, nil
}

func projectPage(a *App, r route) fyne.CanvasObject {
	body := kit.Column(kit.SpaceLarge, projectCrumbs(a, r, nil), projectNav(a, r))
	visit := a.visit

	async(a, func() (workData, error) { return loadWork(a, r) }, func(data workData, err error) {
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
		body.Add(workView(a, data, time.Now()))
		body.Refresh()
	})
	return body
}

func workView(a *App, data workData, now time.Time) fyne.CanvasObject {
	sections := []fyne.CanvasObject{summary(data, now)}
	if s := needsInputSection(a, data); s != nil {
		sections = append(sections, s)
	}
	if s := lastLogSection(a, data); s != nil {
		sections = append(sections, s)
	}
	if s := handoffsSection(a, data); s != nil {
		sections = append(sections, s)
	}
	return kit.Column(kit.SpaceMedium, sections...)
}

func statCard(label string, value int, detail string) fyne.CanvasObject {
	number := kit.NewText(strconv.Itoa(value), kit.TextBody)
	number.TextSize = 20
	bottom := []fyne.CanvasObject{number}
	if detail != "" {
		bottom = append(bottom, container.NewVBox(kit.Spacer(), kit.NewText(detail, kit.TextSmall)))
	}
	content := kit.Column(0, kit.NewText(label, kit.TextSmall), kit.Spacer(), kit.Row(kit.SpaceSmall, bottom...))
	return kit.NewBox(kit.Fixed(0, 110-40, content), kit.Uniform(20))
}

func summary(data workData, now time.Time) fyne.CanvasObject {
	totals := domain.Totals(data.issues, data.entries, now, workWindowDays)
	blocked := ""
	if totals.Blocked > 0 {
		blocked = fmt.Sprintf("%d blocked", totals.Blocked)
	}
	cards := kit.Grid(4, 12,
		statCard(fmt.Sprintf("Done, last %d days", workWindowDays), totals.Done, plural(totals.Points, "point", "points")),
		statCard("In progress", totals.InProgress, blocked),
		statCard("Open", totals.Open, ""),
		statCard(fmt.Sprintf("Logs, last %d days", workWindowDays), totals.Logs, ""),
	)
	parts := []fyne.CanvasObject{kit.SectionHeader("Summary", 0, false), cards}
	if len(data.issues) > 0 {
		weeks := domain.WeeklyActivity(data.issues, data.entries, now, workWeeks)
		parts = append(parts, kit.Columns([]int{8, 4}, 12, shippedChart(weeks), statusCard(domain.StatusBreakdown(data.issues))))
	}
	return kit.Column(kit.SpaceSmall, parts...)
}

func oneDecimal(v float64) string {
	return strconv.FormatFloat(math.Round(v*10)/10, 'f', -1, 64)
}

func bigNumber(text string) *kit.Text {
	t := kit.NewText(text, kit.TextBody)
	t.TextSize = 30
	return t
}

func legendSwatch(swatch fyne.CanvasObject, label string) fyne.CanvasObject {
	return kit.Row(kit.SpaceSmall, container.NewCenter(swatch), kit.NewText(label, kit.TextSmall))
}

func shippedChart(weeks []domain.WeekActivity) fyne.CanvasObject {
	total := 0
	for _, w := range weeks {
		total += w.Done
	}
	average := float64(total) / float64(len(weeks))

	square := canvas.NewRectangle(kit.Color(theme.ColorNameForeground))
	square.SetMinSize(fyne.NewSquareSize(8))
	legend := kit.Row(kit.SpaceMedium, legendSwatch(square, "Weekly"), legendSwatch(newDash(16), "Average"))

	first := kit.NewText(shortDate(weeks[0].Start), kit.TextCaption)
	first.TextSize = 10
	last := kit.NewText("This week", kit.TextCaption)
	last.TextSize = 10

	return kit.NewBox(kit.Column(0,
		kit.NewText("Tickets done per week", kit.TextDim),
		kit.Inset(kit.Insets{Top: 4}, bigNumber(oneDecimal(average))),
		kit.Inset(kit.Insets{Top: kit.SpaceSmall}, legend),
		kit.Inset(kit.Insets{Top: kit.SpaceLarge}, newWeekBars(weeks, average)),
		kit.Inset(kit.Insets{Top: kit.SpaceSmall}, kit.FillRow(0, 1, first, kit.Spacer(), last)),
	), kit.Uniform(kit.SpaceLarge))
}

func statusCard(counts []domain.StatusCount) fyne.CanvasObject {
	total := 0
	for _, c := range counts {
		total += c.Count
	}

	segments := make([]fyne.CanvasObject, len(counts))
	weights := make([]int, len(counts))
	rows := make([]fyne.CanvasObject, len(counts))
	for i, c := range counts {
		bar := canvas.NewRectangle(statusTone(c.Status))
		bar.SetMinSize(fyne.NewSize(0, 8))
		segments[i], weights[i] = bar, c.Count

		dot := canvas.NewRectangle(statusTone(c.Status))
		dot.SetMinSize(fyne.NewSquareSize(8))
		label := kit.NewText(statusLabel(c.Status), kit.TextSmall)
		count := kit.NewText(strconv.Itoa(c.Count), kit.TextSmall)
		count.Color = theme.ColorNameForeground
		pct := kit.NewText(fmt.Sprintf("%d%%", int(math.Round(float64(c.Count)*100/float64(total)))), kit.TextSmall)
		pct.Color, pct.Alignment = kit.ColorDimmer, fyne.TextAlignTrailing
		rows[i] = kit.FillRow(kit.SpaceSmall, 1, container.NewCenter(dot), label, count, kit.Fixed(40, 0, pct))
	}

	return kit.NewBox(kit.Column(0,
		kit.NewText("Tickets by status", kit.TextDim),
		kit.Inset(kit.Insets{Top: 4}, bigNumber(strconv.Itoa(total))),
		kit.Inset(kit.Insets{Top: kit.SpaceLarge}, kit.Columns(weights, 2, segments...)),
		kit.Inset(kit.Insets{Top: kit.SpaceLarge}, kit.Column(kit.SpaceSmall, rows...)),
	), kit.Uniform(kit.SpaceLarge))
}

func needsInputSection(a *App, data workData) fyne.CanvasObject {
	waiting := domain.NeedsInput(data.issues)
	if len(waiting) == 0 {
		return nil
	}
	rows := make([]fyne.CanvasObject, len(waiting))
	for i, issue := range waiting {
		var extra []fyne.CanvasObject
		if issue.Wayfinder != "" {
			extra = append(extra, kit.NewBadge(issue.Wayfinder, kit.BadgeMuted))
		}
		slug := issue.Slug
		rows[i] = kit.NewListRow(issueLine(issue, extra...), func() { a.navigate(data.route.withTicket(slug)) })
	}
	return kit.Column(kit.SpaceSmall, kit.SectionHeader("Needs your input", len(waiting), true), kit.NewBorderedList(rows...))
}

func metaLine(parts ...fyne.CanvasObject) fyne.CanvasObject {
	items := make([]fyne.CanvasObject, 0, len(parts)*2)
	for i, p := range parts {
		if i > 0 {
			dot := kit.NewText("·", kit.TextSmall)
			dot.Color = kit.ColorDimmer
			items = append(items, dot)
		}
		items = append(items, p)
	}
	return kit.Wrap(kit.SpaceSmall, items...)
}

func metaLink(text string, onTapped func()) fyne.CanvasObject {
	if onTapped == nil {
		return dimmer(text)
	}
	link := kit.NewLink(text, kit.TextSmall, onTapped)
	link.Color = kit.ColorDimmer
	return link
}

func dimmer(text string) *kit.Text {
	t := kit.NewText(text, kit.TextSmall)
	t.Color = kit.ColorDimmer
	return t
}

func lastLogSection(a *App, data workData) fyne.CanvasObject {
	var last *domain.Entry
	for i := range data.entries {
		if data.entries[i].Kind == domain.EntryLog {
			last = &data.entries[i]
			break
		}
	}
	if last == nil {
		return nil
	}
	meta := []fyne.CanvasObject{dimmer(last.CreatedAt.Local().Format(dateTimeLayout))}
	if target, ok := domain.LogTargetOf(*last, data.issues, data.plans); ok {
		var open func()
		if target.Kind == "ticket" {
			open = func() { a.navigate(data.route.withTicket(target.Ref)) }
		}
		meta = append(meta, metaLink(target.Title, open))
	}
	box := kit.NewBox(kit.Column(4, kit.NewPreview(last.Body, 3, theme.SizeNameText), metaLine(meta...)), kit.Symmetric(12, kit.SpaceMedium))
	return kit.Column(kit.SpaceSmall, kit.SectionHeader("Last log", 0, false), box)
}

func liveHandoffs(handoffs []domain.Entry, issues []domain.Issue) []domain.Entry {
	var out []domain.Entry
	for _, h := range handoffs {
		if ticket, ok := issueByID(issues, h.IssueID); ok && ticket.Status.Terminal() {
			continue
		}
		out = append(out, h)
	}
	return out
}

func issueByID(issues []domain.Issue, id string) (domain.Issue, bool) {
	for _, i := range issues {
		if i.ID == id {
			return i, true
		}
	}
	return domain.Issue{}, false
}

func handoffsSection(a *App, data workData) fyne.CanvasObject {
	live := liveHandoffs(data.handoffs, data.issues)
	if len(live) == 0 {
		return nil
	}
	rows := make([]fyne.CanvasObject, len(live))
	for i, h := range live {
		meta := []fyne.CanvasObject{dimmer(h.CreatedAt.Local().Format(dateTimeLayout))}
		if ticket, ok := issueByID(data.issues, h.IssueID); ok {
			slug := ticket.Slug
			meta = append(meta, metaLink(ticket.Title, func() { a.navigate(data.route.withTicket(slug)) }))
		}
		if h.Branch != "" {
			branch := dimmer(h.Branch)
			branch.Variant = kit.TextMono
			meta = append(meta, branch)
		}
		text := kit.Column(4, kit.NewPreview(h.Body, 3, theme.SizeNameText), metaLine(meta...))
		rows[i] = kit.Inset(kit.Symmetric(12, kit.SpaceMedium), kit.FillRow(kit.SpaceMedium, 0, text, copyResume(a, "folio resume "+h.IssueID)))
	}
	return kit.Column(kit.SpaceSmall, kit.SectionHeader("Handoffs", len(live), true), kit.NewBorderedList(rows...))
}

func copyResume(a *App, command string) fyne.CanvasObject {
	b := kit.NewButton("Copy resume", nil)
	b.Variant, b.Sizing, b.Icon = kit.ButtonOutline, kit.ButtonSmall, kit.IconCopy
	b.OnTapped = func() {
		a.fyne.Clipboard().SetContent(command)
		b.Text, b.Icon = "Copied", kit.IconCheck
		b.Refresh()
		time.AfterFunc(2*time.Second, func() {
			fyne.Do(func() {
				b.Text, b.Icon = "Copy resume", kit.IconCopy
				b.Refresh()
			})
		})
	}
	return container.NewVBox(b)
}

type dash struct {
	widget.BaseWidget
	width float32
}

func newDash(width float32) *dash {
	d := &dash{width: width}
	d.ExtendBaseWidget(d)
	return d
}

func (d *dash) CreateRenderer() fyne.WidgetRenderer {
	var segments []fyne.CanvasObject
	for x := float32(0); x < d.width; x += 4 {
		seg := canvas.NewRectangle(kit.Color(kit.ColorDim))
		seg.Move(fyne.NewPos(x, 0))
		seg.Resize(fyne.NewSize(2, 2))
		segments = append(segments, seg)
	}
	return &staticRenderer{objects: segments, min: fyne.NewSize(d.width, 2)}
}

type staticRenderer struct {
	objects []fyne.CanvasObject
	min     fyne.Size
}

func (r *staticRenderer) Layout(fyne.Size)             {}
func (r *staticRenderer) MinSize() fyne.Size           { return r.min }
func (r *staticRenderer) Refresh()                     {}
func (r *staticRenderer) Objects() []fyne.CanvasObject { return r.objects }
func (r *staticRenderer) Destroy()                     {}

type weekBars struct {
	widget.BaseWidget
	weeks   []domain.WeekActivity
	average float64
}

func newWeekBars(weeks []domain.WeekActivity, average float64) *weekBars {
	w := &weekBars{weeks: weeks, average: average}
	w.ExtendBaseWidget(w)
	return w
}

func (w *weekBars) CreateRenderer() fyne.WidgetRenderer {
	r := &weekBarsRenderer{chart: w}
	for range w.weeks {
		r.bars = append(r.bars, canvas.NewRectangle(color.Transparent))
	}
	r.Refresh()
	return r
}

type weekBarsRenderer struct {
	chart  *weekBars
	bars   []*canvas.Rectangle
	dashes []*canvas.Rectangle
	size   fyne.Size
}

const weekBarsHeight float32 = 160

func (r *weekBarsRenderer) peak() float64 {
	peak := 1.0
	for _, w := range r.chart.weeks {
		peak = math.Max(peak, float64(w.Done))
	}
	return peak
}

func (r *weekBarsRenderer) Layout(size fyne.Size) {
	r.size = size
	n := float32(len(r.bars))
	gap := float32(6)
	width := (size.Width - gap*(n-1)) / n
	peak := r.peak()
	for i, bar := range r.bars {
		done := r.chart.weeks[i].Done
		h := float32(float64(done)/peak) * size.Height
		if done > 0 {
			h = max(h, 2)
		}
		bar.Move(fyne.NewPos(float32(i)*(width+gap), size.Height-h))
		bar.Resize(fyne.NewSize(width, h))
	}

	y := size.Height - float32(r.chart.average/peak)*size.Height
	count := int(size.Width / 6)
	for len(r.dashes) < count {
		r.dashes = append(r.dashes, canvas.NewRectangle(kit.Color(kit.ColorDim)))
	}
	for i, d := range r.dashes {
		d.Hidden = i >= count
		d.Move(fyne.NewPos(float32(i)*6, y))
		d.Resize(fyne.NewSize(3, 1))
	}
}

func (r *weekBarsRenderer) MinSize() fyne.Size { return fyne.NewSize(0, weekBarsHeight) }

func (r *weekBarsRenderer) Refresh() {
	for _, bar := range r.bars {
		bar.FillColor = kit.Color(theme.ColorNameForeground)
		bar.Refresh()
	}
	for _, d := range r.dashes {
		d.FillColor = kit.Color(kit.ColorDim)
		d.Refresh()
	}
	r.Layout(r.size)
}

func (r *weekBarsRenderer) Objects() []fyne.CanvasObject {
	out := make([]fyne.CanvasObject, 0, len(r.bars)+len(r.dashes))
	for _, b := range r.bars {
		out = append(out, b)
	}
	for _, d := range r.dashes {
		out = append(out, d)
	}
	return out
}

func (r *weekBarsRenderer) Destroy() {}
