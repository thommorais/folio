package kit

import (
	"image/color"
	"strings"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type hoverable struct {
	hovered bool
	refresh func()
}

func (h *hoverable) MouseIn(*desktop.MouseEvent) {
	h.hovered = true
	h.refresh()
}

func (h *hoverable) MouseMoved(*desktop.MouseEvent) {}

func (h *hoverable) MouseOut() {
	h.hovered = false
	h.refresh()
}

type Link struct {
	widget.BaseWidget
	hoverable
	Text      string
	Icon      IconName
	Variant   TextVariant
	Color     fyne.ThemeColorName
	Underline bool
	OnTapped  func()
	focused   bool
}

func NewLink(text string, variant TextVariant, onTapped func()) *Link {
	l := &Link{Text: text, Variant: variant, Color: ColorDim, OnTapped: onTapped}
	l.refresh = l.Refresh
	l.ExtendBaseWidget(l)
	return l
}

func (l *Link) Tapped(*fyne.PointEvent) {
	if l.OnTapped != nil {
		l.OnTapped()
	}
}

func (l *Link) Cursor() desktop.Cursor { return desktop.PointerCursor }

func (l *Link) FocusGained()   { l.focused = true; l.Refresh() }
func (l *Link) FocusLost()     { l.focused = false; l.Refresh() }
func (l *Link) TypedRune(rune) {}
func (l *Link) TypedKey(key *fyne.KeyEvent) {
	if key.Name == fyne.KeyReturn || key.Name == fyne.KeyEnter || key.Name == fyne.KeySpace {
		l.Tapped(nil)
	}
}

func (l *Link) CreateRenderer() fyne.WidgetRenderer {
	label := NewText(l.Text, l.Variant)
	icon := NewIcon(l.Icon)
	icon.Side = 14
	r := &linkRenderer{link: l, label: label, icon: icon, underline: &dashedLine{}}
	r.Refresh()
	return r
}

type linkRenderer struct {
	link      *Link
	label     *Text
	icon      *Icon
	underline *dashedLine
}

func (r *linkRenderer) content() fyne.CanvasObject {
	if r.link.Icon != "" {
		return r.icon
	}
	return r.label
}

func (r *linkRenderer) Layout(size fyne.Size) {
	c := r.content()
	c.Resize(size)
	r.underline.layout(fyne.NewPos(0, size.Height-1), size.Width)
}

func (r *linkRenderer) MinSize() fyne.Size { return r.content().MinSize() }

func (r *linkRenderer) Refresh() {
	c := r.link.Color
	if r.link.hovered || r.link.focused {
		c = theme.ColorNameForeground
	}
	r.label.Text, r.label.Color = r.link.Text, c
	r.label.Hidden = r.link.Icon != ""
	r.label.Refresh()
	r.icon.Name, r.icon.Color = r.link.Icon, c
	r.icon.Hidden = r.link.Icon == ""
	r.icon.Refresh()
	r.underline.color(WithAlpha(Color(ColorDim), 0.3), r.link.Underline || r.link.focused)
}

func (r *linkRenderer) Objects() []fyne.CanvasObject {
	return append([]fyne.CanvasObject{r.label, r.icon}, r.underline.objects()...)
}

func (r *linkRenderer) Destroy() {}

type dashedLine struct {
	dashes []*canvas.Rectangle
	fill   color.Color
	shown  bool
}

const dash, dashGap float32 = 3, 3

func (d *dashedLine) layout(from fyne.Position, length float32) {
	d.segments(from, length, false)
}

func (d *dashedLine) segments(from fyne.Position, length float32, vertical bool) {
	count := int(length / (dash + dashGap))
	for len(d.dashes) < count {
		d.dashes = append(d.dashes, canvas.NewRectangle(d.fill))
	}
	for i, r := range d.dashes {
		r.Hidden = i >= count || !d.shown
		offset := float32(i) * (dash + dashGap)
		if vertical {
			r.Move(fyne.NewPos(from.X, from.Y+offset))
			r.Resize(fyne.NewSize(BorderWidth, dash))
		} else {
			r.Move(fyne.NewPos(from.X+offset, from.Y))
			r.Resize(fyne.NewSize(dash, BorderWidth))
		}
		r.FillColor = d.fill
		r.Refresh()
	}
}

func (d *dashedLine) color(c color.Color, shown bool) {
	d.fill, d.shown = c, shown
	for _, r := range d.dashes {
		r.FillColor = c
		r.Hidden = !shown
		r.Refresh()
	}
}

func (d *dashedLine) objects() []fyne.CanvasObject {
	out := make([]fyne.CanvasObject, len(d.dashes))
	for i, r := range d.dashes {
		out[i] = r
	}
	return out
}

type Crumb struct {
	Label    string
	Icon     IconName
	OnTapped func()
}

func NewBreadcrumbs(crumbs ...Crumb) *fyne.Container {
	row := Row(SpaceSmall)
	for i, c := range crumbs {
		if i > 0 {
			row.Add(NewText("/", TextSmall))
		}
		last := i == len(crumbs)-1
		if last || c.OnTapped == nil {
			if c.Icon != "" {
				row.Add(NewIcon(c.Icon))
				continue
			}
			t := NewTruncatedText(strings.ToUpper(c.Label), TextSmall)
			t.Color = theme.ColorNameForeground
			row.Add(t)
			continue
		}
		link := NewLink(strings.ToUpper(c.Label), TextSmall, c.OnTapped)
		link.Icon = c.Icon
		row.Add(container.NewCenter(link))
	}
	row.Layout = &breadcrumbLayout{}
	return row
}

type breadcrumbLayout struct{}

func (*breadcrumbLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	if len(objects) == 0 {
		return
	}
	fixed := float32(len(objects)-1) * SpaceSmall
	for _, o := range objects[:len(objects)-1] {
		fixed += o.MinSize().Width
	}
	x := float32(0)
	for index, o := range objects {
		width := o.MinSize().Width
		if index == len(objects)-1 {
			width = max(0, size.Width-fixed)
		}
		height := o.MinSize().Height
		o.Move(fyne.NewPos(x, (size.Height-height)/2))
		o.Resize(fyne.NewSize(width, height))
		x += width + SpaceSmall
	}
}
func (*breadcrumbLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	height := float32(0)
	for _, o := range objects {
		height = max(height, o.MinSize().Height)
	}
	return fyne.NewSize(0, height)
}

func NewInfoCard(title, description, meta string, trailing fyne.CanvasObject, onTapped func()) *Card {
	head := []fyne.CanvasObject{NewTruncatedText(title, TextTitle)}
	if trailing != nil {
		head = append(head, container.NewCenter(trailing))
	}
	descr := NewParagraph(description, ColorDimmer)
	metaText := NewText(meta, TextSmall)
	metaText.Color = ColorDimmer

	card := NewCard(Column(SpaceSmall,
		LeadingRow(SpaceMedium, head...),
		Column(SpaceSmall, descr, metaText),
	))
	card.OnTapped = onTapped
	return card
}

type DashedBox struct {
	widget.BaseWidget
	Content fyne.CanvasObject
}

func NewDashedBox(content fyne.CanvasObject) *DashedBox {
	d := &DashedBox{Content: content}
	d.ExtendBaseWidget(d)
	return d
}

func (d *DashedBox) CreateRenderer() fyne.WidgetRenderer {
	r := &dashedBoxRenderer{box: d, edges: [4]*dashedLine{{}, {}, {}, {}}}
	r.Refresh()
	return r
}

type dashedBoxRenderer struct {
	box   *DashedBox
	edges [4]*dashedLine
	size  fyne.Size
}

func (r *dashedBoxRenderer) Layout(size fyne.Size) {
	r.size = size
	w, h := size.Width, size.Height
	r.edges[0].segments(fyne.NewPos(0, 0), w, false)
	r.edges[1].segments(fyne.NewPos(0, h-BorderWidth), w, false)
	r.edges[2].segments(fyne.NewPos(0, 0), h, true)
	r.edges[3].segments(fyne.NewPos(w-BorderWidth, 0), h, true)
	r.box.Content.Move(fyne.NewPos(SpaceMedium, SpaceLarge))
	r.box.Content.Resize(fyne.NewSize(w-SpaceMedium*2, h-SpaceLarge*2))
}

func (r *dashedBoxRenderer) MinSize() fyne.Size {
	return r.box.Content.MinSize().Add(fyne.NewSize(SpaceMedium*2, SpaceLarge*2))
}

func (r *dashedBoxRenderer) Refresh() {
	for _, e := range r.edges {
		e.color(Color(ColorBorder), true)
	}
	r.Layout(r.size)
	r.box.Content.Refresh()
}

func (r *dashedBoxRenderer) Objects() []fyne.CanvasObject {
	out := []fyne.CanvasObject{r.box.Content}
	for _, e := range r.edges {
		out = append(out, e.objects()...)
	}
	return out
}

func (r *dashedBoxRenderer) Destroy() {}

func NewEmptyState(message, command string) fyne.CanvasObject {
	rows := []fyne.CanvasObject{NewText(message, TextDim)}
	if command != "" {
		lead := NewText("Create one with", TextSmall)
		rows = append(rows, Wrap(SpaceSmall, container.NewCenter(lead), NewCommandChip(command)))
	}
	return NewDashedBox(Column(SpaceMedium-SpaceXSmall, rows...))
}

type CommandChip struct {
	widget.BaseWidget
	hoverable
	Command string

	copied bool
}

func NewCommandChip(command string) *CommandChip {
	c := &CommandChip{Command: command}
	c.refresh = c.Refresh
	c.ExtendBaseWidget(c)
	return c
}

func (c *CommandChip) Cursor() desktop.Cursor { return desktop.PointerCursor }

func (c *CommandChip) Tapped(*fyne.PointEvent) {
	fyne.CurrentApp().Clipboard().SetContent(c.Command)
	c.copied = true
	c.Refresh()
	time.AfterFunc(2*time.Second, func() {
		fyne.Do(func() {
			c.copied = false
			c.Refresh()
		})
	})
}

func (c *CommandChip) CreateRenderer() fyne.WidgetRenderer {
	text := NewText(c.Command, TextMono)
	icon := NewIcon(IconCopy)
	icon.Side, icon.Color = 12, ColorDim
	bg := canvas.NewRectangle(color.Transparent)
	r := &chipRenderer{chip: c, bg: bg, icon: icon, row: Inset(Symmetric(2, 6), Row(SpaceSmall, text, icon))}
	r.Refresh()
	return r
}

type chipRenderer struct {
	chip *CommandChip
	bg   *canvas.Rectangle
	icon *Icon
	row  *fyne.Container
}

func (r *chipRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.row.Resize(size)
}

func (r *chipRenderer) MinSize() fyne.Size { return r.row.MinSize() }

func (r *chipRenderer) Refresh() {
	r.bg.FillColor = Color(ColorAccent)
	if r.chip.hovered {
		r.bg.FillColor = WithAlpha(Color(ColorAccent), 0.6)
	}
	r.bg.Refresh()
	r.icon.Name = IconCopy
	if r.chip.copied {
		r.icon.Name = IconCheck
	}
	r.icon.Refresh()
	r.row.Refresh()
}

func (r *chipRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.row} }
func (r *chipRenderer) Destroy()                     {}

