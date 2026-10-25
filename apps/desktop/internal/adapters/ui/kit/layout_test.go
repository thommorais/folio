package kit

import (
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/layout"
	"fyne.io/fyne/v2/test"
)

func box(w, h float32) *canvas.Rectangle {
	r := canvas.NewRectangle(nil)
	r.SetMinSize(fyne.NewSize(w, h))
	return r
}

func TestRowPlacesWithGapAndSpacer(t *testing.T) {
	a, b, c := box(10, 5), box(20, 8), box(30, 4)
	row := Row(4, a, layout.NewSpacer(), b, c)

	if got := row.MinSize(); got != fyne.NewSize(10+20+30+4*3, 8) {
		t.Fatalf("MinSize = %v", got)
	}

	row.Resize(fyne.NewSize(200, 10))
	if a.Position().X != 0 || c.Position().X != 200-30 || b.Position().X != 200-30-4-20 {
		t.Fatalf("positions a=%v b=%v c=%v", a.Position(), b.Position(), c.Position())
	}
	if a.Size().Height != 10 {
		t.Fatalf("cross axis not filled: %v", a.Size())
	}
}

func TestColumnSkipsHidden(t *testing.T) {
	a, b, c := box(10, 5), box(20, 8), box(30, 4)
	b.Hide()
	col := Column(2, a, b, c)

	if got := col.MinSize(); got != fyne.NewSize(30, 5+4+2) {
		t.Fatalf("MinSize = %v", got)
	}
	col.Resize(col.MinSize())
	if c.Position().Y != 7 {
		t.Fatalf("c at %v", c.Position())
	}
}

func TestInset(t *testing.T) {
	a := box(10, 10)
	in := Inset(Insets{Top: 1, Right: 2, Bottom: 3, Left: 4}, a)
	if got := in.MinSize(); got != fyne.NewSize(16, 14) {
		t.Fatalf("MinSize = %v", got)
	}
	in.Resize(fyne.NewSize(100, 50))
	if a.Position() != fyne.NewPos(4, 1) || a.Size() != fyne.NewSize(94, 46) {
		t.Fatalf("placed at %v size %v", a.Position(), a.Size())
	}
}

func TestGridRowsShareTallestHeight(t *testing.T) {
	a, b, c := box(10, 20), box(10, 50), box(10, 30)
	grid := Grid(2, 16, a, b, c)
	grid.Resize(fyne.NewSize(216, 200))

	if a.Size() != fyne.NewSize(100, 50) || b.Position() != fyne.NewPos(116, 0) {
		t.Fatalf("a=%v b@%v", a.Size(), b.Position())
	}
	if c.Position() != fyne.NewPos(0, 66) || c.Size().Height != 30 {
		t.Fatalf("c@%v %v", c.Position(), c.Size())
	}
	if got := grid.MinSize(); got != fyne.NewSize(36, 96) {
		t.Fatalf("MinSize = %v", got)
	}
}

func TestWrapBreaksLines(t *testing.T) {
	a, b, c := box(40, 10), box(40, 12), box(40, 10)
	wrap := Wrap(8, a, b, c)
	wrap.Resize(fyne.NewSize(100, 50))

	if b.Position() != fyne.NewPos(48, 0) || c.Position() != fyne.NewPos(0, 20) {
		t.Fatalf("b@%v c@%v", b.Position(), c.Position())
	}
}

func TestMaxWidthCentres(t *testing.T) {
	a := box(10, 10)
	m := MaxWidth(100, a)
	m.Resize(fyne.NewSize(300, 40))
	if a.Position() != fyne.NewPos(100, 0) || a.Size() != fyne.NewSize(100, 40) {
		t.Fatalf("a@%v %v", a.Position(), a.Size())
	}
}

func TestWrapMinSizeIsOneLineBeforeLayout(t *testing.T) {
	wrap := Wrap(8, box(40, 10), box(40, 12))
	if got := wrap.MinSize(); got != fyne.NewSize(40, 12) {
		t.Fatalf("MinSize = %v", got)
	}
	wrap.Resize(fyne.NewSize(60, 50))
	if got := wrap.MinSize(); got != fyne.NewSize(40, 30) {
		t.Fatalf("MinSize after narrow layout = %v", got)
	}
}

func TestColumnsBySpan(t *testing.T) {
	a, b := box(10, 10), box(10, 20)
	c := Columns([]int{8, 4}, 12, a, b)
	c.Resize(fyne.NewSize(132, 30))
	if a.Size() != fyne.NewSize(80, 30) || b.Position() != fyne.NewPos(92, 0) || b.Size().Width != 40 {
		t.Fatalf("a=%v b@%v %v", a.Size(), b.Position(), b.Size())
	}
}

func TestFillRowGivesRemainderToOneChild(t *testing.T) {
	a, b, c := box(10, 10), box(20, 10), box(30, 6)
	row := FillRow(4, 1, a, b, c)
	row.Resize(fyne.NewSize(200, 10))
	if b.Size().Width != 200-10-30-8 || c.Position() != fyne.NewPos(170, 2) {
		t.Fatalf("b=%v c@%v", b.Size(), c.Position())
	}
}

type countedBox struct {
	*canvas.Rectangle
	calls int
}

func (c *countedBox) MinSize() fyne.Size {
	c.calls++
	return c.Rectangle.MinSize()
}

func TestNestedLayoutsMeasureEachChildOnce(t *testing.T) {
	leaf := &countedBox{Rectangle: box(10, 10)}
	tree := fyne.CanvasObject(leaf)
	for range 6 {
		tree = Column(4, Row(4, Inset(Uniform(2), tree)))
	}
	tree.MinSize()
	if leaf.calls != 1 {
		t.Fatalf("leaf measured %d times for one MinSize", leaf.calls)
	}
}

func TestLayoutMinSizeDoesNotAllocate(t *testing.T) {
	tree := fyne.CanvasObject(box(10, 10))
	tree = Column(4, Row(4, Inset(Uniform(2), Fixed(0, 20, MaxWidth(100, tree))), box(5, 5)))
	if allocs := testing.AllocsPerRun(50, func() { tree.MinSize() }); allocs != 0 {
		t.Fatalf("MinSize allocates %.0f times", allocs)
	}
}

func TestSurfaceObjectsDoNotAllocate(t *testing.T) {
	newTestApp(t)
	renderer := test.WidgetRenderer(NewSurface(ColorCard, box(10, 10)))
	if allocs := testing.AllocsPerRun(50, func() { renderer.Objects() }); allocs != 0 {
		t.Fatalf("Objects allocates %.0f times", allocs)
	}
}
