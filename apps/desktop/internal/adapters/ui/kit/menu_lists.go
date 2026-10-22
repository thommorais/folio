package kit

import (
	"slices"

	"fyne.io/fyne/v2"
)

type Choice[T comparable] struct {
	Value T
	Label string
}

func ChoicesOf[T comparable](values []T, label func(T) string) []Choice[T] {
	out := make([]Choice[T], len(values))
	for i, v := range values {
		out[i] = Choice[T]{Value: v, Label: label(v)}
	}
	return out
}

func CheckList[T comparable](choices []Choice[T], selected []T, toggle func(T)) []fyne.CanvasObject {
	var out []fyne.CanvasObject
	for _, c := range choices {
		out = append(out, NewCheckItem(c.Label, slices.Contains(selected, c.Value), func() { toggle(c.Value) }))
	}
	return out
}

func PickOne[T comparable](choices []Choice[T], current T, set func(T), empty string) []fyne.CanvasObject {
	if len(choices) == 0 {
		return []fyne.CanvasObject{NewText(empty, TextSmall)}
	}
	var out []fyne.CanvasObject
	for _, c := range choices {
		out = append(out, NewCheckItem(c.Label, c.Value == current, func() {
			var next T
			if c.Value != current {
				next = c.Value
			}
			set(next)
		}))
	}
	return out
}

func SortList(choices []Choice[string], field string, desc bool, pick func(string), resetLabel string, reset func()) []fyne.CanvasObject {
	var out []fyne.CanvasObject
	for _, c := range choices {
		item := NewCheckItem(c.Label, c.Value == field, func() { pick(c.Value) })
		if c.Value == field {
			item.Trailing = "↑"
			if desc {
				item.Trailing = "↓"
			}
		}
		out = append(out, item)
	}
	if field != "" {
		item := NewCheckItem("Reset to "+resetLabel, false, reset)
		item.Dim = true
		out = append(out, item)
	}
	return out
}

func SubmenuItem(label string, open func()) *MenuItem {
	item := NewMenuItem(label, open)
	item.Trailing = "›"
	return item
}

func (m *Menu) ShowSubmenu(label string, items []fyne.CanvasObject, back func()) {
	up := NewMenuItem("‹ "+label, back)
	up.Dim = true
	list := Column(SpaceXSmall, items...)
	scroll := NewVScroll(list)
	scroll.SetMinSize(fyne.NewSize(0, min(300, list.MinSize().Height)))
	m.SetItems(up, NewDivider(), scroll)
}