func NewLoadError(message string, onRetry func()) fyne.CanvasObject {
	text := NewText(message, TextBody)
	text.Color = ColorDestructive
	retry := NewButton("Retry", onRetry)
	retry.Variant, retry.Sizing = ButtonOutline, ButtonXSmall
	return Row(SpaceMedium-SpaceXSmall, container.NewCenter(text), container.NewCenter(retry))
}

type MenuItem struct {
	widget.DisableableWidget
	hoverable
	Text      string
	Checkable bool
	Checked   bool
	Trailing  string
	Muted     bool
	Dim       bool
	OnTapped  func()
	Content   fyne.CanvasObject
	focused   bool
	onKey     func(*fyne.KeyEvent) bool
}

func NewMenuItem(text string, onTapped func()) *MenuItem {
	m := &MenuItem{Text: text, OnTapped: onTapped}
	m.refresh = m.Refresh
	m.ExtendBaseWidget(m)
	return m
}

func NewCheckItem(text string, checked bool, onTapped func()) *MenuItem {
	m := NewMenuItem(text, onTapped)
	m.Checkable, m.Checked = true, checked
	return m
}

func (m *MenuItem) Cursor() desktop.Cursor {
	if m.Disabled() || m.Muted {
		return desktop.DefaultCursor
	}
	return desktop.PointerCursor
}

