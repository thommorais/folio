package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type TabsStyle int

const (
	TabsUnderline TabsStyle = iota
	TabsSegmented
)

type Tabs struct {
	widget.BaseWidget
	Items     []string
	Selected  int
	Style     TabsStyle
	OnChanged func(index int)

	tabs []*tab
}

func NewTabs(style TabsStyle, items ...string) *Tabs {
	t := &Tabs{Items: items, Style: style}
	t.ExtendBaseWidget(t)
	return t
}

func (t *Tabs) Select(index int) {
	if index == t.Selected {
		return
	}
	t.Selected = index
	for i, item := range t.tabs {
		item.active = i == index
		item.Refresh()
	}
	if t.OnChanged != nil {
		t.OnChanged(index)
	}
}

func (t *Tabs) CreateRenderer() fyne.WidgetRenderer {
	t.tabs = make([]*tab, len(t.Items))
	objects := make([]fyne.CanvasObject, len(t.Items))
	for i, label := range t.Items {
		item := &tab{label: label, style: t.Style, active: i == t.Selected}
		item.onTapped = func() { t.Select(i) }
		item.ExtendBaseWidget(item)
		t.tabs[i], objects[i] = item, item
	}

	gap := float32(SpaceLarge)
	if t.Style == TabsSegmented {
		gap = 0
	}
	frame := canvas.NewRectangle(color.Transparent)
	r := &tabsRenderer{tabs: t, frame: frame, row: Row(gap, objects...)}
	r.Refresh()
	return r
}

type tabsRenderer struct {
	tabs  *Tabs
	frame *canvas.Rectangle
	row   *fyne.Container
}

func (r *tabsRenderer) Layout(size fyne.Size) {
	r.frame.Resize(size)
	r.row.Resize(size)
}

func (r *tabsRenderer) MinSize() fyne.Size { return r.row.MinSize() }

func (r *tabsRenderer) Refresh() {
	r.frame.Hidden = r.tabs.Style != TabsSegmented
	r.frame.StrokeColor = Color(ColorBorder)
	r.frame.StrokeWidth = BorderWidth
	r.frame.Refresh()
	for _, item := range r.tabs.tabs {
		item.Refresh()
	}
}

func (r *tabsRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.frame, r.row} }
func (r *tabsRenderer) Destroy()                     {}

type tab struct {
	widget.BaseWidget
	label    string
	style    TabsStyle
	active   bool
	hovered  bool
	onTapped func()
}

func (t *tab) Tapped(*fyne.PointEvent) { t.onTapped() }
func (t *tab) Cursor() desktop.Cursor  { return desktop.PointerCursor }

func (t *tab) MouseIn(*desktop.MouseEvent) {
	t.hovered = true
	t.Refresh()
}

func (t *tab) MouseMoved(*desktop.MouseEvent) {}

func (t *tab) MouseOut() {
	t.hovered = false
	t.Refresh()
}

func (t *tab) CreateRenderer() fyne.WidgetRenderer {
	r := &tabRenderer{
		tab:   t,
		bg:    canvas.NewRectangle(color.Transparent),
		bar:   canvas.NewRectangle(color.Transparent),
		label: canvas.NewText(t.label, nil),
	}
	r.label.TextSize = SizeText
	r.Refresh()
	return r
}

type tabRenderer struct {
	tab   *tab
	bg    *canvas.Rectangle
	bar   *canvas.Rectangle
	label *canvas.Text
}

func (r *tabRenderer) padX() float32 {
	if r.tab.style == TabsSegmented {
		return SpaceLarge
	}
	return 0
}

func (r *tabRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	text := r.label.MinSize()
	r.label.Resize(text)
	r.label.Move(fyne.NewPos((size.Width-text.Width)/2, (size.Height-text.Height)/2))
	r.bar.Resize(fyne.NewSize(size.Width, 2))
	r.bar.Move(fyne.NewPos(0, size.Height-2))
}

func (r *tabRenderer) MinSize() fyne.Size {
	return fyne.NewSize(r.label.MinSize().Width+r.padX()*2, SizeControl+4)
}

func (r *tabRenderer) Refresh() {
	fg := Color(ColorDim)
	if r.tab.active || r.tab.hovered {
		fg = Color(theme.ColorNameForeground)
	}
	r.label.Color = fg
	r.label.Refresh()

	segmented := r.tab.style == TabsSegmented
	r.bg.Hidden = !segmented || !r.tab.active
	r.bg.FillColor = Color(ColorAccent)
	r.bg.Refresh()

	r.bar.Hidden = segmented || !r.tab.active
	r.bar.FillColor = Color(theme.ColorNameForeground)
	r.bar.Refresh()
}

func (r *tabRenderer) Objects() []fyne.CanvasObject {
	return []fyne.CanvasObject{r.bg, r.bar, r.label}
}

func (r *tabRenderer) Destroy() {}
