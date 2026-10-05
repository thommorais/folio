package main

import (
	"net/http"
	"strings"
	"testing"
)

func TestTicketUpdateArchivesAndRestores(t *testing.T) {
	cases := map[string]bool{"--archive": true, "--unarchive": false}

	for flag, want := range cases {
		t.Run(flag, func(t *testing.T) {
			got := ticketServer(t, "folio")

			if err := runTicket(t, "", "update", "tk1", flag); err != nil {
				t.Fatal(err)
			}

			if len(*got) != 1 {
				t.Fatalf("requests = %d, want 1", len(*got))
			}
			req := (*got)[0]
			if req.method != http.MethodPatch || req.path != "/api/folio/issues/tk1" {
				t.Errorf("request = %s %s", req.method, req.path)
			}
			if archived, ok := req.body["archived"].(bool); !ok || archived != want {
				t.Errorf("archived = %v, want %v", req.body["archived"], want)
			}
		})
	}
}

func TestTicketUpdateRejectsArchiveWithUnarchive(t *testing.T) {
	got := ticketServer(t, "folio")

	err := runTicket(t, "", "update", "tk1", "--archive", "--unarchive")
	if err == nil || !strings.Contains(err.Error(), "mutually exclusive") {
		t.Errorf("error = %v, want a mutually exclusive complaint", err)
	}
	if len(*got) != 0 {
		t.Errorf("sent %d requests, want none", len(*got))
	}
}

func TestTicketListArchivedAsksForTheArchivedView(t *testing.T) {
	got := ticketServer(t, "folio")

	if err := runTicket(t, "", "list", "--archived"); err != nil {
		t.Fatal(err)
	}

	if q := (*got)[len(*got)-1].query; !strings.Contains(q, "archived=only") {
		t.Errorf("query = %q, want archived=only", q)
	}
}

func TestTicketListHidesArchivedByDefault(t *testing.T) {
	got := ticketServer(t, "folio")

	if err := runTicket(t, "", "list"); err != nil {
		t.Fatal(err)
	}

	if q := (*got)[len(*got)-1].query; strings.Contains(q, "archived") {
		t.Errorf("query = %q, want no archived parameter", q)
	}
}

func TestTicketCreateAndListCarryThePlan(t *testing.T) {
	got := ticketServer(t, "folio")

	if err := runTicket(t, "", "create", "A step", "--plan", "pl1", "--tags", "cli"); err != nil {
		t.Fatal(err)
	}
	if plan := (*got)[0].body["plan_id"]; plan != "pl1" {
		t.Errorf("plan_id = %v, want pl1", plan)
	}

	if err := runTicket(t, "", "list", "--plan", "pl1", "--parent", "tk1"); err != nil {
		t.Fatal(err)
	}
	if q := (*got)[len(*got)-1].query; !strings.Contains(q, "plan_id=pl1") || !strings.Contains(q, "parent=tk1") {
		t.Errorf("query = %q, want plan_id and parent", q)
	}
}
