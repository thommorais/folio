package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

const ContentMaxWidth float32 = 1024

type Shell struct {
	widget.BaseWidget
	Leading  []fyne.CanvasObject
	Trailing []fyne.CanvasObject

	content *fyne.Container
	footer  *fyne.Container
	notice  *fyne.Container
	scroll  *container.Scroll
}

func NewShell(leading, trailing []fyne.CanvasObject) *Shell {
	s := &Shell{Leading: leading, Trailing: trailing, content: container.NewStack(), footer: container.NewStack(), notice: container.New(&noticeLayout{})}
	s.ExtendBaseWidget(s)
	return s
}

func (s *Shell) SetContent(content fyne.CanvasObject) {
	s.content.Objects = []fyne.CanvasObject{content}
	s.RefreshContent()
	if s.scroll != nil {
		s.scroll.ScrollToTop()
	}
}

func (s *Shell) Keep(content fyne.CanvasObject) {
	offset := s.Offset()
	s.content.Objects = []fyne.CanvasObject{content}
	s.RefreshContent()
	s.ScrollTo(offset)
}

func (s *Shell) Offset() float32 {
	if s.scroll == nil {
		return 0
	}
	return s.scroll.Offset.Y
}

func (s *Shell) ScrollTo(y float32) {
	if s.scroll != nil {
		s.scroll.ScrollToOffset(fyne.NewPos(0, y))
	}
}

func (s *Shell) RefreshContent() {
	s.content.Refresh()
	if s.scroll != nil {
		s.scroll.Refresh()
	}
}

func (s *Shell) SetFooter(content fyne.CanvasObject) {
	s.footer.Objects = nil
	if content != nil {
		s.footer.Objects = []fyne.CanvasObject{content}
	}
	s.footer.Refresh()
	s.Refresh()
}

func (s *Shell) ShowMessage(message string) {
	close := NewIconButton(IconX, s.HideMessage)
	close.Variant, close.Sizing = ButtonGhost, ButtonXSmall
	text := NewWrappedText(message, TextBody)
	content := NewSurface(ColorPopover, Inset(Uniform(12), FillRow(12, 1, NewIcon(IconCheck), text, close)))
	content.Stroke = ColorBorder
	s.notice.Objects = []fyne.CanvasObject{content}
	s.notice.Refresh()
}
func (s *Shell) HideMessage() { s.notice.Objects = nil; s.notice.Refresh() }

type noticeLayout struct{}

func (*noticeLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	for _, o := range objects {
		width := min(float32(380), max(0, size.Width-32))
		o.Resize(fyne.NewSize(width, o.MinSize().Height))
		o.Move(fyne.NewPos(size.Width-width-16, size.Height-o.MinSize().Height-16))
	}
}
func (*noticeLayout) MinSize([]fyne.CanvasObject) fyne.Size { return fyne.NewSize(0, 0) }

func (s *Shell) CreateRenderer() fyne.WidgetRenderer {
	items := append([]fyne.CanvasObject{}, s.Leading...)
	items = append(items, Spacer())
	items = append(items, s.Trailing...)
	for i, item := range items {
		if _, spacer := item.(interface{ ExpandHorizontal() bool }); !spacer {
			items[i] = container.NewCenter(item)
		}
	}

	header := Column(0,
		Fixed(0, SizeHeader, Inset(Symmetric(0, SpaceLarge), Row(SpaceMedium, items...))),
		NewDivider(),
	)
	s.scroll = container.NewVScroll(Inset(Symmetric(SpaceXLarge, SpaceLarge), MaxWidth(ContentMaxWidth, s.content)))

	bg := canvas.NewRectangle(color.Transparent)
	r := &shellRenderer{bg: bg, body: container.NewStack(container.NewBorder(header, s.footer, nil, nil, s.scroll), s.notice)}
	r.Refresh()
	return r
}

type shellRenderer struct {
	bg   *canvas.Rectangle
	body *fyne.Container
}

func (r *shellRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.body.Resize(size)
}

func (r *shellRenderer) MinSize() fyne.Size { return r.body.MinSize() }

func (r *shellRenderer) Refresh() {
	r.bg.FillColor = Color(theme.ColorNameBackground)
	r.bg.Refresh()
	r.body.Refresh()
}

func (r *shellRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.body} }
func (r *shellRenderer) Destroy()                     {}

type SearchTrigger struct {
	widget.BaseWidget
	Placeholder string
	Shortcut    string
	OnTapped    func()

	hovered bool
}

func NewSearchTrigger(placeholder, shortcut string, onTapped func()) *SearchTrigger {
	s := &SearchTrigger{Placeholder: placeholder, Shortcut: shortcut, OnTapped: onTapped}
	s.ExtendBaseWidget(s)
	return s
}

func (s *SearchTrigger) Tapped(*fyne.PointEvent) {
	if s.OnTapped != nil {
		s.OnTapped()
	}
}

func (s *SearchTrigger) Cursor() desktop.Cursor { return desktop.PointerCursor }

func (s *SearchTrigger) MouseIn(*desktop.MouseEvent) {
	s.hovered = true
	s.Refresh()
}

func (s *SearchTrigger) MouseMoved(*desktop.MouseEvent) {}

func (s *SearchTrigger) MouseOut() {
	s.hovered = false
	s.Refresh()
}

func (s *SearchTrigger) CreateRenderer() fyne.WidgetRenderer {
	icon := NewIcon(IconSearch)
	icon.Side = 18
	label := NewText(s.Placeholder, TextBody)
	kbd := NewKbd(s.Shortcut)
	row := Row(SpaceSmall, icon, label, Spacer(), container.NewCenter(kbd))
	r := &searchTriggerRenderer{trigger: s, icon: icon, label: label, kbd: kbd, row: Fixed(256, 0, row)}
	r.Refresh()
	return r
}

type searchTriggerRenderer struct {
	trigger *SearchTrigger
	icon    *Icon
	label   *Text
	kbd     *Kbd
	row     *fyne.Container
}

func (r *searchTriggerRenderer) Layout(size fyne.Size) { r.row.Resize(size) }
func (r *searchTriggerRenderer) MinSize() fyne.Size    { return r.row.MinSize() }

func (r *searchTriggerRenderer) Refresh() {
	c := ColorMutedForeground
	if r.trigger.hovered {
		c = theme.ColorNameForeground
	}
	r.icon.Color, r.label.Color = c, c
	r.icon.Refresh()
	r.label.Refresh()
	r.kbd.Hidden = !r.trigger.hovered || r.trigger.Shortcut == ""
	r.kbd.Refresh()
}

func (r *searchTriggerRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.row} }
func (r *searchTriggerRenderer) Destroy()                     {}
