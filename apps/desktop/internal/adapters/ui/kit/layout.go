package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/layout"
)

type stackLayout struct {
	gap      float32
	vertical bool
}

func Row(gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&stackLayout{gap: gap}, objects...)
}

func Column(gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&stackLayout{gap: gap, vertical: true}, objects...)
}

func Spacer() fyne.CanvasObject {
	return layout.NewSpacer()
}

func (l *stackLayout) main(s fyne.Size) float32 {
	if l.vertical {
		return s.Height
	}
	return s.Width
}

func (l *stackLayout) cross(s fyne.Size) float32 {
	if l.vertical {
		return s.Width
	}
	return s.Height
}

func (l *stackLayout) expands(o fyne.CanvasObject) bool {
	spacer, ok := o.(layout.SpacerObject)
	if !ok {
		return false
	}
	if l.vertical {
		return spacer.ExpandVertical()
	}
	return spacer.ExpandHorizontal()
}

func visible(objects []fyne.CanvasObject) []fyne.CanvasObject {
	out := make([]fyne.CanvasObject, 0, len(objects))
	for _, o := range objects {
		if o.Visible() {
			out = append(out, o)
		}
	}
	return out
}

func (l *stackLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	shown := 0
	for _, o := range objects {
		if o.Visible() {
			shown++
		}
	}
	if shown == 0 {
		return
	}

	fixed := l.gap * float32(shown-1)
	spacers := 0
	for _, o := range objects {
		if !o.Visible() {
			continue
		}
		if l.expands(o) {
			spacers++
			continue
		}
		fixed += l.main(o.MinSize())
	}

	extra := float32(0)
	if spacers > 0 {
		extra = max(0, l.main(size)-fixed) / float32(spacers)
	}

	offset := float32(0)
	for _, o := range objects {
		if !o.Visible() {
			continue
		}
		length := l.main(o.MinSize())
		if l.expands(o) {
			length = extra
		}
		if l.vertical {
			o.Move(fyne.NewPos(0, offset))
			o.Resize(fyne.NewSize(size.Width, length))
		} else {
			o.Move(fyne.NewPos(offset, 0))
			o.Resize(fyne.NewSize(length, size.Height))
		}
		offset += length + l.gap
	}
}

func (l *stackLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var mainSize, crossSize float32
	shown := 0
	for _, o := range objects {
		if !o.Visible() {
			continue
		}
		if shown > 0 {
			mainSize += l.gap
		}
		shown++
		m := o.MinSize()
		mainSize += l.main(m)
		crossSize = max(crossSize, l.cross(m))
	}
	if l.vertical {
		return fyne.NewSize(crossSize, mainSize)
	}
	return fyne.NewSize(mainSize, crossSize)
}

type Insets struct {
	Top, Right, Bottom, Left float32
}

func Uniform(v float32) Insets { return Insets{v, v, v, v} }

func Symmetric(vertical, horizontal float32) Insets {
	return Insets{vertical, horizontal, vertical, horizontal}
}

type insetLayout struct{ insets Insets }

func Inset(insets Insets, object fyne.CanvasObject) *fyne.Container {
	return container.New(&insetLayout{insets: insets}, object)
}

func (l *insetLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	in := l.insets
	for _, o := range objects {
		o.Move(fyne.NewPos(in.Left, in.Top))
		o.Resize(fyne.NewSize(size.Width-in.Left-in.Right, size.Height-in.Top-in.Bottom))
	}
}

func (l *insetLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for _, o := range objects {
		m := o.MinSize()
		s = fyne.NewSize(max(s.Width, m.Width), max(s.Height, m.Height))
	}
	return s.AddWidthHeight(l.insets.Left+l.insets.Right, l.insets.Top+l.insets.Bottom)
}

type fixedLayout struct {
	width, height float32
}

func Fixed(width, height float32, object fyne.CanvasObject) *fyne.Container {
	return container.New(&fixedLayout{width: width, height: height}, object)
}

func (l *fixedLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	for _, o := range objects {
		o.Move(fyne.NewPos(0, 0))
		o.Resize(size)
	}
}

func (l *fixedLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for _, o := range objects {
		m := o.MinSize()
		s = fyne.NewSize(max(s.Width, m.Width), max(s.Height, m.Height))
	}
	if l.width > 0 {
		s.Width = l.width
	}
	if l.height > 0 {
		s.Height = l.height
	}
	return s
}

type maxWidthLayout struct{ width float32 }

func MaxWidth(width float32, object fyne.CanvasObject) *fyne.Container {
	return container.New(&maxWidthLayout{width: width}, object)
}

