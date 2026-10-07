package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"
)

func handoffsServer(t *testing.T) *[]string {
	t.Helper()

	var queries []string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		queries = append(queries, r.URL.RawQuery)
		if r.URL.Path != "/api/folio/projects/geral/entries" {
			w.WriteHeader(http.StatusNotFound)
			_, _ = w.Write([]byte(`{"message":"Not found."}`))
			return
		}
		_, _ = w.Write([]byte(`{"entries":[{"id":"e1","kind":"handoff","issue_id":"tk1","branch":"feat/gate","body":"State: gate missing.\nNext: wire it.","created_at":"2026-10-04T10:00:00Z","tags":[]}]}`))
	}))
	t.Cleanup(server.Close)

	t.Setenv("FOLIO_URL", server.URL)
	t.Setenv("FOLIO_TOKEN", "tok")
	t.Setenv("FOLIO_PROJECT", "")

	return &queries
}

func runHandoffs(t *testing.T, args ...string) (string, error) {
	t.Helper()

	stdout := os.Stdout
	reader, writer, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	os.Stdout = writer
	defer func() { os.Stdout = stdout }()

	cmd := handoffsCommand()
	cmd.SetArgs(args)
	runErr := cmd.Execute()

	_ = writer.Close()
	out, _ := io.ReadAll(reader)
	return string(out), runErr
}

func TestHandoffsListsTheProjectHandoffsWithTheTicketToResume(t *testing.T) {
	queries := handoffsServer(t)

	out, err := runHandoffs(t, "-p", "geral")
	if err != nil {
		t.Fatal(err)
	}

	if len(*queries) != 1 || !strings.Contains((*queries)[0], "kind=handoff") {
		t.Fatalf("queries = %v", *queries)
	}
	for _, want := range []string{"tk1", "2026-10-04", "feat/gate", "State: gate missing."} {
		if !strings.Contains(out, want) {
			t.Errorf("output lacks %q:\n%s", want, out)
		}
	}
	if strings.Contains(out, "Next: wire it.") {
		t.Errorf("output carries more than the first line:\n%s", out)
	}
}

func TestHandoffsFiltersByTicket(t *testing.T) {
	queries := handoffsServer(t)

	if _, err := runHandoffs(t, "-p", "geral", "--ticket", "tk1"); err != nil {
		t.Fatal(err)
	}

	if !strings.Contains((*queries)[0], "issue_id=tk1") {
		t.Fatalf("queries = %v", *queries)
	}
}

func TestHandoffsSkipsFinishedTicketsUnlessAll(t *testing.T) {
	queries := handoffsServer(t)

	if _, err := runHandoffs(t, "-p", "geral"); err != nil {
		t.Fatal(err)
	}
	if _, err := runHandoffs(t, "-p", "geral", "--all"); err != nil {
		t.Fatal(err)
	}

	if !strings.Contains((*queries)[0], "live=true") {
		t.Errorf("default query = %q, want live=true", (*queries)[0])
	}
	if strings.Contains((*queries)[1], "live=true") {
		t.Errorf("--all query = %q, want no live filter", (*queries)[1])
	}
}

func TestHandoffsRequiresAProject(t *testing.T) {
	handoffsServer(t)
	flagProject = ""

	if _, err := runHandoffs(t); err == nil {
		t.Fatal("expected a project error")
	}
}
