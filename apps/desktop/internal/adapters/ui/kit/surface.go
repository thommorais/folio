package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type Card struct {
	widget.BaseWidget
	Content  fyne.CanvasObject
	Padding  float32
	Selected bool
	OnTapped func()

	hovered bool
}

func NewCard(content fyne.CanvasObject) *Card {
	c := &Card{Content: content, Padding: SpaceLarge}
	c.ExtendBaseWidget(c)
	return c
}

func (c *Card) SetSelected(selected bool) {
	c.Selected = selected
	c.Refresh()
}

func (c *Card) Tapped(*fyne.PointEvent) {
	if c.OnTapped != nil {
		c.OnTapped()
	}
}

func (c *Card) MouseIn(*desktop.MouseEvent) {
	c.hovered = true
	c.Refresh()
}

func (c *Card) MouseMoved(*desktop.MouseEvent) {}

func (c *Card) MouseOut() {
	c.hovered = false
	c.Refresh()
}

func (c *Card) Cursor() desktop.Cursor {
	if c.OnTapped == nil {
		return desktop.DefaultCursor
	}
	return desktop.PointerCursor
}

func (c *Card) CreateRenderer() fyne.WidgetRenderer {
	r := &cardRenderer{card: c, bg: canvas.NewRectangle(color.Transparent)}
	r.Refresh()
	return r
}

type cardRenderer struct {
	card *Card
	bg   *canvas.Rectangle
}

func (r *cardRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	pad := r.card.Padding
	r.card.Content.Move(fyne.NewPos(pad, pad))
	r.card.Content.Resize(fyne.NewSize(size.Width-pad*2, size.Height-pad*2))
}

func (r *cardRenderer) MinSize() fyne.Size {
	pad := r.card.Padding * 2
	return r.card.Content.MinSize().Add(fyne.NewSize(pad, pad))
}

func (r *cardRenderer) Refresh() {
	fill := Color(theme.ColorNameBackground)
	switch {
	case r.card.Selected:
		fill = Color(ColorAccent)
	case r.card.hovered && r.card.OnTapped != nil:
		fill = WithAlpha(Color(ColorAccent), 0.4)
	}
	r.bg.FillColor = fill
	r.bg.StrokeColor = Color(ColorBorder)
	r.bg.StrokeWidth = BorderWidth
	r.bg.Refresh()
	r.card.Content.Refresh()
}

func (r *cardRenderer) Objects() []fyne.CanvasObject {
	return []fyne.CanvasObject{r.bg, r.card.Content}
}

func (r *cardRenderer) Destroy() {}

type BadgeVariant int

const (
	BadgeMuted BadgeVariant = iota
	BadgeNeutral
	BadgeActive
	BadgeDestructive
)

type Badge struct {
	widget.BaseWidget
	Text    string
	Detail  string
	Dot     color.Color
	Variant BadgeVariant
	Mono    bool
}

func NewBadge(text string, variant BadgeVariant) *Badge {
	b := &Badge{Text: text, Variant: variant}
	b.ExtendBaseWidget(b)
	return b
}

func (b *Badge) SetText(text string) {
	b.Text = text
	b.Refresh()
}

func (b *Badge) colors() (bg, fg color.Color) {
	switch b.Variant {
	case BadgeNeutral:
		return Color(ColorAccent), Color(theme.ColorNameForeground)
	case BadgeActive:
		return Color(theme.ColorNameForeground), Color(theme.ColorNameBackground)
	case BadgeDestructive:
		return WithAlpha(Color(ColorDestructive), 0.1), Color(ColorDestructive)
	}
	return Color(ColorAccent), Color(ColorDim)
}

func (b *Badge) CreateRenderer() fyne.WidgetRenderer {
	label := canvas.NewText("", nil)
	label.TextSize = SizeTextXSmall
	detail := canvas.NewText("", nil)
	detail.TextSize = SizeTextXSmall
	r := &badgeRenderer{badge: b, bg: canvas.NewRectangle(color.Transparent), dot: canvas.NewRectangle(color.Transparent), label: label, detail: detail}
	r.Refresh()
	return r
}

type badgeRenderer struct {
	badge  *Badge
	bg     *canvas.Rectangle
	dot    *canvas.Rectangle
	label  *canvas.Text
	detail *canvas.Text
}

const badgeDot float32 = 6

const badgeHeight float32 = 20

