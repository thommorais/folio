package guide

import (
	"slices"
	"strings"
	"testing"
)

func TestGetWithoutReferenceGivesTheMainGuide(t *testing.T) {
	text, err := Get("")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(text, "# folio CLI\n") {
		t.Fatalf("want the main guide, got %q", firstLine(text))
	}
}

func TestGetGivesOneReference(t *testing.T) {
	for name, heading := range map[string]string{
		"adrs":       "# folio ADRs",
		"interviews": "# folio interviews",
		"knowledge":  "# folio knowledge base",
		"wayfinding": "# Wayfinding in folio",
	} {
		text, err := Get(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if firstLine(text) != heading {
			t.Errorf("%s: want %q, got %q", name, heading, firstLine(text))
		}
	}
}

func TestGetRefusesAnUnknownReferenceAndNamesTheKnownOnes(t *testing.T) {
	_, err := Get("guide")
	if err == nil {
		t.Fatal("want an error")
	}
	for _, name := range References() {
		if !strings.Contains(err.Error(), name) {
			t.Errorf("error does not name %q: %v", name, err)
		}
	}
}

func TestReferencesListsEachTopicOnceInOrder(t *testing.T) {
	want := []string{"adrs", "interviews", "knowledge", "wayfinding"}
	if got := References(); !slices.Equal(got, want) {
		t.Fatalf("want %v, got %v", want, got)
	}
}

func TestEveryReferenceTheGuideNamesExists(t *testing.T) {
	for _, name := range append([]string{""}, References()...) {
		text, _ := Get(name)
		for _, field := range strings.Split(text, "--reference ")[1:] {
			ref := strings.TrimRight(strings.Fields(field)[0], "`.,)")
			if _, err := Get(ref); err != nil {
				t.Errorf("%q names --reference %s: %v", name, ref, err)
			}
		}
	}
}

func firstLine(text string) string {
	line, _, _ := strings.Cut(text, "\n")
	return line
}
