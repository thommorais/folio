package ui

import (
	"fmt"
	"image/color"
	"strings"
	"unicode/utf16"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

var tagTones = []color.NRGBA{
	kit.ToneSky, kit.ToneViolet, kit.ToneEmerald, kit.ToneAmber,
	kit.ToneRose, kit.ToneTeal, kit.ToneOrange, kit.ToneIndigo,
}

func tagTone(tag string) color.NRGBA {
	var hash uint32
	for _, r := range strings.ToLower(strings.TrimSpace(tag)) {
		hash = hash*31 + uint32(utf16.Encode([]rune{r})[0])
	}
	return tagTones[hash%uint32(len(tagTones))]
}

var statusLabels = map[domain.IssueStatus]string{
	domain.StatusOpen:       "Open",
	domain.StatusInProgress: "In progress",
	domain.StatusBlocked:    "Blocked",
	domain.StatusPending:    "Pending",
	domain.StatusDone:       "Done",
	domain.StatusCancelled:  "Cancelled",
}

func statusLabel(s domain.IssueStatus) string { return statusLabels[s] }

func statusTone(s domain.IssueStatus) color.Color {
	switch s {
	case domain.StatusInProgress:
		return kit.ToneAmber
	case domain.StatusBlocked:
		return kit.Color(kit.ColorDestructive)
	case domain.StatusPending:
		return kit.ToneSky
	case domain.StatusDone:
		return kit.ToneIndigo
	case domain.StatusCancelled:
		return kit.Color(kit.ColorDimmer)
	}
	return kit.Color(kit.ColorDim)
}

func hexOf(c color.Color) string {
	n := color.NRGBAModel.Convert(c).(color.NRGBA)
	return fmt.Sprintf("#%02x%02x%02x", n.R, n.G, n.B)
}

func statusSVG(s domain.IssueStatus, tone, background string) string {
	var body string
	ring := `<circle cx="7" cy="7" r="5.5" fill="none" stroke="` + tone + `" stroke-width="1.5"/>`
	disc := `<circle cx="7" cy="7" r="6.25" fill="` + tone + `"/>`
	switch s {
	case domain.StatusOpen:
		body = `<circle cx="7" cy="7" r="5.5" fill="none" stroke="` + tone + `" stroke-width="1.5" stroke-dasharray="2.2 1.6"/>`
	case domain.StatusInProgress:
		body = ring + `<path d="M7 3.5a3.5 3.5 0 0 1 0 7z" fill="` + tone + `"/>`
	case domain.StatusBlocked:
		body = ring + `<path d="M7 4.2v3.4" fill="none" stroke="` + tone + `" stroke-width="1.5" stroke-linecap="round"/><circle cx="7" cy="9.8" r="0.85" fill="` + tone + `"/>`
	case domain.StatusPending:
		body = ring + `<path d="M7 4v3.3l2 1.2" fill="none" stroke="` + tone + `" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`
	case domain.StatusDone:
		body = disc + `<path d="M4.4 7.1l1.8 1.8 3.4-3.6" fill="none" stroke="` + background + `" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`
	case domain.StatusCancelled:
		body = disc + `<path d="M5 5l4 4M9 5l-4 4" fill="none" stroke="` + background + `" stroke-width="1.5" stroke-linecap="round"/>`
	}
	return `<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14">` + body + `</svg>`
}

var priorityFilled = map[domain.Priority]int{domain.PriorityLow: 1, domain.PriorityMedium: 2, domain.PriorityHigh: 3}

func prioritySVG(p domain.Priority, tone string) string {
	var b strings.Builder
	b.WriteString(`<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14">`)
	for bar := 0; bar < 3; bar++ {
		opacity := "0.25"
		if bar < priorityFilled[p] {
			opacity = "1"
		}
		fmt.Fprintf(&b, `<rect x="%.1f" y="%d" width="3" height="%.1f" rx="0.75" fill="%s" opacity="%s"/>`,
			1.5+float64(bar)*4, 9-bar*3, 3.5+float64(bar)*3, tone, opacity)
	}
	b.WriteString(`</svg>`)
	return b.String()
}

type glyph struct {
	widget.BaseWidget
	svg   func() string
	alpha float64
}

func newGlyph(svg func() string) *glyph {
	g := &glyph{svg: svg, alpha: 1}
	g.ExtendBaseWidget(g)
	return g
}

func (g *glyph) CreateRenderer() fyne.WidgetRenderer {
	img := canvas.NewImageFromResource(nil)
	img.FillMode = canvas.ImageFillContain
	r := &glyphRenderer{glyph: g, img: img}
	r.Refresh()
	return r
}

type glyphRenderer struct {
	glyph *glyph
	img   *canvas.Image
}

func (r *glyphRenderer) Layout(size fyne.Size) {
	r.img.Resize(fyne.NewSquareSize(14))
	r.img.Move(fyne.NewPos((size.Width-14)/2, (size.Height-14)/2))
}

func (r *glyphRenderer) MinSize() fyne.Size { return fyne.NewSquareSize(14) }

func (r *glyphRenderer) Refresh() {
	svg := r.glyph.svg()
	r.img.Resource = fyne.NewStaticResource(fmt.Sprintf("glyph-%x.svg", hash(svg)), []byte(svg))
	r.img.Translucency = 1 - r.glyph.alpha
	r.img.Refresh()
}

func (r *glyphRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.img} }
func (r *glyphRenderer) Destroy()                     {}

