package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

func markdownTable(table *widget.TableSegment) fyne.CanvasObject {
	rows := table.Rows
	if table.Headers != nil {
		rows = append([][][]widget.RichTextSegment{table.Headers}, rows...)
	}
	columns := len(table.Alignments)
	for _, row := range rows {
		columns = max(columns, len(row))
	}
	if columns == 0 {
		return Column(0)
	}
	var cells []fyne.CanvasObject
	for _, row := range rows {
		for column := 0; column < columns; column++ {
			var segments []widget.RichTextSegment
			if column < len(row) {
				segments = row[column]
			}
			if len(segments) == 0 {
				segments = []widget.RichTextSegment{&widget.TextSegment{Text: " ", Style: widget.RichTextStyleInline}}
			}
			for _, segment := range segments {
				switch segment := segment.(type) {
				case *widget.TextSegment:
					segment.Style.SizeName = SizeNameTextSmall
					if column < len(table.Alignments) {
						segment.Style.Alignment = table.Alignments[column]
					}
				case *widget.HyperlinkSegment:
					segment.SizeName = SizeNameTextSmall
					if column < len(table.Alignments) {
						segment.Alignment = table.Alignments[column]
					}
				}
			}
			text := markdownText(segments, SizeTextSmall, fyne.TextWrapOff)
			cells = append(cells, NewSurface(theme.ColorNameBackground, Inset(Symmetric(SpaceSmall, SpaceMedium-SpaceXSmall), text)))
		}
	}
	grid := container.New(&markdownTableLayout{columns: columns}, cells...)
	return markdownTableFrame(NewSurface(ColorBorder, grid))
}

const (
	markdownTableMaxHeight    float32 = 1000
	markdownTableWindowHeight float32 = 0.9
)

func markdownTableFrame(content fyne.CanvasObject) *fyne.Container {
	return container.New(&markdownTableCap{}, NewVScroll(NewHScroll(content)))
}

type markdownTableCap struct{}

func (l *markdownTableCap) MinSize(objects []fyne.CanvasObject) fyne.Size {
	tall := objects[0].(*nestedScroll)
	height := min(tall.Content.MinSize().Height, markdownTableMaxHeight)
	if c := fyne.CurrentApp().Driver().CanvasForObject(tall); c != nil {
		height = min(height, c.Size().Height*markdownTableWindowHeight)
	}
	return fyne.NewSize(tall.MinSize().Width, height)
}
func (l *markdownTableCap) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(size)
}

type markdownTableLayout struct {
	columns         int
	widths, heights []float32
}

func (l *markdownTableLayout) measure(objects []fyne.CanvasObject) ([]float32, []float32) {
	l.widths = zeroed(l.widths, l.columns)
	l.heights = zeroed(l.heights, (len(objects)+l.columns-1)/l.columns)
	for i, object := range objects {
		size := object.MinSize()
		l.widths[i%l.columns] = max(l.widths[i%l.columns], size.Width)
		l.heights[i/l.columns] = max(l.heights[i/l.columns], size.Height)
	}
	return l.widths, l.heights
}

func zeroed(values []float32, n int) []float32 {
	if cap(values) < n {
		return make([]float32, n)
	}
	values = values[:n]
	clear(values)
	return values
}
func (l *markdownTableLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	widths, heights := l.measure(objects)
	size := fyne.NewSize(float32(len(widths)+1)*BorderWidth, float32(len(heights)+1)*BorderWidth)
	for _, width := range widths {
		size.Width += width
	}
	for _, height := range heights {
		size.Height += height
	}
	return size
}
func (l *markdownTableLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	widths, heights := l.measure(objects)
	minimum := float32(len(widths)+1) * BorderWidth
	for _, width := range widths {
		minimum += width
	}
	extra := max(0, size.Width-minimum) / float32(l.columns)
	y := BorderWidth
	for row, height := range heights {
		x := BorderWidth
		for column, width := range widths {
			index := row*l.columns + column
			if index >= len(objects) {
				break
			}
			objects[index].Move(fyne.NewPos(x, y))
			objects[index].Resize(fyne.NewSize(width+extra, height))
			x += width + extra + BorderWidth
		}
		y += height + BorderWidth
	}
}
