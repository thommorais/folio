package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

func NewMarkdownBody(markdown string) fyne.CanvasObject {
	rt := widget.NewRichTextFromMarkdown(markdown)
	rt.Segments = pageSegments(rt.Segments)
	rt.Wrapping = fyne.TextWrapWord
	return container.NewThemeOverride(rt, flatPopupTheme{})
}

func pageSegments(segments []widget.RichTextSegment) []widget.RichTextSegment {
	for index, segment := range segments {
		switch segment := segment.(type) {
		case *widget.CodeBlockSegment:
			segments[index] = &pageCodeSegment{segment}
		case *widget.TableSegment:
			segments[index] = &pageTableSegment{segment}
		case *widget.ParagraphSegment:
			segment.Texts = pageSegments(segment.Texts)
		case *widget.ListSegment:
			segment.Items = pageSegments(segment.Items)
		}
	}
	return segments
}

type pageCodeSegment struct {
	*widget.CodeBlockSegment
}

func (s *pageCodeSegment) Visual() fyne.CanvasObject {
	label := widget.NewLabelWithStyle(s.Text, fyne.TextAlignLeading, fyne.TextStyle{Monospace: true})
	panel := NewSurface(theme.ColorNameInputBackground, newHorizontalScroll(label))
	panel.Stroke = theme.ColorNameInputBorder
	return panel
}

func (s *pageCodeSegment) Update(object fyne.CanvasObject) {
	panel := object.(*Surface)
	panel.Content.(*horizontalScroll).Content.(*widget.Label).SetText(s.Text)
}

type pageTableSegment struct {
	*widget.TableSegment
}

func (s *pageTableSegment) Visual() fyne.CanvasObject {
	visual := s.TableSegment.Visual()
	if scroll, ok := visual.(*container.Scroll); ok {
		return newHorizontalScroll(scroll.Content)
	}
	return visual
}
