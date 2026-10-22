package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type markdownRichText struct {
	widget.RichText
	style markdownTheme
}

func (t *markdownRichText) CreateRenderer() fyne.WidgetRenderer {
	scale := t.style.size * 1.625 / fyne.MeasureText("M", t.style.size, fyne.TextStyle{}).Height
	r := &markdownTextRenderer{WidgetRenderer: t.RichText.CreateRenderer(), text: t, lineHeightScale: scale}
	r.styleObjects()
	return r
}

type markdownTextRenderer struct {
	fyne.WidgetRenderer
	text            *markdownRichText
	lineHeightScale float32
}

func (r *markdownTextRenderer) MinSize() fyne.Size {
	size := r.WidgetRenderer.MinSize()
	size.Height *= r.lineHeightScale
	return size
}

func (r *markdownTextRenderer) Layout(size fyne.Size) {
	r.WidgetRenderer.Layout(size)
	for _, object := range r.Objects() {
		position := object.Position()
		object.Move(fyne.NewPos(position.X, position.Y*r.lineHeightScale))
	}
}

func (r *markdownTextRenderer) Refresh() {
	r.WidgetRenderer.Refresh()
	r.styleObjects()
	r.Layout(r.text.Size())
}

func (r *markdownTextRenderer) styleObjects() {
	for _, object := range r.Objects() {
		if text, ok := object.(*canvas.Text); ok && !text.TextStyle.Monospace {
			var font fyne.Resource
			if r.text.style.serif {
				font = FontSerif
			} else if text.TextStyle.Bold {
				font = theme.DefaultTheme().Font(text.TextStyle)
			}
			if font != nil && text.FontSource != font {
				text.FontSource = font
				text.Refresh()
			}
		}
		if group, ok := object.(*fyne.Container); ok && len(group.Objects) == 2 {
			background, hasBackground := group.Objects[0].(*canvas.Rectangle)
			text, hasText := group.Objects[1].(*canvas.Text)
			if hasBackground && hasText && text.TextStyle.Monospace {
				background.FillColor = Color(ColorAccent)
				background.StrokeColor = Color(ColorBorder)
				background.StrokeWidth = BorderWidth
				background.Refresh()
			}
		}
	}
}