func (l *maxWidthLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	width := min(size.Width, l.width)
	for _, o := range objects {
		o.Move(fyne.NewPos((size.Width-width)/2, 0))
		o.Resize(fyne.NewSize(width, size.Height))
	}
}

func (l *maxWidthLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for _, o := range objects {
		m := o.MinSize()
		s = fyne.NewSize(max(s.Width, m.Width), max(s.Height, m.Height))
	}
	return s
}

type gridLayout struct {
	columns int
	gap     float32
}

func Grid(columns int, gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&gridLayout{columns: columns, gap: gap}, objects...)
}

func (l *gridLayout) rows(objects []fyne.CanvasObject) [][]fyne.CanvasObject {
	var rows [][]fyne.CanvasObject
	for i := 0; i < len(objects); i += l.columns {
		rows = append(rows, objects[i:min(i+l.columns, len(objects))])
	}
	return rows
}

func rowHeight(row []fyne.CanvasObject) float32 {
	var h float32
	for _, o := range row {
		h = max(h, o.MinSize().Height)
	}
	return h
}

func (l *gridLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	cell := (size.Width - l.gap*float32(l.columns-1)) / float32(l.columns)
	y := float32(0)
	for _, row := range l.rows(visible(objects)) {
		h := rowHeight(row)
		for i, o := range row {
			o.Move(fyne.NewPos(float32(i)*(cell+l.gap), y))
			o.Resize(fyne.NewSize(cell, h))
		}
		y += h + l.gap
	}
}

func (l *gridLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var width, height, line float32
	shown := 0
	for _, o := range objects {
		if !o.Visible() {
			continue
		}
		if shown > 0 && shown%l.columns == 0 {
			height += line + l.gap
			line = 0
		}
		shown++
		m := o.MinSize()
		width = max(width, m.Width)
		line = max(line, m.Height)
	}
	height += line
	return fyne.NewSize(width*float32(l.columns)+l.gap*float32(l.columns-1), height)
}

type wrapLayout struct {
	gap   float32
	width float32
}

func Wrap(gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&wrapLayout{gap: gap}, objects...)
}

func (l *wrapLayout) place(objects []fyne.CanvasObject, width float32, apply bool) float32 {
	var x, y, line float32
	var row []fyne.CanvasObject
	placeRow := func() {
		if !apply {
			return
		}
		left := float32(0)
		for _, o := range row {
			m := o.MinSize()
			o.Move(fyne.NewPos(left, y+(line-m.Height)/2))
			o.Resize(m)
			left += m.Width + l.gap
		}
	}
	for _, o := range objects {
		if !o.Visible() {
			continue
		}
		m := o.MinSize()
		if x > 0 && x+m.Width > width {
			placeRow()
			x, y, line = 0, y+line+l.gap, 0
			row = row[:0]
		}
		if apply {
			row = append(row, o)
		}
		x += m.Width + l.gap
		line = max(line, m.Height)
	}
	placeRow()
	return y + line
}

func (l *wrapLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	l.width = size.Width
	l.place(objects, size.Width, true)
}

func (l *wrapLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var widest, total float32
	for _, o := range objects {
		if !o.Visible() {
			continue
		}
		w := o.MinSize().Width
		widest = max(widest, w)
		total += w + l.gap
	}
	width := l.width
	if width == 0 {
		width = total
	}
	return fyne.NewSize(widest, l.place(objects, max(width, widest), false))
}

type fillRowLayout struct {
	gap  float32
	fill int
}

func FillRow(gap float32, fill int, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&fillRowLayout{gap: gap, fill: fill}, objects...)
}

func (l *fillRowLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	fixed := float32(0)
	for i, o := range objects {
		if i > 0 {
			fixed += l.gap
		}
		if i != l.fill {
			fixed += o.MinSize().Width
		}
	}
	x := float32(0)
	for i, o := range objects {
		m := o.MinSize()
		w := m.Width
		if i == l.fill {
			w = max(0, size.Width-fixed)
		}
		h := min(m.Height, size.Height)
		if i == l.fill {
			h = size.Height
		}
		o.Move(fyne.NewPos(x, (size.Height-h)/2))
		o.Resize(fyne.NewSize(w, h))
		x += w + l.gap
	}
}

func (l *fillRowLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for i, o := range objects {
		m := o.MinSize()
		if i > 0 {
			s.Width += l.gap
		}
		s = fyne.NewSize(s.Width+m.Width, max(s.Height, m.Height))
	}
	return s
}
