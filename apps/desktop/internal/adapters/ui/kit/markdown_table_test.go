package kit

import (
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/test"
)

func TestMarkdownTableHeightCap(t *testing.T) {
	for _, tc := range []struct {
		name            string
		content, window float32
		want            float32
	}{
		{"short table keeps its height", 400, 2000, 400},
		{"capped at 1000", 1500, 2000, 1000},
		{"capped at 90% of the window", 1500, 600, 540},
	} {
		t.Run(tc.name, func(t *testing.T) {
			test.NewTempApp(t)
			table := markdownTableFrame(box(10, tc.content))
			w := test.NewWindow(Column(0, table))
			w.Resize(fyne.NewSize(800, tc.window))
			if got := table.MinSize().Height; got != tc.want {
				t.Fatalf("height %v, want %v", got, tc.want)
			}
		})
	}
}

func TestMarkdownTableLayoutMinSizeDoesNotAllocate(t *testing.T) {
	grid := container.New(&markdownTableLayout{columns: 2}, box(10, 10), box(20, 5), box(5, 5), box(8, 12))
	grid.MinSize()
	if allocs := testing.AllocsPerRun(50, func() { grid.MinSize() }); allocs != 0 {
		t.Fatalf("MinSize allocates %.0f times", allocs)
	}
}