func (r *badgeRenderer) contentWidth() float32 {
	width := r.label.MinSize().Width
	if r.badge.Dot != nil {
		width += badgeDot + 6
	}
	if r.badge.Detail != "" {
		width += 6 + r.detail.MinSize().Width
	}
	return width
}

func (r *badgeRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	x := (size.Width - r.contentWidth()) / 2
	if r.badge.Dot != nil {
		r.dot.Resize(fyne.NewSquareSize(badgeDot))
		r.dot.Move(fyne.NewPos(x, (size.Height-badgeDot)/2))
		x += badgeDot + 6
	}
	text := r.label.MinSize()
	r.label.Resize(text)
	r.label.Move(fyne.NewPos(x, (size.Height-text.Height)/2))
	detail := r.detail.MinSize()
	r.detail.Resize(detail)
	r.detail.Move(fyne.NewPos(x+text.Width+6, (size.Height-detail.Height)/2))
}

func (r *badgeRenderer) MinSize() fyne.Size {
	return fyne.NewSize(r.contentWidth()+SpaceSmall*2, badgeHeight)
}

func (r *badgeRenderer) Refresh() {
	bg, fg := r.badge.colors()
	r.bg.FillColor = bg
	r.bg.Refresh()
	r.dot.Hidden = r.badge.Dot == nil
	r.dot.FillColor = r.badge.Dot
	r.dot.Refresh()
	style := fyne.TextStyle{Monospace: r.badge.Mono}
	r.label.Text, r.label.Color, r.label.TextStyle = r.badge.Text, fg, style
	r.label.Refresh()
	r.detail.Text, r.detail.Color, r.detail.TextStyle = r.badge.Detail, WithAlpha(fg, 0.6), style
	r.detail.Hidden = r.badge.Detail == ""
	r.detail.Refresh()
	r.Layout(r.badge.Size())
}

func (r *badgeRenderer) Objects() []fyne.CanvasObject {
	return []fyne.CanvasObject{r.bg, r.dot, r.label, r.detail}
}

func (r *badgeRenderer) Destroy() {}

type Divider struct {
	widget.BaseWidget
	Vertical bool
}

func NewDivider() *Divider {
	d := &Divider{}
	d.ExtendBaseWidget(d)
	return d
}

func NewVerticalDivider() *Divider {
	d := &Divider{Vertical: true}
	d.ExtendBaseWidget(d)
	return d
}

func (d *Divider) CreateRenderer() fyne.WidgetRenderer {
	r := &dividerRenderer{divider: d, line: canvas.NewRectangle(color.Transparent)}
	r.Refresh()
	return r
}

type dividerRenderer struct {
	divider *Divider
	line    *canvas.Rectangle
}

func (r *dividerRenderer) Layout(size fyne.Size) { r.line.Resize(size) }

func (r *dividerRenderer) MinSize() fyne.Size {
	if r.divider.Vertical {
		return fyne.NewSize(BorderWidth, 0)
	}
	return fyne.NewSize(0, BorderWidth)
}

func (r *dividerRenderer) Refresh() {
	r.line.FillColor = Color(ColorBorder)
	r.line.Refresh()
}

func (r *dividerRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.line} }
func (r *dividerRenderer) Destroy()                     {}

type Avatar struct {
	widget.BaseWidget
	Initials string
	Side     float32
	OnTapped func()
	focused  bool
}

func (a *Avatar) Tapped(*fyne.PointEvent) {
	if a.OnTapped != nil {
		if c := fyne.CurrentApp().Driver().CanvasForObject(a); c != nil {
			c.Focus(a)
		}
		a.OnTapped()
	}
}

func (a *Avatar) FocusGained() { a.focused = true; a.Refresh() }
func (a *Avatar) FocusLost()   { a.focused = false; a.Refresh() }
func (*Avatar) TypedRune(rune) {}
func (a *Avatar) TypedKey(key *fyne.KeyEvent) {
	if key.Name == fyne.KeyReturn || key.Name == fyne.KeyEnter || key.Name == fyne.KeySpace {
		a.Tapped(nil)
	}
}

func (a *Avatar) Cursor() desktop.Cursor {
	if a.OnTapped == nil {
		return desktop.DefaultCursor
	}
	return desktop.PointerCursor
}

func NewAvatar(initials string) *Avatar {
	a := &Avatar{Initials: initials, Side: 32}
	a.ExtendBaseWidget(a)
	return a
}

