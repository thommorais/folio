package rules_test

import (
	"testing"

	"folio/folio-core/domain/rules"
)

func TestNumberedNameKeepsAFreeName(t *testing.T) {
	if got := rules.NumberedName("  API ", nil); got != "API" {
		t.Errorf("got %q, want the trimmed name", got)
	}
	if got := rules.NumberedName("API", []string{"Web"}); got != "API" {
		t.Errorf("got %q, want API", got)
	}
}

func TestNumberedNameTakesTheNextFreeNumber(t *testing.T) {
	cases := []struct {
		name  string
		taken []string
		want  string
	}{
		{"API", []string{"API"}, "API #2"},
		{"API", []string{"api"}, "API #2"},
		{"api ", []string{"  API  "}, "api #2"},
		{"API", []string{"API", "API #2"}, "API #3"},
		{"API", []string{"API", "api #3"}, "API #2"},
		{"API", []string{"API", "API #2", "API #3"}, "API #4"},
	}
	for _, tc := range cases {
		if got := rules.NumberedName(tc.name, tc.taken); got != tc.want {
			t.Errorf("NumberedName(%q, %q) = %q, want %q", tc.name, tc.taken, got, tc.want)
		}
	}
}

func TestNumberedNameBecomesAUsableSlug(t *testing.T) {
	if got := rules.Slugify("API #2"); got != "api-2" {
		t.Errorf("slug of a numbered name = %q, want api-2", got)
	}
}
