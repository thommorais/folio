package kit

import (
	"strings"
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/test"
)

func texts(o fyne.CanvasObject) []string {
	var out []string
	var walk func(fyne.CanvasObject)
	walk = func(o fyne.CanvasObject) {
		switch v := o.(type) {
		case *Button:
			out = append(out, v.Text)
			return
		case interface{ String() string }:
			out = append(out, v.String())
		}
		switch v := o.(type) {
		case *fyne.Container:
			for _, c := range v.Objects {
				walk(c)
			}
		case fyne.Widget:
			for _, c := range test.WidgetRenderer(v).Objects() {
				walk(c)
			}
		}
	}
	walk(o)
	return out
}

func TestCodeBlockShowsTheTextWithACopyButton(t *testing.T) {
	app := newTestApp(t)
	block := NewCodeBlock("make: *** [lint] Error 1")
	got := strings.Join(texts(block), "\n")
	if !strings.Contains(got, "Copy code") || !strings.Contains(got, "make: *** [lint] Error 1") || strings.Contains(got, "Copy Markdown") {
		t.Fatalf("texts %q", got)
	}

	button, ok := findButton(block, "Copy code")
	if !ok {
		t.Fatal("no copy button")
	}
	test.Tap(button)
	if app.Clipboard().Content() != "make: *** [lint] Error 1" {
		t.Fatalf("clipboard %q", app.Clipboard().Content())
	}
}

func findButton(o fyne.CanvasObject, text string) (*Button, bool) {
	if b, ok := o.(*Button); ok && b.Text == text {
		return b, true
	}
	var children []fyne.CanvasObject
	switch v := o.(type) {
	case *fyne.Container:
		children = v.Objects
	case fyne.Widget:
		children = test.WidgetRenderer(v).Objects()
	}
	for _, c := range children {
		if b, ok := findButton(c, text); ok {
			return b, true
		}
	}
	return nil, false
}