func (a *Avatar) CreateRenderer() fyne.WidgetRenderer {
	label := canvas.NewText("", nil)
	label.TextSize = SizeTextSmall
	r := &avatarRenderer{avatar: a, circle: canvas.NewCircle(color.Transparent), label: label}
	r.Refresh()
	return r
}

type avatarRenderer struct {
	avatar *Avatar
	circle *canvas.Circle
	label  *canvas.Text
}

func (r *avatarRenderer) Layout(size fyne.Size) {
	side := min(size.Width, size.Height)
	r.circle.Resize(fyne.NewSquareSize(side))
	r.circle.Move(fyne.NewPos((size.Width-side)/2, (size.Height-side)/2))
	text := r.label.MinSize()
	r.label.Resize(text)
	r.label.Move(fyne.NewPos((size.Width-text.Width)/2, (size.Height-text.Height)/2))
}

func (r *avatarRenderer) MinSize() fyne.Size { return fyne.NewSquareSize(r.avatar.Side) }

func (r *avatarRenderer) Refresh() {
	r.circle.FillColor = Color(ColorAccent)
	r.circle.StrokeWidth = BorderWidth
	r.circle.StrokeColor = color.Transparent
	if r.avatar.focused {
		r.circle.StrokeColor = Color(theme.ColorNamePrimary)
	}
	r.circle.Refresh()
	r.label.Text = r.avatar.Initials
	r.label.Color = Color(theme.ColorNameForeground)
	r.label.Refresh()
	r.Layout(r.avatar.Size())
}

func (r *avatarRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.circle, r.label} }
func (r *avatarRenderer) Destroy()                     {}

type Kbd struct {
	widget.BaseWidget
	Text string
}

func NewKbd(text string) *Kbd {
	k := &Kbd{Text: text}
	k.ExtendBaseWidget(k)
	return k
}

func (k *Kbd) CreateRenderer() fyne.WidgetRenderer {
	label := canvas.NewText("", nil)
	label.TextSize = 10
	label.TextStyle = fyne.TextStyle{Monospace: true}
	r := &kbdRenderer{kbd: k, bg: canvas.NewRectangle(color.Transparent), label: label}
	r.Refresh()
	return r
}

type kbdRenderer struct {
	kbd   *Kbd
	bg    *canvas.Rectangle
	label *canvas.Text
}

func (r *kbdRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	text := r.label.MinSize()
	r.label.Resize(text)
	r.label.Move(fyne.NewPos((size.Width-text.Width)/2, (size.Height-text.Height)/2))
}

func (r *kbdRenderer) MinSize() fyne.Size {
	return fyne.NewSize(r.label.MinSize().Width+12, 20)
}

func (r *kbdRenderer) Refresh() {
	r.bg.FillColor = Color(ColorAccent)
	r.bg.StrokeColor = Color(ColorBorder)
	r.bg.StrokeWidth = BorderWidth
	r.bg.Refresh()
	r.label.Text = r.kbd.Text
	r.label.Color = Color(ColorMutedForeground)
	r.label.Refresh()
}

func (r *kbdRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.label} }
func (r *kbdRenderer) Destroy()                     {}

type Meter struct {
	widget.BaseWidget
	Value float32
	Width float32
}

func NewMeter(width float32) *Meter {
	m := &Meter{Width: width}
	m.ExtendBaseWidget(m)
	return m
}

func (m *Meter) SetValue(v float32) {
	m.Value = max(0, min(1, v))
	m.Refresh()
}

func (m *Meter) CreateRenderer() fyne.WidgetRenderer {
	r := &meterRenderer{meter: m, track: canvas.NewRectangle(color.Transparent), fill: canvas.NewRectangle(color.Transparent)}
	r.Refresh()
	return r
}

type meterRenderer struct {
	meter       *Meter
	track, fill *canvas.Rectangle
	size        fyne.Size
}

func (r *meterRenderer) Layout(size fyne.Size) {
	r.size = size
	r.track.Resize(size)
	r.fill.Resize(fyne.NewSize(size.Width*r.meter.Value, size.Height))
}

func (r *meterRenderer) MinSize() fyne.Size { return fyne.NewSize(r.meter.Width, 2) }

func (r *meterRenderer) Refresh() {
	fg := Color(theme.ColorNameForeground)
	r.track.FillColor = WithAlpha(fg, 0.1)
	r.fill.FillColor = WithAlpha(fg, 0.4)
	r.track.Refresh()
	r.fill.Refresh()
	r.Layout(r.size)
}

func (r *meterRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.track, r.fill} }
func (r *meterRenderer) Destroy()                     {}
