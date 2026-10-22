package domain

import "testing"

func TestLocationsStayOnConfiguredOrigins(t *testing.T) {
	for _, text := range []string{"https://elsewhere.test/share/secret", "https://folio.test.evil/share/secret", "not a URL", "https://folio.test/a/b/c/unknown"} {
		if _, ok := ParseLocation(text, "https://folio.test"); ok {
			t.Fatal(text)
		}
	}
	for _, tc := range []struct{ text, section, record string }{{"https://folio.test/acme/web/app/plans/123", "plans", "123"}, {"/knowledge/note", "knowledge", "note"}, {"/share/token", "share", "token"}, {"/acme/web/app/interview/decision", "interview", "decision"}} {
		got, ok := ParseLocation(tc.text, "https://folio.test/")
		if !ok || got.Section != tc.section || got.Record != tc.record {
			t.Fatalf("%s = %+v %v", tc.text, got, ok)
		}
	}
}