func (m *MenuItem) FocusGained() { m.focused = true; m.Refresh() }
func (m *MenuItem) FocusLost()   { m.focused = false; m.Refresh() }
func (*MenuItem) TypedRune(rune) {}
func (m *MenuItem) TypedKey(key *fyne.KeyEvent) {
	if m.onKey != nil && m.onKey(key) {
		return
	}
	if key.Name == fyne.KeyReturn || key.Name == fyne.KeyEnter || key.Name == fyne.KeySpace {
		m.Tapped(nil)
	}
}

func (m *MenuItem) Tapped(*fyne.PointEvent) {
	if !m.Disabled() && !m.Muted && m.OnTapped != nil {
		m.OnTapped()
	}
}

func (m *MenuItem) CreateRenderer() fyne.WidgetRenderer {
	text := NewTruncatedText(m.Text, TextSmall)
	if m.Checkable {
		text.Variant = TextBody
	}
	check := NewIcon(IconCheck)
	check.Side = 16
	trailing := NewText(m.Trailing, TextSmall)
	bg := canvas.NewRectangle(color.Transparent)
	lead := Fixed(16, 0, check)
	r := &menuItemRenderer{item: m, bg: bg, text: text, check: check, lead: lead, trailing: trailing,
		row: Inset(Symmetric(6, 12), FillRow(SpaceSmall, 0, text))}
	if m.Content != nil {
		r.row = Inset(Symmetric(6, 8), m.Content)
	} else if m.Checkable {
		r.row = Inset(Insets{Top: 6, Bottom: 6, Left: 16, Right: 8}, FillRow(SpaceSmall, 0, text))
	}
	r.Refresh()
	return r
}

