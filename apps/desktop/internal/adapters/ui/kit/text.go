package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type TextVariant int

const (
	TextBody TextVariant = iota
	TextDim
	TextSmall
	TextCaption
	TextSubheading
	TextTitle
	TextHeading
	TextBrand
	TextMono
	TextDisplay
)

type textSpec struct {
	size  float32
	color fyne.ThemeColorName
	font  fyne.Resource
	mono  bool
}

func specFor(v TextVariant) textSpec {
	switch v {
	case TextDim:
		return textSpec{size: SizeText, color: ColorDim}
	case TextSmall:
		return textSpec{size: SizeTextSmall, color: ColorDim}
	case TextCaption:
		return textSpec{size: SizeTextSmall, color: ColorDimmer}
	case TextSubheading:
		return textSpec{size: SizeText, color: theme.ColorNameForeground}
	case TextTitle:
		return textSpec{size: SizeTextLarge, color: theme.ColorNameForeground}
	case TextHeading:
		return textSpec{size: SizeHeading, color: theme.ColorNameForeground, font: FontSerif}
	case TextBrand:
		return textSpec{size: SizeTextLarge, color: theme.ColorNameForeground, font: FontSerif}
	case TextMono:
		return textSpec{size: SizeTextSmall, color: theme.ColorNameForeground, mono: true}
	case TextDisplay:
		return textSpec{size: SizeDisplay, color: theme.ColorNameForeground, mono: true}
	}
	return textSpec{size: SizeText, color: theme.ColorNameForeground}
}

type Text struct {
	widget.BaseWidget
	Text      string
	Variant   TextVariant
	Color     fyne.ThemeColorName
	TextSize  float32
	Alignment fyne.TextAlign
	Truncate  bool
}

func NewText(text string, variant TextVariant) *Text {
	t := &Text{Text: text, Variant: variant}
	t.ExtendBaseWidget(t)
	return t
}

func NewTruncatedText(text string, variant TextVariant) *Text {
	t := NewText(text, variant)
	t.Truncate = true
	return t
}

func (t *Text) FullWidth() float32 {
	style, size, _, font := t.style()
	probe := canvas.NewText(t.Text, nil)
	probe.TextStyle, probe.TextSize, probe.FontSource = style, size, font
	return probe.MinSize().Width
}

func (t *Text) SetText(text string) {
	t.Text = text
	t.Refresh()
}

func (t *Text) style() (fyne.TextStyle, float32, fyne.ThemeColorName, fyne.Resource) {
	spec := specFor(t.Variant)
	if t.Color != "" {
		spec.color = t.Color
	}
	if t.TextSize > 0 {
		spec.size = t.TextSize
	}
	return fyne.TextStyle{Monospace: spec.mono}, spec.size, spec.color, spec.font
}

func (t *Text) CreateRenderer() fyne.WidgetRenderer {
	r := &textRenderer{text: t, label: canvas.NewText("", nil)}
	r.Refresh()
	return r
}

type textRenderer struct {
	text  *Text
	label *canvas.Text
	size  fyne.Size
}

func (r *textRenderer) measure(s string) fyne.Size {
	probe := canvas.NewText(s, nil)
	probe.TextStyle, probe.TextSize, probe.FontSource = r.label.TextStyle, r.label.TextSize, r.label.FontSource
	return probe.MinSize()
}

func (r *textRenderer) fit(width float32) string {
	full := r.text.Text
	if !r.text.Truncate || r.measure(full).Width <= width {
		return full
	}
	runes := []rune(full)
	lo, hi := 0, len(runes)
	for lo < hi {
		mid := (lo + hi + 1) / 2
		if r.measure(string(runes[:mid])+"…").Width <= width {
			lo = mid
		} else {
			hi = mid - 1
		}
	}
	return string(runes[:lo]) + "…"
}

func (r *textRenderer) Layout(size fyne.Size) {
	r.size = size
	r.label.Text = r.fit(size.Width)
	r.label.Resize(size)
	r.label.Move(fyne.NewPos(0, 0))
}

func (r *textRenderer) MinSize() fyne.Size {
	full := r.measure(r.text.Text)
	if r.text.Truncate {
		return fyne.NewSize(r.measure("…").Width, full.Height)
	}
	return full
}

func (r *textRenderer) Refresh() {
	style, size, colorName, font := r.text.style()
	r.label.TextStyle, r.label.TextSize, r.label.FontSource = style, size, font
	r.label.Color = theme.Color(colorName)
	r.label.Alignment = r.text.Alignment
	r.label.Text = r.fit(r.size.Width)
	if r.size.Width == 0 {
		r.label.Text = r.text.Text
	}
	r.label.Refresh()
}

func (r *textRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.label} }
func (r *textRenderer) Destroy()                     {}

func NewParagraph(text string, color fyne.ThemeColorName) fyne.CanvasObject {
	rt := widget.NewRichText(&widget.TextSegment{
		Text:  text,
		Style: widget.RichTextStyle{ColorName: color, SizeName: theme.SizeNameText, Inline: true},
	})
	rt.Wrapping = fyne.TextWrapWord
	return container.NewThemeOverride(rt, flatPopupTheme{})
}
