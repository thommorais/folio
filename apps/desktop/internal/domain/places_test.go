package domain

import "testing"

func TestPlacesMatchNamesAndSlugsWithValidScope(t *testing.T) {
	clients := []Client{{ID: "c", Slug: "acme", Name: "Acme"}}
	domains := []Domain{{ID: "d", ClientID: "c", Slug: "web", Name: "Web"}, {ID: "missing", ClientID: "unknown", Name: "Web"}}
	projects := []Project{{ID: "p", DomainID: "d", Name: "Website", Slug: "site"}, {ID: "q", DomainID: "unknown", Name: "Website"}}
	if got := MatchPlaces(" ", clients, domains, projects); len(got) != 0 {
		t.Fatal(got)
	}
	got := MatchPlaces("WEB", clients, domains, projects)
	if len(got) != 2 || got[0].Kind != "domain" || got[1].Project != "site" || got[1].Client != "acme" {
		t.Fatal(got)
	}
	if got := MatchPlaces("site", clients, domains, projects); len(got) != 1 || got[0].Project != "site" {
		t.Fatal(got)
	}
}
