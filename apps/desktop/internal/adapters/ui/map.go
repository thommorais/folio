package ui

import (
	"crypto/sha256"
	"fmt"
	"math"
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

const mapNodeWidth, mapNodeHeight, mapGapX, mapGapY float32 = 200, 56, 32, 52

type mapBox struct {
	issue domain.Issue
	pos   fyne.Position
}
type mapWidget struct {
	widget.BaseWidget
	graph  domain.MapGraph
	known  []domain.Issue
	boxes  []mapBox
	size   fyne.Size
	focus  string
	onOpen func(domain.Issue)
}

func newMap(root string, issues []domain.Issue, onOpen func(domain.Issue)) *mapWidget {
	g := domain.BuildMapGraph(root, issues)
	counts := map[int]int{}
	for _, n := range g.Nodes {
		counts[n.Rank]++
	}
	widest := float32(0)
	for _, count := range counts {
		widest = max(widest, float32(count)*mapNodeWidth+float32(count-1)*mapGapX)
	}
	m := &mapWidget{graph: g, known: issues, onOpen: onOpen}
	m.size.Width = widest
	for _, n := range g.Nodes {
		width := float32(counts[n.Rank])*mapNodeWidth + float32(counts[n.Rank]-1)*mapGapX
		pos := fyne.NewPos((widest-width)/2+float32(n.Order)*(mapNodeWidth+mapGapX), float32(n.Rank)*(mapNodeHeight+mapGapY))
		m.boxes = append(m.boxes, mapBox{n.Issue, pos})
		m.size.Height = max(m.size.Height, pos.Y+mapNodeHeight)
	}
	m.ExtendBaseWidget(m)
	return m
}
func (m *mapWidget) hit(pos fyne.Position) *mapBox {
	for index, box := range m.boxes {
		if pos.X >= box.pos.X && pos.X <= box.pos.X+mapNodeWidth && pos.Y >= box.pos.Y && pos.Y <= box.pos.Y+mapNodeHeight {
			return &m.boxes[index]
		}
	}
	return nil
}
func (m *mapWidget) Tapped(e *fyne.PointEvent) {
	if box := m.hit(e.Position); box != nil && m.onOpen != nil {
		m.onOpen(box.issue)
	}
}
func (m *mapWidget) Cursor() desktop.Cursor        { return desktop.PointerCursor }
func (m *mapWidget) MouseIn(e *desktop.MouseEvent) { m.MouseMoved(e) }
func (m *mapWidget) MouseOut()                     { m.focus = ""; m.Refresh() }
func (m *mapWidget) MouseMoved(e *desktop.MouseEvent) {
	focus := ""
	if box := m.hit(e.Position); box != nil {
		focus = box.issue.ID
	}
	if focus != m.focus {
		m.focus = focus
		m.Refresh()
	}
}

func (m *mapWidget) svg() string {
	fg, border, bg := hexOf(kit.Color(theme.ColorNameForeground)), hexOf(kit.Color(kit.ColorBorder)), hexOf(kit.Color(theme.ColorNameBackground))
	var b strings.Builder
	fmt.Fprintf(&b, `<svg xmlns="http://www.w3.org/2000/svg" width="%g" height="%g" viewBox="0 0 %g %g">`, m.size.Width, m.size.Height, m.size.Width, m.size.Height)
	positions := map[string]fyne.Position{}
	for _, box := range m.boxes {
		positions[box.issue.ID] = box.pos
	}
	reached := domain.ConnectedMap(m.graph.Edges, m.focus)
	opacity := func(ids ...string) string {
		if m.focus == "" {
			return "1"
		}
		for _, id := range ids {
			if !reached[id] {
				return ".2"
			}
		}
		return "1"
	}
	for _, edge := range m.graph.Edges {
		from, to := positions[edge.From], positions[edge.To]
		x1, y1, x2, y2 := from.X+mapNodeWidth/2, from.Y+mapNodeHeight, to.X+mapNodeWidth/2, to.Y
		if from.Y > to.Y {
			y1, y2 = from.Y, to.Y+mapNodeHeight
		}
		stroke, extra, path := border, "", ""
		if edge.Kind == "relates" {
			if from.X > to.X {
				from, to = to, from
			}
			x1, y1, x2, y2 = from.X+mapNodeWidth, from.Y+mapNodeHeight/2, to.X, to.Y+mapNodeHeight/2
			lift := max(float32(24), float32(math.Abs(float64(x2-x1)))/3)
			path = fmt.Sprintf("M%g %gC%g %g %g %g %g %g", x1, y1, x1+lift, y1, x2-lift, y2, x2, y2)
			extra = ` stroke-dasharray="2 3"`
		} else {
			turn := y1 + mapGapY/2
			path = fmt.Sprintf("M%g %gV%gH%gV%g", x1, y1, turn, x2, y2)
			if edge.Kind == "blocks" {
				stroke = fg
			}
		}
		fmt.Fprintf(&b, `<path d="%s" fill="none" stroke="%s" opacity="%s"%s/>`, path, stroke, opacity(edge.From, edge.To), extra)
		if edge.Kind == "blocks" {
			base := y2 - 5
			if y2 < y1 {
				base = y2 + 5
			}
			fmt.Fprintf(&b, `<path d="M%g %gL%g %gL%g %gZ" fill="%s" opacity="%s"/>`, x2-3, base, x2, y2, x2+3, base, fg, opacity(edge.From, edge.To))
		}
	}
	for _, box := range m.boxes {
		fill, fillOpacity, extra := bg, "1", ""
		switch {
		case box.issue.Status == domain.StatusDone:
			fill, fillOpacity = fg, ".15"
		case box.issue.Status == domain.StatusCancelled:
			fill = "none"
			extra = ` stroke-dasharray="3 3"`
		case box.issue.Blocked || box.issue.Status == domain.StatusBlocked:
			fill = bg
		case box.issue.Status == domain.StatusInProgress:
			fill, fillOpacity = fg, ".08"
		}
		fmt.Fprintf(&b, `<rect x="%g" y="%g" width="200" height="56" fill="%s" fill-opacity="%s" stroke="%s" opacity="%s"%s/>`, box.pos.X, box.pos.Y, fill, fillOpacity, border, opacity(box.issue.ID), extra)
		if !box.issue.Status.Terminal() && (box.issue.Blocked || box.issue.Status == domain.StatusBlocked) {
			for offset := float32(-56); offset < 200; offset += 6 {
				start, end := max(float32(0), -offset), min(float32(56), 200-offset)
				fmt.Fprintf(&b, `<path d="M%g %gL%g %g" stroke="%s" opacity="%s"/>`, box.pos.X+offset+start, box.pos.Y+start, box.pos.X+offset+end, box.pos.Y+end, border, opacity(box.issue.ID))
			}
		}
	}
	b.WriteString("</svg>")
	return b.String()
}

func (m *mapWidget) CreateRenderer() fyne.WidgetRenderer {
	r := &mapRenderer{m: m, image: canvas.NewImageFromResource(nil)}
	for _, box := range m.boxes {
		title := kit.NewTruncatedText(box.issue.Title, kit.TextSmall)
		subtitle := box.issue.Wayfinder
		if subtitle == "" {
			subtitle = "ticket"
		}
		if waiting := domain.OpenBlockers(box.issue, m.known); waiting > 0 {
			subtitle += fmt.Sprintf(" · waits on %d", waiting)
		}
		sub := kit.NewTruncatedText(subtitle, kit.TextCaption)
		r.titles = append(r.titles, title)
		r.subs = append(r.subs, sub)
	}
	r.Refresh()
	return r
}

type mapRenderer struct {
	m            *mapWidget
	image        *canvas.Image
	titles, subs []*kit.Text
}

func (r *mapRenderer) MinSize() fyne.Size { return r.m.size }
func (r *mapRenderer) Layout(fyne.Size) {
	r.image.Move(fyne.NewPos(0, 0))
	r.image.Resize(r.m.size)
	for index, box := range r.m.boxes {
		r.titles[index].Move(box.pos.Add(fyne.NewPos(10, 11)))
		r.titles[index].Resize(fyne.NewSize(mapNodeWidth-20, 18))
		r.subs[index].Move(box.pos.Add(fyne.NewPos(10, 30)))
		r.subs[index].Resize(fyne.NewSize(mapNodeWidth-20, 16))
	}
}
func (r *mapRenderer) Refresh() {
	data := []byte(r.m.svg())
	r.image.Resource = fyne.NewStaticResource(fmt.Sprintf("map-%x.svg", sha256.Sum256(data)), data)
	r.image.Refresh()
	reached := domain.ConnectedMap(r.m.graph.Edges, r.m.focus)
	for index, box := range r.m.boxes {
		tone := theme.ColorNameForeground
		if box.issue.Status.Terminal() {
			tone = kit.ColorDim
		}
		if r.m.focus != "" && !reached[box.issue.ID] {
			tone = kit.ColorDimmer
		}
		r.titles[index].Color = tone
		r.titles[index].Refresh()
	}
	r.Layout(r.m.size)
}
func (r *mapRenderer) Objects() []fyne.CanvasObject {
	out := []fyne.CanvasObject{r.image}
	for index := range r.titles {
		out = append(out, r.titles[index], r.subs[index])
	}
	return out
}
func (r *mapRenderer) Destroy() {}

func mapFrontier(a *App, r route, ticket domain.Issue, known, children []domain.Issue) fyne.CanvasObject {
	if len(children) == 0 {
		return dimmer("No decision tickets on this map yet.")
	}
	graph := newMap(ticket.ID, append([]domain.Issue{ticket}, children...), func(t domain.Issue) { a.navigate(r.withTicket(t.Slug)) })
	scroll := container.NewHScroll(graph)
	scroll.SetMinSize(fyne.NewSize(0, graph.size.Height+16))
	parts := []fyne.CanvasObject{sectionHeading("The map"), scroll, actionHint("Fill is the status: hatched is blocked, dashed is cancelled. An arrow points from a blocker to what it holds up; a dotted line is a relation. Hover a node to see only what it touches.")}
	groups := domain.PartitionMap(children)
	for _, group := range []struct {
		label  string
		issues []domain.Issue
		ledger bool
	}{{"Takeable", groups.Takeable, false}, {"Blocked", groups.Blocked, false}, {"Claimed", groups.Claimed, false}, {"Decisions so far", groups.Decided, true}, {"Out of scope", groups.OutOfScope, true}} {
		if len(group.issues) == 0 {
			continue
		}
		rows := []fyne.CanvasObject{}
		for _, t := range group.issues {
			extra := []fyne.CanvasObject{}
			if t.Wayfinder != "" {
				extra = append(extra, kit.NewBadge(t.Wayfinder, kit.BadgeMuted))
			}
			if waiting := domain.OpenBlockers(t, known); waiting > 0 && !group.ledger {
				extra = append(extra, dimmer(fmt.Sprintf("waits on %d", waiting)))
			}
			line := kit.LeadingRow(12, kit.NewTruncatedText(t.Title, kit.TextBody), kit.Row(12, extra...))
			content := kit.Column(4, line)
			if group.ledger && t.Resolution != "" {
				content.Add(kit.NewTruncatedText(t.Resolution, kit.TextSmall))
			}
			rows = append(rows, kit.NewListRow(content, func() { a.navigate(r.withTicket(t.Slug)) }))
		}
		parts = append(parts, kit.Column(8, sectionHeading(fmt.Sprintf("%s (%d)", group.label, len(group.issues))), kit.NewBorderedList(rows...)))
	}
	return kit.Column(16, parts...)
}
