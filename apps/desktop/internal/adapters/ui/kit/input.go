package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type Input struct {
	widget.Entry
	OnKey          func(*fyne.KeyEvent) bool
	OnChanged      func(string)
	OnFocusChanged func(bool)
	focused        bool
	onValueChanged func(string)
}

func NewInput(placeholder string) *Input {
	e := &Input{}
	e.ExtendBaseWidget(e)
	e.Entry.OnChanged = func(value string) {
		if e.onValueChanged != nil {
			e.onValueChanged(value)
		}
		if e.OnChanged != nil {
			e.OnChanged(value)
		}
	}
	e.SetPlaceHolder(placeholder)
	return e
}

func NewPasswordInput(placeholder string) *Input {
	e := NewInput(placeholder)
	e.Password = true
	return e
}

type Select struct {
	widget.Select
	OnKey func(*fyne.KeyEvent) bool
}

func NewSelect(options []string, changed func(string)) *Select {
	s := &Select{}
	s.Options, s.OnChanged = options, changed
	s.ExtendBaseWidget(s)
	return s
}

func (s *Select) TypedKey(key *fyne.KeyEvent) {
	if s.OnKey != nil && s.OnKey(key) {
		return
	}
	s.Select.TypedKey(key)
}

func SelectInput(selectInput fyne.CanvasObject) fyne.CanvasObject {
	frame := NewSurface(theme.ColorNameBackground, selectInput)
	frame.Stroke = ColorBorder
	return frame
}

func (e *Input) TypedKey(key *fyne.KeyEvent) {
	if e.OnKey != nil && e.OnKey(key) {
		return
	}
	e.Entry.TypedKey(key)
}
func (e *Input) FocusGained() {
	e.Entry.FocusGained()
	e.focused = true
	if e.OnFocusChanged != nil {
		e.OnFocusChanged(true)
	}
}
func (e *Input) FocusLost() {
	e.Entry.FocusLost()
	e.focused = false
	if e.OnFocusChanged != nil {
		e.OnFocusChanged(false)
	}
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
	Entry     *Input
	Trailing  fyne.CanvasObject
	Icon      IconName
	IconColor fyne.ThemeColorName
	Clearable bool
}

func NewSearchInput(placeholder string) *SearchInput {
	s := &SearchInput{Entry: NewInput(placeholder), Icon: IconSearch, IconColor: ColorMutedForeground, Clearable: true}
	s.ExtendBaseWidget(s)
	s.Entry.OnFocusChanged = func(bool) { s.Refresh() }
	s.Entry.onValueChanged = func(string) { s.Refresh() }
	return s
}

func (s *SearchInput) CreateRenderer() fyne.WidgetRenderer {
	icon := NewIcon(s.Icon)
	icon.Color = s.IconColor
	frame := canvas.NewRectangle(color.Transparent)

	row := Row(0, LabelFor(Inset(Insets{Left: 12}, icon), s.Entry), container.NewThemeOverride(s.Entry, borderlessTheme{}))
	row.Layout = &searchLayout{}
	clear := NewIconButton(IconX, func() {
		s.Entry.SetText("")
		if c := fyne.CurrentApp().Driver().CanvasForObject(s); c != nil {
			c.Focus(s.Entry)
		}
	})
	clear.Variant, clear.Sizing = ButtonGhost, ButtonXSmall
	trailing := Row(4, clear)
	if s.Trailing != nil {
		trailing.Add(s.Trailing)
	}
	row.Add(Inset(Insets{Right: 8}, trailing))

	r := &searchRenderer{search: s, clear: clear, frame: frame, row: row}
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
	search *SearchInput
	clear  *Button
	frame  *canvas.Rectangle
	row    *fyne.Container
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
	if r.search.Clearable && r.search.Entry.Text != "" {
		r.clear.Show()
	} else {
		r.clear.Hide()
	}
	r.frame.FillColor = color.Transparent
	r.frame.StrokeColor = Color(ColorBorder)
	if r.search.Entry.focused {
		r.frame.StrokeColor = Color(theme.ColorNamePrimary)
	}
	r.frame.StrokeWidth = BorderWidth
	r.frame.Refresh()
	r.row.Refresh()
}

func (r *searchRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.frame, r.row} }
func (r *searchRenderer) Destroy()                     {}
