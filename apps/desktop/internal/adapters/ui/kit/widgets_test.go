package kit

import (
	"strings"
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/test"
)

func TestButtonTapAndDisable(t *testing.T) {
	newTestApp(t)
	taps := 0
	b := NewButton("Go", func() { taps++ })
	test.Tap(b)
	b.Disable()
	test.Tap(b)
	if taps != 1 {
		t.Fatalf("taps = %d, want 1", taps)
	}
}

func TestButtonSizes(t *testing.T) {
	newTestApp(t)
	cases := map[ButtonSize]float32{ButtonSmall: 32, ButtonMedium: 36, ButtonLarge: 40, ButtonXSmall: 28}
	for size, height := range cases {
		b := NewButton("Label", nil)
		b.Sizing = size
		if got := b.MinSize().Height; got != height {
			t.Errorf("size %d height = %v, want %v", size, got, height)
		}
	}
	icon := NewIconButton(IconPlus, nil)
	if got := icon.MinSize(); got != fyne.NewSquareSize(SizeControl) {
		t.Fatalf("icon button = %v", got)
	}
}

func TestTabsSelect(t *testing.T) {
	newTestApp(t)
	tabs := NewTabs(TabsUnderline, "A", "B", "C")
	test.WidgetRenderer(tabs)
	var got []int
	tabs.OnChanged = func(i int) { got = append(got, i) }

	test.Tap(tabs.tabs[2])
	test.Tap(tabs.tabs[2])
	test.Tap(tabs.tabs[0])
	if tabs.Selected != 0 || len(got) != 2 || got[0] != 2 || got[1] != 0 {
		t.Fatalf("selected = %d, changes = %v", tabs.Selected, got)
	}
	if !tabs.tabs[0].active || tabs.tabs[2].active {
		t.Fatal("active flags not updated")
	}
}

func TestTextTruncates(t *testing.T) {
	newTestApp(t)
	text := NewTruncatedText("A fairly long line of text", TextBody)
	r := test.WidgetRenderer(text).(*textRenderer)
	full := r.measure(text.Text).Width

	text.Resize(fyne.NewSize(full/2, 20))
	shown := r.label.Text
	if shown == text.Text || shown[len(shown)-len("…"):] != "…" {
		t.Fatalf("shown = %q", shown)
	}
	if r.measure(shown).Width > full/2 {
		t.Fatalf("truncated text still overflows: %q", shown)
	}

	text.Resize(fyne.NewSize(full+10, 20))
	if r.label.Text != text.Text {
		t.Fatalf("shown = %q, want full text", r.label.Text)
	}
}

func TestBadgeDetailWidens(t *testing.T) {
	newTestApp(t)
	plain := NewBadge("Name", BadgeMuted)
	detailed := NewBadge("Name", BadgeMuted)
	detailed.Detail = "owner"
	if detailed.MinSize().Width <= plain.MinSize().Width || plain.MinSize().Height != badgeHeight {
		t.Fatalf("plain %v detailed %v", plain.MinSize(), detailed.MinSize())
	}
}

func TestCardTapOnlyWhenInteractive(t *testing.T) {
	newTestApp(t)
	taps := 0
	card := NewInfoCard("Title", "Description", "meta", nil, func() { taps++ })
	test.Tap(card)
	inert := NewInfoCard("Title", "Description", "meta", nil, nil)
	test.Tap(inert)
	if taps != 1 {
		t.Fatalf("taps = %d", taps)
	}
}

func TestBreadcrumbsLastIsNotALink(t *testing.T) {
	newTestApp(t)
	tapped := ""
	row := NewBreadcrumbs(
		Crumb{Label: "Home", OnTapped: func() { tapped = "home" }},
		Crumb{Label: "Leaf", OnTapped: func() { tapped = "leaf" }},
	)
	if len(row.Objects) != 3 {
		t.Fatalf("objects = %d, want crumb, separator, crumb", len(row.Objects))
	}
	if _, ok := row.Objects[2].(*Text); !ok {
		t.Fatalf("last crumb is %T, want *Text", row.Objects[2])
	}
	link := row.Objects[0].(*fyne.Container).Objects[0].(*Link)
	if link.Text != "HOME" {
		t.Fatalf("label = %q", link.Text)
	}
	test.Tap(link)
	if tapped != "home" {
		t.Fatalf("tapped = %q", tapped)
	}
}

