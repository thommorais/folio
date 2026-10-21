package ui

import (
	"strings"
	"testing"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

func TestTagToneMatchesWeb(t *testing.T) {
	cases := map[string]string{
		"web": "rose", "design": "orange", "decision": "rose", "Research": "amber",
		"api": "emerald", "ops": "emerald", "ünïcode": "emerald", "a longer tag": "emerald",
	}
	names := map[string]any{
		"sky": kit.ToneSky, "violet": kit.ToneViolet, "emerald": kit.ToneEmerald, "amber": kit.ToneAmber,
		"rose": kit.ToneRose, "teal": kit.ToneTeal, "orange": kit.ToneOrange, "indigo": kit.ToneIndigo,
	}
	for tag, want := range cases {
		if got := tagTone(tag); got != names[want] {
			t.Errorf("tagTone(%q) = %v, want %s", tag, got, want)
		}
	}
}

func TestStatusGlyphs(t *testing.T) {
	for _, s := range domain.IssueStatuses {
		svg := statusSVG(s, "#123456", "#ffffff")
		if !strings.Contains(svg, "#123456") || !strings.HasPrefix(svg, "<svg") {
			t.Errorf("%s glyph = %s", s, svg)
		}
	}
	if !strings.Contains(statusSVG(domain.StatusOpen, "#000000", "#ffffff"), "stroke-dasharray") {
		t.Fatal("open glyph is not dashed")
	}
	if !strings.Contains(statusSVG(domain.StatusDone, "#000000", "#fefefe"), "#fefefe") {
		t.Fatal("done glyph does not cut out the background")
	}
}

func TestPriorityGlyphFillsBars(t *testing.T) {
	cases := map[domain.Priority]int{domain.PriorityLow: 1, domain.PriorityMedium: 2, domain.PriorityHigh: 3}
	for p, filled := range cases {
		if got := strings.Count(prioritySVG(p, "#000000"), `opacity="1"`); got != filled {
			t.Errorf("%s filled bars = %d, want %d", p, got, filled)
		}
	}
}

func TestStatusLabels(t *testing.T) {
	for _, s := range domain.IssueStatuses {
		if statusLabel(s) == "" {
			t.Errorf("no label for %s", s)
		}
	}
	if statusLabel(domain.StatusInProgress) != "In progress" {
		t.Fatal(statusLabel(domain.StatusInProgress))
	}
}