func hash(s string) uint32 {
	var h uint32 = 2166136261
	for i := 0; i < len(s); i++ {
		h = (h ^ uint32(s[i])) * 16777619
	}
	return h
}

func statusGlyph(s domain.IssueStatus) *glyph {
	return newGlyph(func() string {
		return statusSVG(s, hexOf(statusTone(s)), hexOf(kit.Color(theme.ColorNameBackground)))
	})
}

func priorityGlyph(p domain.Priority, muted bool) *glyph {
	g := newGlyph(func() string { return prioritySVG(p, hexOf(kit.Color(kit.ColorDim))) })
	if muted {
		g.alpha = 0.5
	}
	return g
}

func tagBadges(tags []string) []fyne.CanvasObject {
	out := make([]fyne.CanvasObject, 0, len(tags))
	for _, tag := range tags {
		b := kit.NewBadge(tag, kit.BadgeMuted)
		b.Dot = tagTone(tag)
		out = append(out, container.NewCenter(b))
	}
	return out
}

func shortDate(t interface{ Format(string) string }) string {
	return t.Format("Jan 2")
}

type lineOptions struct {
	muted      bool
	hideTags   bool
	titleBadge fyne.CanvasObject
	extra      []fyne.CanvasObject
}

func issueLine(issue domain.Issue, extra ...fyne.CanvasObject) fyne.CanvasObject {
	return issueLineWith(issue, lineOptions{muted: issue.Status.Terminal(), extra: extra})
}

func issueLineWith(issue domain.Issue, o lineOptions) fyne.CanvasObject {
	title := kit.NewTruncatedText(issue.Title, kit.TextBody)
	if o.muted {
		title.Color = kit.ColorDim
	}
	date := kit.NewText(shortDate(issue.UpdatedAt), kit.TextSmall)
	date.Color = kit.ColorDimmer
	date.Alignment = fyne.TextAlignTrailing

	var titleCell fyne.CanvasObject = title
	if o.titleBadge != nil {
		titleCell = container.New(&titleLayout{title: title}, title, container.NewCenter(o.titleBadge))
	}

	parts := []fyne.CanvasObject{priorityGlyph(issue.Priority, o.muted), statusGlyph(issue.Status), titleCell}
	if !o.hideTags {
		parts = append(parts, tagBadges(issue.Tags)...)
	}
	for _, e := range o.extra {
		parts = append(parts, container.NewCenter(e))
	}
	parts = append(parts, kit.Fixed(48, 0, date))
	return kit.Fixed(0, 20, kit.FillRow(12, 2, parts...))
}

type titleLayout struct{ title *kit.Text }

func (l *titleLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	badge := objects[1].MinSize().Width
	width := min(l.title.FullWidth(), max(0, size.Width-badge-kit.SpaceSmall))
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(fyne.NewSize(width, size.Height))
	objects[1].Move(fyne.NewPos(width+kit.SpaceSmall, 0))
	objects[1].Resize(fyne.NewSize(badge, size.Height))
}

func (l *titleLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	t, b := objects[0].MinSize(), objects[1].MinSize()
	return fyne.NewSize(t.Width+kit.SpaceSmall+b.Width, max(t.Height, b.Height))
}
