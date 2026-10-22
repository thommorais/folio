package remote_test

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"reflect"
	"testing"

	"folio/desktop/internal/adapters/remote"
	"folio/desktop/internal/domain"
)

func TestTicketWritesUseFolioAPI(t *testing.T) {
	type request struct {
		method, path string
		body         map[string]any
	}
	var got []request
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "tok" {
			t.Error("missing token")
		}
		var body map[string]any
		if r.Body != nil && r.ContentLength > 0 {
			if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
				t.Error(err)
			}
		}
		got = append(got, request{r.Method, r.URL.Path, body})
		if r.Method == "POST" {
			_, _ = w.Write([]byte(`{"id":"entry1"}`))
			return
		}
		w.WriteHeader(http.StatusNoContent)
	}))
	defer server.Close()
	c := remote.New(server.URL, func() string { return "tok" })
	ctx := context.Background()
	restored := false
	answer, entry := "Answer", "entry1"
	for _, err := range []error{
		c.PatchIssue(ctx, "i", domain.IssuePatch{Status: domain.StatusDone, Resolution: &answer, ResolutionEntry: &entry}),
		c.PatchIssue(ctx, "i", domain.IssuePatch{Archived: &restored}),
		c.EditIssue(ctx, "i", domain.IssueEdit{Title: "Title", Priority: domain.PriorityMedium}),
		c.DeleteIssue(ctx, "i"),
	} {
		if err != nil {
			t.Fatal(err)
		}
	}
	if id, err := c.CreateResolution(ctx, "p", "i", "Detail"); err != nil || id != "entry1" {
		t.Fatalf("entry = %s, %v", id, err)
	}
	if err := c.DeleteEntry(ctx, "entry1"); err != nil {
		t.Fatal(err)
	}
	want := []request{
		{"PATCH", "/api/folio/issues/i", map[string]any{"status": "done", "resolution": "Answer", "resolution_entry_id": "entry1"}},
		{"PATCH", "/api/folio/issues/i", map[string]any{"archived": false}},
		{"PATCH", "/api/folio/issues/i", map[string]any{"title": "Title", "body": "", "priority": "medium", "size": float64(0)}},
		{"DELETE", "/api/folio/issues/i", nil},
		{"POST", "/api/folio/projects/p/entries", map[string]any{"kind": "resolution", "issue_id": "i", "body": "Detail"}},
		{"DELETE", "/api/folio/entries/entry1", nil},
	}
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("requests = %#v", got)
	}
}

func TestShareLinksUseFolioAPI(t *testing.T) {
	var paths []string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		paths = append(paths, r.Method+" "+r.URL.Path)
		switch r.Method {
		case "GET":
			_, _ = w.Write([]byte(`{"shares":[{"id":"s","issue_id":"i","label":"Vendor","token":"secret","created_at":"2026-10-21T12:00:00Z"}]}`))
		case "POST":
			var body map[string]string
			_ = json.NewDecoder(r.Body).Decode(&body)
			if body["label"] != "Vendor" {
				t.Error(body)
			}
			_, _ = w.Write([]byte(`{"id":"s","issue_id":"i","label":"Vendor","token":"secret"}`))
		case "DELETE":
			w.WriteHeader(http.StatusNoContent)
		}
	}))
	defer server.Close()
	c := remote.New(server.URL, func() string { return "tok" })
	ctx := context.Background()
	links, err := c.Shares(ctx, "p")
	if err != nil || len(links) != 1 {
		t.Fatalf("links = %v, %v", links, err)
	}
	if links[0].CreatedAt.IsZero() || !links[0].LastAccessedAt.IsZero() {
		t.Fatal("invalid timestamps")
	}
	link, err := c.CreateShare(ctx, "i", "Vendor")
	if err != nil || link.Token != "secret" {
		t.Fatalf("link = %v, %v", link, err)
	}
	if err := c.RevokeShare(ctx, "s"); err != nil {
		t.Fatal(err)
	}
	if c.ShareURL(link.Token) != server.URL+"/share/secret" {
		t.Fatal("incorrect share URL")
	}
	c.SetWebURL("https://folio.example/")
	if c.ShareURL(link.Token) != "https://folio.example/share/secret" {
		t.Fatal("share URL ignored the web origin")
	}
	want := []string{"GET /api/folio/projects/p/shares", "POST /api/folio/issues/i/shares", "DELETE /api/folio/shares/s"}
	if !reflect.DeepEqual(paths, want) {
		t.Fatal(paths)
	}
}
