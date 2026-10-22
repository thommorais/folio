package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/widget"
)

type Sheet struct {
	OnClose  func()
	CanClose func() bool

	canvas   fyne.Canvas
	overlay  *fyne.Container
	previous fyne.Focusable
}

func ShowSheet(c fyne.Canvas, title string, content fyne.CanvasObject, width float32) *Sheet {
	s := &Sheet{canvas: c, previous: c.Focused()}

	backdrop := &backdrop{onTapped: s.RequestClose}
	backdrop.ExtendBaseWidget(backdrop)

	close := NewIconButton(IconX, s.RequestClose)
	close.Variant = ButtonGhost
	header := Row(SpaceSmall, NewText(title, TextHeading), Spacer(), close)
	body := container.NewBorder(Inset(Insets{Bottom: SpaceLarge}, header), nil, nil, nil, container.NewVScroll(content))
	panel := &panel{content: Inset(Uniform(SpaceLarge), body)}
	panel.ExtendBaseWidget(panel)

	s.overlay = container.New(&sheetLayout{width: width, margin: SpaceMedium}, backdrop, panel)
	c.Overlays().Add(s.overlay)
	s.overlay.Resize(c.Size())
	return s
}

func (s *Sheet) Hide() {
	if s.overlay == nil {
		return
	}
	s.canvas.Overlays().Remove(s.overlay)
	s.overlay = nil
	if s.previous != nil {
		s.canvas.Focus(s.previous)
	} else {
		s.canvas.Unfocus()
	}
	if s.OnClose != nil {
		s.OnClose()
	}
}

func (s *Sheet) RequestClose() {
	if s.CanClose == nil || s.CanClose() {
		s.Hide()
	}
}

type sheetLayout struct {
	width, margin float32
}

func (l *sheetLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(size)

	width := min(l.width, size.Width*0.75)
	objects[1].Move(fyne.NewPos(size.Width-width-l.margin, l.margin))
	objects[1].Resize(fyne.NewSize(width, size.Height-l.margin*2))
}

func (l *sheetLayout) MinSize([]fyne.CanvasObject) fyne.Size { return fyne.NewSize(0, 0) }

type backdrop struct {
	widget.BaseWidget
	onTapped func()
}

func (b *backdrop) Tapped(*fyne.PointEvent) { b.onTapped() }

func (b *backdrop) CreateRenderer() fyne.WidgetRenderer {
	rect := canvas.NewRectangle(Color(ColorBackdrop))
	return &solidRenderer{rect: rect, fill: ColorBackdrop}
}

type panel struct {
	widget.BaseWidget
	content fyne.CanvasObject
	fill    fyne.ThemeColorName
}

func (p *panel) Tapped(*fyne.PointEvent) {}

func (p *panel) CreateRenderer() fyne.WidgetRenderer {
	rect := canvas.NewRectangle(color.Transparent)
	rect.StrokeWidth = BorderWidth
	fill := p.fill
	if fill == "" {
		fill = ColorCard
	}
	r := &solidRenderer{rect: rect, fill: fill, stroke: ColorBorder, content: p.content}
	r.Refresh()
	return r
}

type solidRenderer struct {
	rect    *canvas.Rectangle
	fill    fyne.ThemeColorName
	stroke  fyne.ThemeColorName
	content fyne.CanvasObject
}

func (r *solidRenderer) Layout(size fyne.Size) {
	r.rect.Resize(size)
	if r.content != nil {
		r.content.Resize(size)
	}
}

func (r *solidRenderer) MinSize() fyne.Size {
	if r.content != nil {
		return r.content.MinSize()
	}
	return fyne.NewSize(0, 0)
}

func (r *solidRenderer) Refresh() {
	r.rect.FillColor = color.Transparent
	if r.fill != "" {
		r.rect.FillColor = Color(r.fill)
	}
	if r.stroke != "" {
		r.rect.StrokeColor = Color(r.stroke)
	}
	r.rect.Refresh()
	if r.content != nil {
		r.content.Refresh()
	}
}

func (r *solidRenderer) Objects() []fyne.CanvasObject {
	if r.content != nil {
		return []fyne.CanvasObject{r.rect, r.content}
	}
	return []fyne.CanvasObject{r.rect}
}

func (r *solidRenderer) Destroy() {}

type Surface struct {
	widget.BaseWidget
	Fill    fyne.ThemeColorName
	Stroke  fyne.ThemeColorName
	Content fyne.CanvasObject
}

func NewSurface(fill fyne.ThemeColorName, content fyne.CanvasObject) *Surface {
	s := &Surface{Fill: fill, Content: content}
	s.ExtendBaseWidget(s)
	return s
}

func (s *Surface) CreateRenderer() fyne.WidgetRenderer {
	rect := canvas.NewRectangle(color.Transparent)
	rect.StrokeWidth = BorderWidth
	r := &solidRenderer{rect: rect, fill: s.Fill, stroke: s.Stroke, content: s.Content}
	r.Refresh()
	return r
}
