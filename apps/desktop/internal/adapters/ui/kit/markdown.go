package kit

import (
	"image/color"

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
		style := markdownTheme{size: SizeText}
		for _, segment := range paragraph {
			if text, ok := segment.(*widget.TextSegment); ok && (text.Style.SizeName == theme.SizeNameHeadingText || text.Style.SizeName == theme.SizeNameSubHeadingText) {
				style.size, style.serif = SizeTextLarge, true
				break
			}
		}
		if style.serif {
			for _, segment := range paragraph {
				switch segment := segment.(type) {
				case *widget.TextSegment:
					segment.Style.TextStyle.Bold = false
					if !segment.Style.TextStyle.Monospace {
						segment.Style.SizeName = theme.SizeNameText
					}
				case *widget.HyperlinkSegment:
					segment.TextStyle.Bold = false
					segment.SizeName = theme.SizeNameText
				}
			}
		}
		content := markdownText(paragraph, style)
		if style.serif {
			content = Inset(Insets{Top: SpaceSmall}, content)
		}
		blocks.Add(content)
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
			blocks.Add(markdownText([]widget.RichTextSegment{segment}, markdownTheme{size: SizeText}))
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
	code := markdownText([]widget.RichTextSegment{&widget.TextSegment{Text: text, Style: widget.RichTextStyleCodeBlock}}, markdownTheme{size: SizeTextSmall})
	code.(*container.ThemeOverride).Content.(*markdownRichText).Wrapping = fyne.TextWrapOff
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

func markdownText(segments []widget.RichTextSegment, style markdownTheme) fyne.CanvasObject {
	markdownInline(segments)
	text := &markdownRichText{RichText: widget.RichText{Segments: segments, Wrapping: fyne.TextWrapWord, Scroll: container.ScrollNone}, style: style}
	text.ExtendBaseWidget(text)
	return container.NewThemeOverride(text, style)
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

type markdownTheme struct {
	size  float32
	serif bool
}

func (t markdownTheme) Color(name fyne.ThemeColorName, variant fyne.ThemeVariant) color.Color {
	if name == theme.ColorNameInputBackground {
		name = ColorAccent
	}
	return fyne.CurrentApp().Settings().Theme().Color(name, variant)
}
func (t markdownTheme) Font(style fyne.TextStyle) fyne.Resource {
	if t.serif && !style.Monospace && !style.Symbol {
		return FontSerif
	}
	if style.Bold && !style.Monospace {
		return theme.DefaultTheme().Font(style)
	}
	return fyne.CurrentApp().Settings().Theme().Font(style)
}
func (t markdownTheme) Icon(name fyne.ThemeIconName) fyne.Resource {
	return fyne.CurrentApp().Settings().Theme().Icon(name)
}
func (t markdownTheme) Size(name fyne.ThemeSizeName) float32 {
	switch name {
	case theme.SizeNamePadding, theme.SizeNameInnerPadding:
		return 0
	case theme.SizeNameText:
		return t.size
	case theme.SizeNameLineSpacing:
		return SpaceXSmall
	}
	return fyne.CurrentApp().Settings().Theme().Size(name)
}
