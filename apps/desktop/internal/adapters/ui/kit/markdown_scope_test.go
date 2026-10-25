package kit

import (
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/test"
)

func overrides(o fyne.CanvasObject) int {
	count := 0
	switch o.(type) {
	case *container.ThemeOverride:
		count++
	case *Button:
		return 0
	}
	switch v := o.(type) {
	case *fyne.Container:
		for _, c := range v.Objects {
			count += overrides(c)
		}
	case fyne.Widget:
		for _, c := range test.WidgetRenderer(v).Objects() {
			count += overrides(c)
		}
	}
	return count
}

func TestMarkdownTextHasNoThemeOverride(t *testing.T) {
	newTestApp(t)
	markdown := "# Title\n\nPlain, **bold**, *italic*, `code` and [a link](https://example.com).\n\n- one\n- two\n\n| A | B |\n|---|---|\n| x | y |\n\n```\nblock\n```"
	for name, object := range map[string]fyne.CanvasObject{
		"markdown": NewMarkdownBody(markdown),
		"preview":  NewPreview(markdown, 3, SizeNameTextSmall),
	} {
		if n := overrides(object); n != 0 {
			t.Errorf("%s has %d theme overrides; each one makes Fyne parse every font again and never frees it", name, n)
		}
	}
}
