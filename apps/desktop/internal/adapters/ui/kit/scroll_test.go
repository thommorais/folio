package kit

import (
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/test"
)

func nestedScrollPage(t *testing.T) (page, inner, table *fyne.Position, scrollAt func(dx, dy float32)) {
	app := test.NewTempApp(t)
	app.Settings().SetTheme(NewTheme(ModeLight))

	wide := NewHScroll(box(1600, 400))
	clip := NewVScroll(wide)
	clip.SetMinSize(fyne.NewSize(0, 200))
	shell := NewShell(nil, nil)
	shell.SetContent(Column(0, box(10, 600), clip, box(10, 600)))
	w := test.NewWindow(shell)
	w.Resize(fyne.NewSize(800, 600))
	shell.scroll.ScrollToOffset(fyne.NewPos(0, 400))

	at := fyne.CurrentApp().Driver().AbsolutePositionForObject(wide).Add(fyne.NewPos(20, 20))
	return &shell.scroll.Offset, &clip.Offset, &wide.Offset, func(dx, dy float32) { test.Scroll(w.Canvas(), at, dx, dy) }
}

func TestNestedVerticalScrollConsumesBeforePage(t *testing.T) {
	page, inner, _, scrollAt := nestedScrollPage(t)

	scrollAt(0, -150)
	if inner.Y != 150 || page.Y != 400 {
		t.Fatalf("inner %v page %v, want inner 150 page 400", inner.Y, page.Y)
	}

	scrollAt(0, -100)
	if inner.Y != 200 || page.Y != 450 {
		t.Fatalf("inner %v page %v, want inner 200 page 450", inner.Y, page.Y)
	}

	scrollAt(0, 300)
	if inner.Y != 0 || page.Y != 350 {
		t.Fatalf("inner %v page %v, want inner 0 page 350", inner.Y, page.Y)
	}
}

func TestNestedHorizontalScrollKeepsHorizontalDelta(t *testing.T) {
	page, inner, table, scrollAt := nestedScrollPage(t)

	scrollAt(-80, 0)
	if table.X != 80 || inner.Y != 0 || page.Y != 400 {
		t.Fatalf("table %v inner %v page %v, want table 80 and the rest unchanged", table.X, inner.Y, page.Y)
	}
}