type menuItemRenderer struct {
	item     *MenuItem
	bg       *canvas.Rectangle
	text     *Text
	check    *Icon
	lead     *fyne.Container
	trailing *Text
	row      *fyne.Container
}

func (r *menuItemRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.row.Resize(size)
}

func (r *menuItemRenderer) MinSize() fyne.Size { return r.row.MinSize() }

func (r *menuItemRenderer) Refresh() {
	r.bg.FillColor = color.Transparent
	if (r.item.hovered || r.item.focused) && !r.item.Muted && !r.item.Disabled() {
		r.bg.FillColor = Color(ColorAccent)
	}
	r.bg.Refresh()
	if r.item.Content != nil {
		r.row.Refresh()
		return
	}
	r.text.Text = r.item.Text
	r.text.Color = theme.ColorNameForeground
	if r.item.Muted || r.item.Dim {
		r.text.Color = ColorDim
	}
	r.text.Refresh()
	r.lead.Hidden = !r.item.Checkable
	r.check.Hidden = !r.item.Checked
	r.check.Refresh()
	r.trailing.Text = r.item.Trailing
	r.trailing.Hidden = r.item.Trailing == ""
	r.trailing.Refresh()
	objects := []fyne.CanvasObject{r.text}
	fill := 0
	if r.item.Trailing != "" {
		objects = append(objects, r.trailing)
	}
	if r.item.Checkable {
		objects = append(objects, r.lead)
	}
	content := r.row.Objects[0].(*fyne.Container)
	content.Objects = objects
	content.Layout = &fillRowLayout{gap: SpaceSmall, fill: fill}
	r.row.Refresh()
}

func (r *menuItemRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.row} }
func (r *menuItemRenderer) Destroy()                     {}

type Menu struct {
	popup  *widget.PopUp
	items  *fyne.Container
	width  float32
	anchor fyne.CanvasObject
	canvas fyne.Canvas
	left   float32
	right  float32
	top    float32
	start  bool
	offset float32
	frame  *fyne.Container
}

func ShowMenu(c fyne.Canvas, anchor fyne.CanvasObject, width float32, items ...fyne.CanvasObject) *Menu {
	return showMenu(c, anchor, width, false, items...)
}

func ShowStartMenu(c fyne.Canvas, anchor fyne.CanvasObject, items ...fyne.CanvasObject) *Menu {
	width := float32(128)
	for _, item := range items {
		width = max(width, item.MinSize().Width+SpaceXSmall*2)
	}
	return showMenu(c, anchor, width, true, items...)
}

func showMenu(c fyne.Canvas, anchor fyne.CanvasObject, width float32, start bool, items ...fyne.CanvasObject) *Menu {
	list := Column(0, items...)
	frame := Fixed(width, 0, Inset(Uniform(SpaceXSmall), list))
	panel := NewSurface(theme.ColorNameBackground, frame)
	panel.Stroke = ColorBorder
	m := &Menu{items: list, width: width, anchor: anchor, canvas: c, start: start, offset: SpaceXSmall, frame: frame}
	m.popup = widget.NewPopUp(container.NewThemeOverride(panel, flatPopupTheme{}), c)
	for _, item := range items {
		m.bindKeys(item)
	}
	m.place()
	c.FocusNext()
	return m
}

func (m *Menu) place() {
	pos := fyne.CurrentApp().Driver().AbsolutePositionForObject(m.anchor)
	m.left = pos.X
	m.right = pos.X + m.anchor.Size().Width
	m.top = pos.Y + m.anchor.Size().Height + m.offset
	m.popup.ShowAtPosition(m.position())
}

func (m *Menu) position() fyne.Position {
	width := m.popup.MinSize().Width
	x := m.right - width
	if m.start || x < 0 {
		x = m.left
	}
	x = max(0, min(x, m.canvas.Size().Width-width))
	return fyne.NewPos(x, m.top)
}

