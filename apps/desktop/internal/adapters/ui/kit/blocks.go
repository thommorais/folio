package kit

import (
	"image/color"
	"strconv"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/widget"
)

type columnsLayout struct {
	spans []int
	gap   float32
}

func Columns(spans []int, gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&columnsLayout{spans: spans, gap: gap}, objects...)
}

func (l *columnsLayout) total() int {
	sum := 0
	for _, s := range l.spans {
		sum += s
	}
	return sum
}

func (l *columnsLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	unit := (size.Width - l.gap*float32(len(l.spans)-1)) / float32(l.total())
	x := float32(0)
	for i, o := range objects {
		if i >= len(l.spans) {
			break
		}
		w := unit * float32(l.spans[i])
		o.Move(fyne.NewPos(x, 0))
		o.Resize(fyne.NewSize(w, size.Height))
		x += w + l.gap
	}
}

func (l *columnsLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for _, o := range objects {
		m := o.MinSize()
		s = fyne.NewSize(s.Width+m.Width, max(s.Height, m.Height))
	}
	return s.Add(fyne.NewSize(l.gap*float32(max(0, len(objects)-1)), 0))
}

func SectionHeader(label string, count int, showCount bool) fyne.CanvasObject {
	title := NewText(strings.ToUpper(label), TextSmall)
	if !showCount {
		return Row(0, title)
	}
	n := NewText(strconv.Itoa(count), TextSmall)
	n.Color = ColorDimmer
	return Row(SpaceSmall, title, n)
}

type ListRow struct {
	widget.BaseWidget
	hoverable
	Content   fyne.CanvasObject
	OnTapped  func()
	OnHovered func()
	Selected  bool
}

func NewListRow(content fyne.CanvasObject, onTapped func()) *ListRow {
	r := &ListRow{Content: content, OnTapped: onTapped}
	r.refresh = r.Refresh
	r.ExtendBaseWidget(r)
	return r
}

func (r *ListRow) Tapped(*fyne.PointEvent) {
	if r.OnTapped != nil {
		r.OnTapped()
	}
}

func (r *ListRow) MouseIn(event *desktop.MouseEvent) {
	r.hoverable.MouseIn(event)
	if r.OnHovered != nil {
		r.OnHovered()
	}
}

func (r *ListRow) Cursor() desktop.Cursor {
	if r.OnTapped == nil {
		return desktop.DefaultCursor
	}
	return desktop.PointerCursor
}

func (r *ListRow) CreateRenderer() fyne.WidgetRenderer {
	rr := &listRowRenderer{row: r, bg: canvas.NewRectangle(color.Transparent), body: Inset(Symmetric(12, SpaceMedium), r.Content)}
	rr.Refresh()
	return rr
}

type listRowRenderer struct {
	row  *ListRow
	bg   *canvas.Rectangle
	body *fyne.Container
}

func (r *listRowRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.body.Resize(size)
}

func (r *listRowRenderer) MinSize() fyne.Size { return r.body.MinSize() }

func (r *listRowRenderer) Refresh() {
	r.bg.FillColor = color.Transparent
	if (r.row.hovered || r.row.Selected) && r.row.OnTapped != nil {
		r.bg.FillColor = Color(ColorAccent)
	}
	r.bg.Refresh()
	r.body.Refresh()
}

func (r *listRowRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.body} }
func (r *listRowRenderer) Destroy()                     {}

func NewBorderedList(rows ...fyne.CanvasObject) fyne.CanvasObject {
	items := make([]fyne.CanvasObject, 0, len(rows)*2)
	for i, row := range rows {
		if i > 0 {
			items = append(items, NewDivider())
		}
		items = append(items, row)
	}
	box := NewSurface("", Column(0, items...))
	box.Stroke = ColorBorder
	return box
}

func NewBox(content fyne.CanvasObject, padding Insets) fyne.CanvasObject {
	box := NewSurface("", Inset(padding, content))
	box.Stroke = ColorBorder
	return box
}

type Chip struct {
	widget.BaseWidget
	hoverable
	Label    string
	OnRemove func()
}

func NewChip(label string, onRemove func()) *Chip {
	c := &Chip{Label: label, OnRemove: onRemove}
	c.refresh = c.Refresh
	c.ExtendBaseWidget(c)
	return c
}

func (c *Chip) Cursor() desktop.Cursor { return desktop.PointerCursor }

func (c *Chip) Tapped(*fyne.PointEvent) {
	if c.OnRemove != nil {
		c.OnRemove()
	}
}

func (c *Chip) CreateRenderer() fyne.WidgetRenderer {
	icon := NewIcon(IconListClear)
	icon.Color = ColorDim
	label := NewText(c.Label, TextDim)
	r := &filterChipRenderer{chip: c, bg: canvas.NewRectangle(color.Transparent), icon: icon, row: Inset(Symmetric(0, SpaceSmall), Row(4, icon, label))}
	r.Refresh()
	return r
}

type filterChipRenderer struct {
	chip *Chip
	bg   *canvas.Rectangle
	icon *Icon
	row  *fyne.Container
}

func (r *filterChipRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	r.row.Resize(size)
}

func (r *filterChipRenderer) MinSize() fyne.Size {
	return fyne.NewSize(r.row.MinSize().Width, SizeControl)
}

func (r *filterChipRenderer) Refresh() {
	r.bg.FillColor = Color(ColorSecondary)
	r.bg.Refresh()
	r.icon.Hidden = !r.chip.hovered
	r.row.Refresh()
}

func (r *filterChipRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.bg, r.row} }
func (r *filterChipRenderer) Destroy()                     {}

func NewMarkdownBody(markdown string) fyne.CanvasObject {
	rt := widget.NewRichTextFromMarkdown(markdown)
	rt.Wrapping = fyne.TextWrapWord
	return container.NewThemeOverride(rt, flatPopupTheme{})
}
