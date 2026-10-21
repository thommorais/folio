package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

func NewInput(placeholder string) *widget.Entry {
	e := widget.NewEntry()
	e.SetPlaceHolder(placeholder)
	return e
}

func NewPasswordInput(placeholder string) *widget.Entry {
	e := widget.NewPasswordEntry()
	e.SetPlaceHolder(placeholder)
	return e
}

type borderlessTheme struct{}

func (borderlessTheme) current() fyne.Theme { return fyne.CurrentApp().Settings().Theme() }

func (b borderlessTheme) Color(n fyne.ThemeColorName, v fyne.ThemeVariant) color.Color {
	if n == theme.ColorNameInputBorder || n == theme.ColorNamePrimary {
		return color.Transparent
	}
	return b.current().Color(n, v)
}

func (b borderlessTheme) Font(s fyne.TextStyle) fyne.Resource     { return b.current().Font(s) }
func (b borderlessTheme) Icon(n fyne.ThemeIconName) fyne.Resource { return b.current().Icon(n) }

func (b borderlessTheme) Size(n fyne.ThemeSizeName) float32 {
	if n == theme.SizeNameInputBorder {
		return 0
	}
	return b.current().Size(n)
}

type SearchInput struct {
	widget.BaseWidget
	Entry     *widget.Entry
	Trailing  fyne.CanvasObject
	Icon      IconName
	IconColor fyne.ThemeColorName
}

func NewSearchInput(placeholder string) *SearchInput {
	s := &SearchInput{Entry: NewInput(placeholder), Icon: IconSearch, IconColor: ColorMutedForeground}
	s.ExtendBaseWidget(s)
	return s
}

func (s *SearchInput) CreateRenderer() fyne.WidgetRenderer {
	icon := NewIcon(s.Icon)
	icon.Color = s.IconColor
	frame := canvas.NewRectangle(color.Transparent)

	row := Row(0, Inset(Insets{Left: 12}, icon), container.NewThemeOverride(s.Entry, borderlessTheme{}))
	row.Layout = &searchLayout{}
	if s.Trailing != nil {
		row.Add(Inset(Insets{Right: 8}, s.Trailing))
	}

	r := &searchRenderer{frame: frame, row: row}
	r.Refresh()
	return r
}

type searchLayout struct{}

func (searchLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	lead := objects[0].MinSize().Width
	trail := float32(0)
	if len(objects) > 2 {
		trail = objects[2].MinSize().Width
		objects[2].Move(fyne.NewPos(size.Width-trail, 0))
		objects[2].Resize(fyne.NewSize(trail, size.Height))
	}
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(fyne.NewSize(lead, size.Height))
	objects[1].Move(fyne.NewPos(lead, 0))
	objects[1].Resize(fyne.NewSize(size.Width-lead-trail, size.Height))
}

func (searchLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for _, o := range objects {
		m := o.MinSize()
		s = fyne.NewSize(s.Width+m.Width, max(s.Height, m.Height))
	}
	return s
}

type searchRenderer struct {
	frame *canvas.Rectangle
	row   *fyne.Container
}

func (r *searchRenderer) Layout(size fyne.Size) {
	r.frame.Resize(size)
	r.row.Resize(size)
}

func (r *searchRenderer) MinSize() fyne.Size {
	m := r.row.MinSize()
	return fyne.NewSize(m.Width, max(m.Height, SizeControl))
}

func (r *searchRenderer) Refresh() {
	r.frame.FillColor = color.Transparent
	r.frame.StrokeColor = Color(ColorBorder)
	r.frame.StrokeWidth = BorderWidth
	r.frame.Refresh()
	r.row.Refresh()
}

func (r *searchRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.frame, r.row} }
func (r *searchRenderer) Destroy()                     {}