func (m *Menu) SetItems(items ...fyne.CanvasObject) {
	m.items.Objects = items
	width := m.width
	for _, item := range items {
		m.bindKeys(item)
		width = max(width, item.MinSize().Width+SpaceXSmall*2)
	}
	m.frame.Layout = &fixedLayout{width: width}
	m.items.Refresh()
	m.popup.Resize(m.popup.MinSize())
	m.popup.ShowAtPosition(m.position())
	m.canvas.Unfocus()
	m.canvas.FocusNext()
}

func (m *Menu) key(key *fyne.KeyEvent) bool {
	switch key.Name {
	case fyne.KeyEscape:
		m.Hide()
	case fyne.KeyDown:
		m.canvas.FocusNext()
	case fyne.KeyUp:
		m.canvas.FocusPrevious()
	default:
		return false
	}
	return true
}

func (m *Menu) bindKeys(object fyne.CanvasObject) {
	switch object := object.(type) {
	case *MenuItem:
		object.onKey = m.key
		if object.Muted || object.OnTapped == nil {
			object.Disable()
		}
	case *Button:
		object.OnKey = m.key
	case *fyne.Container:
		for _, child := range object.Objects {
			m.bindKeys(child)
		}
	case *nestedScroll:
		m.bindKeys(object.Content)
	}
}

func (m *Menu) Items() []fyne.CanvasObject {
	return append([]fyne.CanvasObject(nil), m.items.Objects...)
}

func (m *Menu) SetSideOffset(offset float32) {
	m.offset = offset
	m.place()
}

func (m *Menu) Hide() { m.popup.Hide() }

type flatPopupTheme struct{ borderlessTheme }

func (t flatPopupTheme) Size(n fyne.ThemeSizeName) float32 {
	if n == theme.SizeNamePadding || n == theme.SizeNameInnerPadding {
		return 0
	}
	return t.borderlessTheme.Size(n)
}

type ThemeSwitch struct {
	widget.BaseWidget
	Mode      Mode
	OnChanged func(Mode)

	options []*themeOption
}

func NewThemeSwitch(mode Mode, onChanged func(Mode)) *ThemeSwitch {
	s := &ThemeSwitch{Mode: mode, OnChanged: onChanged}
	s.ExtendBaseWidget(s)
	return s
}

func (s *ThemeSwitch) set(mode Mode) {
	s.Mode = mode
	for _, o := range s.options {
		o.Refresh()
	}
	if s.OnChanged != nil {
		s.OnChanged(mode)
	}
}

func (s *ThemeSwitch) CreateRenderer() fyne.WidgetRenderer {
	choices := []struct {
		mode Mode
		icon IconName
	}{{ModeLight, IconSun}, {ModeDark, IconMoon}, {ModeSystem, IconMonitor}}

	row := Row(0)
	for _, choice := range choices {
		o := &themeOption{owner: s, mode: choice.mode, icon: choice.icon}
		o.refresh = o.Refresh
		o.ExtendBaseWidget(o)
		s.options = append(s.options, o)
		row.Add(o)
	}
	frame := canvas.NewRectangle(color.Transparent)
	frame.StrokeWidth = BorderWidth
	return &solidRenderer{rect: frame, fill: "", stroke: ColorBorder, content: row}
}

type themeOption struct {
	widget.BaseWidget
	hoverable
	owner *ThemeSwitch
	mode  Mode
	icon  IconName
}

func (o *themeOption) Cursor() desktop.Cursor  { return desktop.PointerCursor }
func (o *themeOption) Tapped(*fyne.PointEvent) { o.owner.set(o.mode) }

func (o *themeOption) CreateRenderer() fyne.WidgetRenderer {
	icon := NewIcon(o.icon)
	icon.Side = 12
	bg := canvas.NewRectangle(color.Transparent)
	r := &themeOptionRenderer{option: o, bg: bg, icon: icon}
	r.Refresh()
	return r
}

type themeOptionRenderer struct {
	option *themeOption
	bg     *canvas.Rectangle
	icon   *Icon
}

func (r *themeOptionRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.icon.Resize(size)
}

func (r *themeOptionRenderer) MinSize() fyne.Size { return fyne.NewSquareSize(24) }

func (r *themeOptionRenderer) Refresh() {
	active := r.option.owner.Mode == r.option.mode
	r.bg.FillColor = color.Transparent
	if active {
		r.bg.FillColor = Color(ColorAccent)
	}
	r.bg.Refresh()
	r.icon.Color = ColorDim
	if active || r.option.hovered {
		r.icon.Color = theme.ColorNameForeground
	}
	r.icon.Refresh()
}

func (r *themeOptionRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.icon} }
func (r *themeOptionRenderer) Destroy()                     {}
