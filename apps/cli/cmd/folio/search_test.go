package main

import (
	"testing"

	"folio/cli/internal/client"
)

func TestHitRefNamesAnADRByItsReference(t *testing.T) {
	for _, tc := range []struct {
		hit  client.SearchHit
		want string
	}{
		{client.SearchHit{Kind: "adr", ID: "rec1", Slug: "7"}, "ADR-0007"},
		{client.SearchHit{Kind: "adr", ID: "rec2", Slug: "12345"}, "ADR-12345"},
		{client.SearchHit{Kind: "adr", ID: "rec3", Slug: ""}, "rec3"},
		{client.SearchHit{Kind: "ticket", ID: "rec4", Slug: "7"}, "rec4"},
	} {
		if got := hitRef(tc.hit); got != tc.want {
			t.Errorf("hitRef(%+v) = %q, want %q", tc.hit, got, tc.want)
		}
	}
}