func TestThemeSwitch(t *testing.T) {
	newTestApp(t)
	var got Mode = -1
	s := NewThemeSwitch(ModeSystem, func(m Mode) { got = m })
	test.WidgetRenderer(s)
	test.Tap(s.options[1])
	if s.Mode != ModeDark || got != ModeDark {
		t.Fatalf("mode = %v, callback = %v", s.Mode, got)
	}
}

func TestCommandChipCopies(t *testing.T) {
	app := newTestApp(t)
	chip := NewCommandChip("folio do thing")
	test.WidgetRenderer(chip)
	test.Tap(chip)
	if got := app.Clipboard().Content(); got != "folio do thing" {
		t.Fatalf("clipboard = %q", got)
	}
	if !chip.copied {
		t.Fatal("copied state not shown")
	}
}

func TestMeterClamps(t *testing.T) {
	newTestApp(t)
	m := NewMeter(16)
	m.SetValue(2)
	if m.Value != 1 {
		t.Fatalf("value = %v", m.Value)
	}
	m.SetValue(-1)
	if m.Value != 0 {
		t.Fatalf("value = %v", m.Value)
	}
}

func TestThemeModes(t *testing.T) {
	light, dark := NewTheme(ModeLight), NewTheme(ModeDark)
	if light.Color(ColorPrimary, 0) == dark.Color(ColorPrimary, 0) {
		t.Fatal("forced modes resolve to the same palette")
	}
	system := NewTheme(ModeSystem)
	if system.Color(ColorPrimary, 1) != lightPalette.primary || system.Color(ColorPrimary, 0) != darkPalette.primary {
		t.Fatal("system mode ignores the variant")
	}
}

func newTestApp(t *testing.T) fyne.App {
	a := test.NewTempApp(t)
	a.Settings().SetTheme(NewTheme(ModeLight))
	return a
}

func TestTabsCanClearSelection(t *testing.T) {
	newTestApp(t)
	tabs := NewTabs(TabsUnderline, "A", "B")
	tabs.Selected = -1
	test.WidgetRenderer(tabs)
	tabs.OnChanged = func(i int) {
		if i >= 0 {
			tabs.Select(-1)
		}
	}
	test.Tap(tabs.tabs[1])
	if tabs.Selected != -1 || tabs.tabs[0].active || tabs.tabs[1].active {
		t.Fatalf("selected = %d, active = %v %v", tabs.Selected, tabs.tabs[0].active, tabs.tabs[1].active)
	}
}

func TestWrappedTextBreaksAndClamps(t *testing.T) {
	newTestApp(t)
	w := NewWrappedText("alpha beta gamma delta epsilon", TextBody)
	word := w.measure("alpha beta").Width

	if got := w.lines(word + 1); len(got) < 2 || got[0] != "alpha beta" {
		t.Fatalf("lines = %q", got)
	}
	if got := w.lines(0); len(got) != 1 {
		t.Fatalf("unbounded lines = %q", got)
	}
	w.MaxLines = 1
	got := w.lines(word + 1)
	if len(got) != 1 || !strings.HasSuffix(got[0], "…") || w.measure(got[0]).Width > word+1 {
		t.Fatalf("clamped = %q", got)
	}

	test.WidgetRenderer(w)
	w.MaxLines = 0
	w.Resize(fyne.NewSize(word+1, 100))
	if w.MinSize().Height <= w.measure("M").Height {
		t.Fatalf("min height did not grow with wrapping: %v", w.MinSize())
	}
}

func TestWrappedTextMinSizeReusesItsMeasurements(t *testing.T) {
	newTestApp(t)
	w := NewWrappedText("alpha beta gamma delta epsilon", TextBody)
	w.Resize(fyne.NewSize(400, 100))
	before := w.MinSize()

	if allocs := testing.AllocsPerRun(50, func() { w.MinSize() }); allocs > 0 {
		t.Fatalf("MinSize allocates %.0f times per call", allocs)
	}

	w.Text = "alpha supercalifragilisticexpialidocious"
	w.Refresh()
	if after := w.MinSize(); after.Width <= before.Width {
		t.Fatalf("MinSize %v did not follow the new text, was %v", after, before)
	}
}
