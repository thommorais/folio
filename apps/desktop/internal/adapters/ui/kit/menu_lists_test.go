package kit

import (
	"slices"
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/test"
	"fyne.io/fyne/v2/widget"
)

func menuItems(t *testing.T, objects []fyne.CanvasObject) []*MenuItem {
	t.Helper()
	var out []*MenuItem
	for _, o := range objects {
		item, ok := o.(*MenuItem)
		if !ok {
			t.Fatalf("%T is not a menu item", o)
		}
		out = append(out, item)
	}
	return out
}

var fruit = ChoicesOf([]string{"apple", "pear", "plum"}, func(s string) string { return "Fruit " + s })

func TestCheckListChecksSelectedAndTogglesOnTap(t *testing.T) {
	newTestApp(t)
	var toggled []string
	items := menuItems(t, CheckList(fruit, []string{"pear"}, func(v string) { toggled = append(toggled, v) }))

	if len(items) != 3 || items[0].Text != "Fruit apple" || items[0].Checked || !items[1].Checked {
		t.Fatalf("items %+v", items)
	}
	test.Tap(items[0])
	test.Tap(items[1])
	if !slices.Equal(toggled, []string{"apple", "pear"}) {
		t.Fatalf("toggled %v", toggled)
	}
}

func TestPickOneSelectsOrClears(t *testing.T) {
	newTestApp(t)
	picked := "unset"
	items := menuItems(t, PickOne(fruit, "pear", func(v string) { picked = v }, "No fruit"))

	if !items[1].Checked || items[0].Checked {
		t.Fatalf("checked %v %v", items[0].Checked, items[1].Checked)
	}
	test.Tap(items[1])
	if picked != "" {
		t.Fatalf("tapping the current choice picked %q, want it cleared", picked)
	}
	test.Tap(items[2])
	if picked != "plum" {
		t.Fatalf("picked %q", picked)
	}
}

func TestPickOneSaysWhenThereIsNothingToPick(t *testing.T) {
	newTestApp(t)
	items := PickOne([]Choice[string]{}, "", func(string) {}, "No fruit")
	if len(items) != 1 {
		t.Fatalf("items %v", items)
	}
	if text, ok := items[0].(*Text); !ok || text.Text != "No fruit" {
		t.Fatalf("empty item %#v", items[0])
	}
}

func TestSortListMarksDirectionAndOffersReset(t *testing.T) {
	newTestApp(t)
	fields := ChoicesOf([]string{"title", "updated"}, func(s string) string { return s })
	var picked string
	reset := false

	unsorted := menuItems(t, SortList(fields, "", false, func(f string) { picked = f }, "newest", func() { reset = true }))
	if len(unsorted) != 2 || unsorted[0].Trailing != "" {
		t.Fatalf("unsorted %+v", unsorted)
	}

	sorted := menuItems(t, SortList(fields, "updated", true, func(f string) { picked = f }, "newest", func() { reset = true }))
	if len(sorted) != 3 || !sorted[1].Checked || sorted[1].Trailing != "↓" || sorted[0].Trailing != "" {
		t.Fatalf("sorted %+v", sorted)
	}
	last := sorted[2]
	if last.Text != "Reset to newest" || !last.Dim || last.Muted {
		t.Fatalf("reset item %+v", last)
	}
	test.Tap(sorted[0])
	test.Tap(last)
	if picked != "title" || !reset {
		t.Fatalf("picked %q reset %v", picked, reset)
	}
}

func TestDimMenuItemStillTaps(t *testing.T) {
	newTestApp(t)
	tapped := false
	item := NewMenuItem("Back", func() { tapped = true })
	item.Dim = true
	w := test.NewTempWindow(t, item)
	menu := ShowMenu(w.Canvas(), widget.NewLabel("anchor"), 200, item)
	defer menu.Hide()

	test.Tap(item)
	if !tapped {
		t.Fatal("dim item did not tap")
	}
}

func TestSubmenuShowsBackAndScrollsItsItems(t *testing.T) {
	newTestApp(t)
	w := test.NewTempWindow(t, widget.NewLabel("page"))
	w.Resize(fyne.NewSize(800, 600))
	anchor := widget.NewLabel("anchor")
	menu := ShowMenu(w.Canvas(), anchor, 200, SubmenuItem("Fruit", nil))
	defer menu.Hide()
	backs := 0

	menu.ShowSubmenu("Fruit", CheckList(fruit, nil, func(string) {}), func() { backs++ })
	items := menu.Items()
	back, ok := items[0].(*MenuItem)
	if !ok || back.Text != "‹ Fruit" || !back.Dim {
		t.Fatalf("back item %#v", items[0])
	}
	if _, ok := items[len(items)-1].(*nestedScroll); !ok {
		t.Fatalf("items are not in a scroll: %T", items[len(items)-1])
	}
	test.Tap(back)
	if backs != 1 {
		t.Fatalf("back tapped %d times", backs)
	}
}

func TestSubmenuItemPointsIntoTheSubmenu(t *testing.T) {
	newTestApp(t)
	opened := false
	item := SubmenuItem("Fruit", func() { opened = true })
	if item.Text != "Fruit" || item.Trailing != "›" {
		t.Fatalf("item %+v", item)
	}
	test.Tap(item)
	if !opened {
		t.Fatal("submenu did not open")
	}
}
