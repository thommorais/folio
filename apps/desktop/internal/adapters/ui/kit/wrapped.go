package kit

import (
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type WrappedText struct {
	widget.BaseWidget
	Text     string
	Variant  TextVariant
	Color    fyne.ThemeColorName
	TextSize float32
	Font     fyne.Resource
	MaxLines int
}

func NewWrappedText(text string, variant TextVariant) *WrappedText {
	w := &WrappedText{Text: text, Variant: variant}
	w.ExtendBaseWidget(w)
	return w
}

func (w *WrappedText) spec() textSpec {
	spec := specFor(w.Variant)
	if w.Color != "" {
		spec.color = w.Color
	}
	if w.TextSize > 0 {
		spec.size = w.TextSize
	}
	if w.Font != nil {
		spec.font = w.Font
	}
	return spec
}

func (w *WrappedText) measure(s string) fyne.Size {
	spec := w.spec()
	probe := canvas.NewText(s, nil)
	probe.TextSize, probe.FontSource = spec.size, spec.font
	probe.TextStyle = fyne.TextStyle{Monospace: spec.mono}
	return probe.MinSize()
}

func (w *WrappedText) lines(width float32) []string {
	words := strings.Fields(w.Text)
	if len(words) == 0 {
		return []string{""}
	}
	var out []string
	current := words[0]
	for _, word := range words[1:] {
		candidate := current + " " + word
		if width > 0 && w.measure(candidate).Width > width {
			out = append(out, current)
			current = word
			continue
		}
		current = candidate
	}
	out = append(out, current)

	if w.MaxLines > 0 && len(out) > w.MaxLines {
		out = out[:w.MaxLines]
		last := []rune(out[len(out)-1] + "…")
		for len(last) > 1 && width > 0 && w.measure(string(last)).Width > width {
			last = append(last[:len(last)-2], '…')
		}
		out[len(out)-1] = string(last)
	}
	return out
}

func (w *WrappedText) CreateRenderer() fyne.WidgetRenderer {
	r := &wrappedRenderer{text: w}
	r.Refresh()
	return r
}

type wrappedRenderer struct {
	text    *WrappedText
	width   float32
	wrapped []string
	labels  []*canvas.Text
	widest  float32
	lineH   float32
}

func (r *wrappedRenderer) lineHeight() float32 { return r.lineH }

func (r *wrappedRenderer) measureWords() {
	r.widest = 0
	for _, word := range strings.Fields(r.text.Text) {
		r.widest = max(r.widest, r.text.measure(word).Width)
	}
	r.lineH = r.text.measure("M").Height
}

func (r *wrappedRenderer) Layout(size fyne.Size) {
	if size.Width != r.width {
		r.width = size.Width
		before := len(r.wrapped)
		r.rebuild()
		if len(r.wrapped) != before {
			r.text.Refresh()
		}
	}
	h := r.lineHeight()
	for i, l := range r.labels {
		l.Move(fyne.NewPos(0, float32(i)*h))
		l.Resize(fyne.NewSize(size.Width, h))
	}
}

func (r *wrappedRenderer) MinSize() fyne.Size {
	lines := max(1, len(r.wrapped))
	return fyne.NewSize(r.widest, float32(lines)*r.lineH)
}

func (r *wrappedRenderer) rebuild() {
	r.wrapped = r.text.lines(r.width)
	spec := r.text.spec()
	for len(r.labels) < len(r.wrapped) {
		r.labels = append(r.labels, canvas.NewText("", nil))
	}
	r.labels = r.labels[:len(r.wrapped)]
	for i, l := range r.labels {
		l.Text = r.wrapped[i]
		l.TextSize, l.FontSource = spec.size, spec.font
		l.TextStyle = fyne.TextStyle{Monospace: spec.mono}
		l.Color = theme.Color(spec.color)
		l.Refresh()
	}
}

func (r *wrappedRenderer) Refresh() {
	r.measureWords()
	r.rebuild()
	r.Layout(fyne.NewSize(r.width, 0))
}

func (r *wrappedRenderer) Objects() []fyne.CanvasObject {
	out := make([]fyne.CanvasObject, len(r.labels))
	for i, l := range r.labels {
		out[i] = l
	}
	return out
}

func (r *wrappedRenderer) Destroy() {}
