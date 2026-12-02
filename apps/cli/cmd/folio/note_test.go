package main

import (
	"strings"
	"testing"

	"folio/cli/internal/client"
)

func TestTicketUpdateSendsTheNote(t *testing.T) {
	for name, args := range map[string][]string{
		"set":   {"update", "tk1", "--note", "waiting on review"},
		"clear": {"update", "tk1", "--note", ""},
	} {
		t.Run(name, func(t *testing.T) {
			got := ticketServer(t, "folio")

			if err := runTicket(t, "", args...); err != nil {
				t.Fatal(err)
			}

			note, ok := (*got)[0].body["note"].(string)
			if !ok || note != args[3] {
				t.Errorf("note = %#v, want %q", (*got)[0].body["note"], args[3])
			}
		})
	}
}

func TestTicketCreateSendsTheNote(t *testing.T) {
	got := ticketServer(t, "folio")

	if err := runTicket(t, "", "create", "Gate", "--note", "drafting the gate"); err != nil {
		t.Fatal(err)
	}

	if note := (*got)[0].body["note"]; note != "drafting the gate" {
		t.Errorf("note = %#v", note)
	}
}

func TestTicketDetailShowsTheNoteWithItsTime(t *testing.T) {
	ticket := client.Ticket{
		ID: "t1", Title: "Gate", Status: "in_progress", Priority: "high",
		Note: "waiting on review", NoteAt: "2026-12-01T09:30:00Z",
	}

	got := captureStdout(t, func() error { return renderTicketDetail(ticket) })

	if !strings.Contains(got, "note: waiting on review (set 2026-12-01 09:30 UTC)\n") {
		t.Fatalf("output =\n%s", got)
	}
}
