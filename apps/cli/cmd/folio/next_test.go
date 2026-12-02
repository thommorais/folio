package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"

	"folio/cli/internal/client"
)

func TestNextAfterCreateNamesTheFirstStepOfAMapOrAGrilling(t *testing.T) {
	cases := map[string]string{
		"map":      "next: folio ticket frontier tk1",
		"grilling": "next: folio interview start tk1",
		"research": "",
		"":         "",
	}
	for wayfinder, want := range cases {
		if got := nextAfterCreate(client.Ticket{ID: "tk1", Wayfinder: wayfinder}); got != want {
			t.Errorf("%q: next = %q, want %q", wayfinder, got, want)
		}
	}
}

func TestNextAfterCloseClosesTheParentOnceNoChildIsOpen(t *testing.T) {
	closed := client.Ticket{ID: "c1", Status: "done", ParentID: "p1"}
	children := func(rest ...client.Ticket) []client.Ticket { return append([]client.Ticket{closed}, rest...) }

	cases := []struct {
		name  string
		brief client.TicketBrief
		want  string
	}{
		{"last open child", client.TicketBrief{Ticket: client.Ticket{ID: "p1", Status: "in_progress"}, Children: children(
			client.Ticket{ID: "c2", Status: "cancelled"},
			client.Ticket{ID: "c3", Status: "open", Archived: true},
		)}, "next: folio ticket update p1 --status done"},
		{"a sibling is open", client.TicketBrief{Ticket: client.Ticket{ID: "p1", Status: "in_progress"}, Children: children(
			client.Ticket{ID: "c2", Status: "blocked"},
		)}, ""},
		{"a map with an open decision", client.TicketBrief{Ticket: client.Ticket{ID: "p1", Status: "open", Wayfinder: "map"}, Children: children(
			client.Ticket{ID: "c2", Status: "open", Wayfinder: "grilling"},
		)}, "next: folio ticket frontier p1"},
		{"the parent is already closed", client.TicketBrief{Ticket: client.Ticket{ID: "p1", Status: "done"}, Children: children()}, ""},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := nextAfterClose(closed, c.brief); got != c.want {
				t.Errorf("next = %q, want %q", got, c.want)
			}
		})
	}
}

func closeServer(t *testing.T, closed, brief string) *[]string {
	t.Helper()

	var paths []string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		_, _ = io.Copy(io.Discard, r.Body)
		paths = append(paths, r.Method+" "+r.URL.Path)
		if r.URL.Path == "/api/folio/issues/p1/brief" {
			_, _ = w.Write([]byte(brief))
			return
		}
		_, _ = w.Write([]byte(closed))
	}))
	t.Cleanup(server.Close)

	t.Setenv("FOLIO_URL", server.URL)
	t.Setenv("FOLIO_TOKEN", "tok")
	t.Setenv("FOLIO_PROJECT", "")
	return &paths
}

const closedChild = `{"id":"c1","project_id":"pr1","kind":"ticket","status":"done","parent_id":"p1","tags":[],"depends_on":[]}`

const lastChildBrief = `{"issue":{"id":"p1","status":"in_progress","tags":[],"depends_on":[]},"children":[` + closedChild + `],"plans":[],"journal":[],"docs":[]}`

func TestClosingTheLastChildNamesTheParentClose(t *testing.T) {
	closeServer(t, closedChild, lastChildBrief)

	got := captureStdout(t, func() error {
		cmd := ticketCommand()
		cmd.SetArgs([]string{"update", "c1", "--status", "done"})
		return cmd.Execute()
	})

	if want := "c1\nnext: folio ticket update p1 --status done\n"; got != want {
		t.Errorf("printed %q, want %q", got, want)
	}
}

func TestAnUpdateThatDoesNotCloseSkipsTheParentRead(t *testing.T) {
	paths := closeServer(t, closedChild, lastChildBrief)

	got := captureStdout(t, func() error {
		cmd := ticketCommand()
		cmd.SetArgs([]string{"update", "c1", "--priority", "high"})
		return cmd.Execute()
	})

	if got != "c1\n" || len(*paths) != 1 {
		t.Errorf("printed %q after %v", got, *paths)
	}
}

func TestResolvingTheLastChildNamesTheParentClose(t *testing.T) {
	closeServer(t, closedChild, lastChildBrief)

	got := captureStdout(t, func() error {
		cmd := ticketCommand()
		cmd.SetArgs([]string{"resolve", "c1", "A graph.", "--cancel"})
		return cmd.Execute()
	})

	if want := "c1\nstatus: done\nnext: folio ticket update p1 --status done\n"; got != want {
		t.Errorf("printed %q, want %q", got, want)
	}
}

func TestAFailedParentReadLeavesOnlyTheWrite(t *testing.T) {
	closeServer(t, closedChild, `{"message":"boom"`)

	got := captureStdout(t, func() error {
		cmd := ticketCommand()
		cmd.SetArgs([]string{"update", "c1", "--status", "done"})
		return cmd.Execute()
	})

	if got != "c1\n" {
		t.Errorf("printed %q", got)
	}
}
