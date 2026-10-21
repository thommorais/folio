package ui

import (
	"reflect"
	"testing"
	"time"

	"folio/desktop/internal/domain"
)

func TestGreeting(t *testing.T) {
	at := func(hour int) time.Time { return time.Date(2026, 10, 21, hour, 30, 0, 0, time.Local) }
	cases := map[int]string{4: "Good evening", 5: "Good morning", 11: "Good morning", 12: "Good afternoon", 16: "Good afternoon", 17: "Good evening", 23: "Good evening"}
	for hour, want := range cases {
		if got := greeting(at(hour)); got != want {
			t.Errorf("greeting(%d:30) = %q, want %q", hour, got, want)
		}
	}
}

func TestFirstName(t *testing.T) {
	cases := map[string]string{"Ada Lovelace": "Ada", "  Grace  ": "Grace", "": "", "   ": ""}
	for in, want := range cases {
		if got := firstName(in); got != want {
			t.Errorf("firstName(%q) = %q, want %q", in, got, want)
		}
	}
}

func TestPlural(t *testing.T) {
	if got := plural(1, "domain", "domains"); got != "1 domain" {
		t.Fatal(got)
	}
	if got := plural(0, "domain", "domains"); got != "0 domains" {
		t.Fatal(got)
	}
}

func TestInsightsEmpty(t *testing.T) {
	got := buildInsights(nil, nil)
	want := []insight{{key: "empty", after: "No clients yet. Create one to get started."}}
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("got %+v", got)
	}
}

func TestInsightsFull(t *testing.T) {
	old := time.Date(2026, 1, 1, 0, 0, 0, 0, time.UTC)
	recent := old.Add(48 * time.Hour)
	clients := []domain.Client{{ID: "c1", Slug: "acme"}, {ID: "c2", Slug: "globex"}}
	domains := []domain.Domain{
		{ID: "d1", ClientID: "c1", Slug: "web", Name: "Web", UpdatedAt: old, Members: []domain.Member{{UserID: "a"}}},
		{ID: "d2", ClientID: "c2", Slug: "ops", Name: "Ops", UpdatedAt: recent, Members: []domain.Member{{UserID: "a"}, {UserID: "b"}}},
	}

	want := []insight{
		{key: "clients", before: "You work across ", link: "2 clients", after: "."},
		{key: "domains", before: "Spanning ", link: "2 domains", after: "."},
		{key: "recent", before: "Last touched: ", link: "Ops", after: ".", client: "globex", domain: "ops"},
		{key: "shared", link: "1 domain", after: " you share with someone else."},
	}
	if got := buildInsights(clients, domains); !reflect.DeepEqual(got, want) {
		t.Fatalf("got  %+v\nwant %+v", got, want)
	}
}

func TestInsightsSkipRecentWithoutItsClient(t *testing.T) {
	domains := []domain.Domain{{ID: "d1", ClientID: "missing", Name: "Web"}}
	for _, i := range buildInsights(nil, domains) {
		if i.key == "recent" {
			t.Fatal("recent insight without a known client")
		}
	}
}

func TestOrderMembers(t *testing.T) {
	members := []domain.Member{
		{Name: "Zed", Role: domain.RoleViewer},
		{Name: "", Email: "bob@x.io", Role: domain.RoleEditor},
		{Name: "Ann", Role: domain.RoleEditor},
		{Name: "Max", Role: domain.RoleOwner},
	}
	var got []string
	for _, m := range orderMembers(members) {
		got = append(got, memberLabel(m))
	}
	want := []string{"Max", "Ann", "bob@x.io", "Zed"}
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("got %v", got)
	}
	if memberLabel(domain.Member{}) != "Unknown" {
		t.Fatal("empty member label")
	}
}
