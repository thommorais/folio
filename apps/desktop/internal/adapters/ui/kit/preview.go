package kit

import (
	"strings"
	"sync"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/ast"
	"github.com/yuin/goldmark/text"
)

type run struct {
	text   string
	strong bool
	code   bool
}

func flatten(markdown string) []run {
	source := []byte(markdown)
	doc := goldmark.DefaultParser().Parse(text.NewReader(source))

	var runs []run
	add := func(s string, strong, code bool) {
		runs = append(runs, run{text: s, strong: strong, code: code})
	}

	var walk func(n ast.Node, strong bool)
	walk = func(n ast.Node, strong bool) {
		switch node := n.(type) {
		case *ast.Image, *ast.ThematicBreak, *ast.HTMLBlock, *ast.RawHTML:
			return
		case *ast.Text:
			add(string(node.Segment.Value(source)), strong, false)
			if node.SoftLineBreak() || node.HardLineBreak() {
				add(" ", strong, false)
			}
			return
		case *ast.String:
			add(string(node.Value), strong, false)
			return
		case *ast.CodeSpan:
			var b strings.Builder
			for c := node.FirstChild(); c != nil; c = c.NextSibling() {
				if t, ok := c.(*ast.Text); ok {
					b.Write(t.Segment.Value(source))
				}
			}
			add(b.String(), strong, true)
			return
		case *ast.FencedCodeBlock, *ast.CodeBlock:
			var b strings.Builder
			lines := n.Lines()
			for i := 0; i < lines.Len(); i++ {
				seg := lines.At(i)
				b.Write(seg.Value(source))
			}
			add(b.String(), strong, true)
			add(" ", false, false)
			return
		case *ast.Emphasis:
			if node.Level == 2 {
				strong = true
			}
		}
		for c := n.FirstChild(); c != nil; c = c.NextSibling() {
			walk(c, strong)
		}
		if n.Type() == ast.TypeBlock {
			add(" ", false, false)
		}
	}
	walk(doc, false)
	return normalize(runs)
}

func normalize(runs []run) []run {
	var out []run
	trailingSpace := true
	for _, r := range runs {
		s := strings.Join(strings.Fields(r.text), " ")
		if s == "" {
			if strings.TrimSpace(r.text) == "" && r.text != "" && !trailingSpace && len(out) > 0 {
				out[len(out)-1].text += " "
				trailingSpace = true
			}
			continue
		}
		lead := r.text[0] == ' ' || r.text[0] == '\n' || r.text[0] == '\t'
		tail := strings.HasSuffix(r.text, " ") || strings.HasSuffix(r.text, "\n") || strings.HasSuffix(r.text, "\t")
		if lead && !trailingSpace {
			s = " " + s
		}
		if tail {
			s += " "
		}
		if n := len(out); n > 0 && out[n-1].strong == r.strong && out[n-1].code == r.code {
			out[n-1].text += s
		} else {
			out = append(out, run{text: s, strong: r.strong, code: r.code})
		}
		trailingSpace = strings.HasSuffix(s, " ")
	}
	if n := len(out); n > 0 {
		out[n-1].text = strings.TrimRight(out[n-1].text, " ")
		if out[n-1].text == "" {
			out = out[:n-1]
		}
	}
	return out
}

func NewPreview(markdown string, lines int, size fyne.ThemeSizeName) fyne.CanvasObject {
	var segments []widget.RichTextSegment
	for _, r := range flatten(markdown) {
		style := widget.RichTextStyle{ColorName: ColorDim, SizeName: size, Inline: true}
		if r.strong {
			style.ColorName = theme.ColorNameForeground
		}
		if r.code {
			style.TextStyle = fyne.TextStyle{Monospace: true}
			style.SizeName = SizeNameTextSmall
		}
		segments = append(segments, &widget.TextSegment{Text: r.text, Style: style})
	}
	rt := widget.NewRichText(segments...)
	rt.Wrapping = fyne.TextWrapWord
	return container.New(&clampLayout{lines: lines, size: size}, container.NewThemeOverride(container.NewClip(rt), flatPopupTheme{}))
}

type clampLayout struct {
	lines int
	size  fyne.ThemeSizeName
}

type lineKey struct {
	name          fyne.ThemeSizeName
	text, spacing float32
}

type lineMetrics struct{ first, step float32 }

var (
	linesMu sync.Mutex
	lines   = map[lineKey]lineMetrics{}
)

func (l *clampLayout) lineHeight() (first, step float32) {
	sizes := flatPopupTheme{}
	key := lineKey{l.size, sizes.Size(l.size), sizes.Size(theme.SizeNameLineSpacing)}
	linesMu.Lock()
	defer linesMu.Unlock()
	if m, ok := lines[key]; ok {
		return m.first, m.step
	}
	probe := func(text string) float32 {
		rt := widget.NewRichText(&widget.TextSegment{Text: text, Style: widget.RichTextStyle{SizeName: l.size, Inline: true}})
		return container.NewThemeOverride(rt, flatPopupTheme{}).MinSize().Height
	}
	one := probe("M")
	m := lineMetrics{one, probe("M\nM") - one}
	lines[key] = m
	return m.first, m.step
}

func (l *clampLayout) content(objects []fyne.CanvasObject) fyne.CanvasObject {
	override := objects[0].(*container.ThemeOverride)
	return override.Content.(*container.Clip).Content
}

func (l *clampLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(size)
}

func (l *clampLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	inner := l.content(objects).MinSize()
	first, step := l.lineHeight()
	limit := first + float32(l.lines-1)*step
	return fyne.NewSize(0, min(inner.Height, limit))
}
