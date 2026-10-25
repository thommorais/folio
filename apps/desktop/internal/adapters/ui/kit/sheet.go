package kit

import (
	"image/color"
	"time"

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
	motion   springMotion
	closing  bool
}

func ShowSheet(c fyne.Canvas, title string, content fyne.CanvasObject, width float32, footer ...fyne.CanvasObject) *Sheet {
	s := &Sheet{canvas: c, previous: c.Focused()}

	backdrop := &backdrop{onTapped: s.RequestClose, opacity: 0}
	backdrop.ExtendBaseWidget(backdrop)

	close := NewIconButton(IconX, s.RequestClose)
	close.Variant = ButtonGhost
	header := Row(SpaceSmall, NewText(title, TextHeading), Spacer(), close)
	var bottom fyne.CanvasObject
	if len(footer) > 0 {
		bottom = Inset(Insets{Top: SpaceLarge}, Column(SpaceSmall, footer...))
	}
	body := container.NewBorder(Inset(Insets{Bottom: SpaceLarge}, header), bottom, nil, nil, container.NewVScroll(content))
	bindOverlayKeys(body, s.RequestClose)
	panel := &panel{content: Inset(Uniform(SpaceLarge), body)}
	panel.ExtendBaseWidget(panel)

	layout := &sheetLayout{width: width, margin: SpaceMedium}
	s.overlay = container.New(layout, backdrop, panel)
	c.Overlays().Add(s.overlay)
	s.overlay.Resize(c.Size())
	c.Focus(close)
	s.motion.to(1, 180*time.Millisecond, 50, func(progress float32) {
		if s.overlay == nil {
			return
		}
		layout.progress = progress
		backdrop.opacity = progress
		backdrop.Refresh()
		layout.Layout(s.overlay.Objects, s.overlay.Size())
	}, nil)
	return s
}

func (s *Sheet) Hide() {
	if s.overlay == nil {
		return
	}
	s.motion.stop()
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
	if s.overlay == nil || s.closing || (s.CanClose != nil && !s.CanClose()) {
		return
	}
	s.closing = true
	layout := s.overlay.Layout.(*sheetLayout)
	backdrop := s.overlay.Objects[0].(*backdrop)
	s.motion.to(0, 120*time.Millisecond, 80, func(progress float32) {
		if s.overlay == nil {
			return
		}
		layout.progress = progress
		backdrop.opacity = progress
		backdrop.Refresh()
		layout.Layout(s.overlay.Objects, s.overlay.Size())
	}, s.Hide)
}

type sheetLayout struct {
	width, margin float32
	progress      float32
}

func (l *sheetLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(size)

	width := min(l.width, max(0, size.Width-l.margin*2))
	left := size.Width - width - l.margin + (width+l.margin)*(1-l.progress)
	objects[1].Move(fyne.NewPos(left, l.margin))
	objects[1].Resize(fyne.NewSize(width, max(0, size.Height-l.margin*2)))
}

func (l *sheetLayout) MinSize([]fyne.CanvasObject) fyne.Size { return fyne.NewSize(0, 0) }

type backdrop struct {
	widget.BaseWidget
	onTapped func()
	opacity  float32
}

func (b *backdrop) Tapped(*fyne.PointEvent) { b.onTapped() }

func (b *backdrop) CreateRenderer() fyne.WidgetRenderer {
	r := &backdropRenderer{backdrop: b, rect: canvas.NewRectangle(color.Transparent)}
	r.Refresh()
	return r
}

type backdropRenderer struct {
	backdrop *backdrop
	rect     *canvas.Rectangle
}

func (r *backdropRenderer) Layout(size fyne.Size) { r.rect.Resize(size) }
func (*backdropRenderer) MinSize() fyne.Size      { return fyne.NewSize(0, 0) }
func (r *backdropRenderer) Refresh() {
	r.rect.FillColor = WithAlpha(Color(ColorBackdrop), float64(max(0, min(1, r.backdrop.opacity))))
	r.rect.Refresh()
}
func (r *backdropRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.rect} }
func (*backdropRenderer) Destroy()                       {}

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
	objects []fyne.CanvasObject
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
	r.rect.StrokeWidth = 0
	r.rect.FillColor = color.Transparent
	if r.fill != "" {
		r.rect.FillColor = Color(r.fill)
	}
	if r.stroke != "" {
		r.rect.StrokeColor = Color(r.stroke)
		r.rect.StrokeWidth = BorderWidth
	}
	r.rect.Refresh()
	if r.content != nil {
		r.content.Refresh()
	}
}

func (r *solidRenderer) Objects() []fyne.CanvasObject {
	if r.objects == nil {
		r.objects = []fyne.CanvasObject{r.rect}
		if r.content != nil {
			r.objects = append(r.objects, r.content)
		}
	}
	return r.objects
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
