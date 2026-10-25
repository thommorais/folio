package kit

import (
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

func NewMarkdownBody(markdown string) fyne.CanvasObject {
	parsed := widget.NewRichTextFromMarkdown(markdown)
	blocks := Column(SpaceMedium)
	var paragraph []widget.RichTextSegment
	flush := func() {
		if len(paragraph) == 0 {
			return
		}
		heading := false
		for _, segment := range paragraph {
			if text, ok := segment.(*widget.TextSegment); ok && (text.Style.SizeName == theme.SizeNameHeadingText || text.Style.SizeName == theme.SizeNameSubHeadingText) {
				heading = true
				break
			}
		}
		if heading {
			var title strings.Builder
			for _, segment := range paragraph {
				title.WriteString(segment.Textual())
			}
			text := NewWrappedText(title.String(), TextTitle)
			text.Font = FontSerif
			blocks.Add(Inset(Insets{Top: SpaceSmall}, text))
		} else {
			blocks.Add(markdownText(paragraph, SizeText, fyne.TextWrapWord))
		}
		paragraph = nil
	}
	for _, segment := range parsed.Segments {
		switch segment := segment.(type) {
		case *widget.TextSegment:
			if segment.Text != "" {
				paragraph = append(paragraph, segment)
			}
			if !segment.Inline() {
				flush()
			}
		case *widget.ListSegment:
			flush()
			blocks.Add(markdownText([]widget.RichTextSegment{segment}, SizeText, fyne.TextWrapWord))
		case *widget.CodeBlockSegment:
			flush()
			blocks.Add(NewCodeBlock(segment.Text))
		case *widget.TableSegment:
			flush()
			blocks.Add(markdownTable(segment))
		case *widget.SeparatorSegment:
			flush()
			blocks.Add(NewDivider())
		default:
			paragraph = append(paragraph, segment)
		}
	}
	flush()
	if len(blocks.Objects) == 0 {
		return blocks
	}
	return Column(SpaceSmall, Row(0, Spacer(), markdownCopyButton("Copy Markdown", markdown)), blocks)
}

func NewCodeBlock(text string) fyne.CanvasObject {
	style := widget.RichTextStyleCodeBlock
	style.SizeName = SizeNameTextSmall
	code := markdownText([]widget.RichTextSegment{&widget.TextSegment{Text: text, Style: style}}, SizeTextSmall, fyne.TextWrapOff)
	header := Inset(Insets{Top: SpaceSmall, Right: SpaceSmall}, Row(0, Spacer(), markdownCopyButton("Copy code", text)))
	frame := NewSurface(theme.ColorNameBackground, Column(0, header, NewHScroll(Inset(Uniform(SpaceMedium), code))))
	frame.Stroke = ColorBorder
	return frame
}

func markdownCopyButton(label, text string) *Button {
	button := NewButton(label, nil)
	button.Icon = IconCopy
	button.Variant = ButtonGhost
	button.Sizing = ButtonXSmall
	button.OnTapped = func() {
		fyne.CurrentApp().Clipboard().SetContent(text)
		button.Text = "Copied"
		button.Icon = IconCheck
		button.Refresh()
	}
	return button
}

func markdownText(segments []widget.RichTextSegment, size float32, wrapping fyne.TextWrap) fyne.CanvasObject {
	markdownInline(segments)
	text := &markdownRichText{RichText: widget.RichText{Segments: segments, Wrapping: wrapping, Scroll: container.ScrollNone}, size: size}
	text.ExtendBaseWidget(text)
	return container.New(&unpadded{}, text)
}

func markdownInline(segments []widget.RichTextSegment) {
	for _, segment := range segments {
		switch segment := segment.(type) {
		case *widget.TextSegment:
			if segment.Style.TextStyle.Monospace {
				segment.Style.SizeName = SizeNameTextSmall
			}
		case *widget.ParagraphSegment:
			markdownInline(segment.Texts)
		case *widget.ListSegment:
			markdownInline(segment.Items)
		}
	}
}
