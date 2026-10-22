package remote_test

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"folio/desktop/internal/adapters/remote"
	"folio/desktop/internal/domain"
)

func TestDesktopViewAPIContracts(t *testing.T) {
	ctx := context.Background()
	for _, tc := range []struct {
		name, method, path, response string
		call                         func(*testing.T, *remote.Client)
		body                         func(*testing.T, map[string]any)
		public                       bool
	}{
		{name: "create ticket", method: "POST", path: "/api/folio/projects/p/issues", response: `{"slug":"new-ticket"}`, body: func(t *testing.T, b map[string]any) {
			if b["kind"] != "ticket" || b["title"] != "New ticket" || b["priority"] != "medium" {
				t.Fatal(b)
			}
			if _, ok := b["size"]; ok {
				t.Fatal("unsized ticket sent size")
			}
		}, call: func(t *testing.T, c *remote.Client) {
			slug, err := c.CreateTicket(ctx, "p", domain.IssueEdit{Title: "New ticket", Priority: domain.PriorityMedium})
			if err != nil || slug != "new-ticket" {
				t.Fatalf("%s %v", slug, err)
			}
		}},
		{name: "plan", method: "GET", path: "/api/folio/plans/pl", response: `{"id":"pl","project_id":"p","issue_id":"i","status":"active","progress":{"total":2,"done":1,"percent":50}}`, call: func(t *testing.T, c *remote.Client) {
			p, err := c.Plan(ctx, "pl")
			if err != nil || p.ProjectID != "p" || p.IssueID != "i" || p.Progress.Percent != 50 {
				t.Fatalf("%+v %v", p, err)
			}
		}},
		{name: "log", method: "GET", path: "/api/folio/entries/e", response: `{"id":"e","project_id":"p","plan_id":"pl","kind":"log","body":"Shipped","created_at":"2026-10-22T12:00:00Z"}`, call: func(t *testing.T, c *remote.Client) {
			e, err := c.Entry(ctx, "e")
			if err != nil || e.PlanID != "pl" || e.Kind != domain.EntryLog || e.CreatedAt.IsZero() {
				t.Fatalf("%+v %v", e, err)
			}
		}},
		{name: "journal slug", method: "GET", path: "/api/folio/projects/p/entries/a-note", response: `{"id":"e","project_id":"p","slug":"a-note","kind":"doc"}`, call: func(t *testing.T, c *remote.Client) {
			e, err := c.EntryBySlug(ctx, "p", "a-note")
			if err != nil || e.Slug != "a-note" || e.Kind != domain.EntryDoc {
				t.Fatalf("%+v %v", e, err)
			}
		}},
		{name: "knowledge", method: "GET", path: "/api/folio/knowledge", response: `{"knowledge":[{"id":"k","slug":"retry","title":"Retry writes","tags":["api"],"updated_at":"2026-10-22T12:00:00Z"}]}`, call: func(t *testing.T, c *remote.Client) {
			notes, err := c.Knowledge(ctx, "retry writes", 500)
			if err != nil || len(notes) != 1 || notes[0].UpdatedAt.IsZero() {
				t.Fatalf("%v %v", notes, err)
			}
		}},
		{name: "note", method: "GET", path: "/api/folio/knowledge/retry", response: `{"slug":"retry","body":"A durable outbox"}`, call: func(t *testing.T, c *remote.Client) {
			n, err := c.Note(ctx, "retry")
			if err != nil || n.Body != "A durable outbox" {
				t.Fatalf("%v %v", n, err)
			}
		}},
		{name: "search", method: "GET", path: "/api/folio/search", response: `{"hits":[{"kind":"ticket","id":"i","slug":"retry","client_slug":"acme","domain_slug":"web","project_slug":"desk"}]}`, call: func(t *testing.T, c *remote.Client) {
			hits, err := c.Search(ctx, "retry writes", 100)
			if err != nil || len(hits) != 1 || hits[0].ClientSlug != "acme" {
				t.Fatalf("%v %v", hits, err)
			}
		}},
		{name: "interview", method: "GET", path: "/api/folio/issues/i/interview", response: `{"id":"iv","issue_id":"i","project_id":"p","topic":"Choose","agent_status":"waiting","agent_since":"","state":{"questions":[{"id":"q","round":1,"status":"open","rec":{"option":"A","why":"Simple"}}]},"handled":2}`, call: func(t *testing.T, c *remote.Client) {
			i, err := c.CurrentInterview(ctx, "i")
			if err != nil || i.ID != "iv" || i.Handled != 2 || len(i.State.Questions) != 1 || i.State.Questions[0].Rec.Option != "A" {
				t.Fatalf("%+v %v", i, err)
			}
		}},
		{name: "interview send", method: "POST", path: "/api/folio/issues/i/interview/sends", response: `{"seq":3,"at":"2026-10-22T12:00:00Z","actions":[{"type":"answer","q":"q","kind":"accept"}]}`, body: func(t *testing.T, b map[string]any) {
			actions, ok := b["actions"].([]any)
			if !ok || len(actions) != 1 {
				t.Fatal(b)
			}
			a := actions[0].(map[string]any)
			if a["type"] != "answer" || a["q"] != "q" || a["kind"] != "accept" {
				t.Fatal(b)
			}
		}, call: func(t *testing.T, c *remote.Client) {
			sent, err := c.SendInterview(ctx, "i", []domain.InterviewAction{{Type: "answer", Q: "q", Kind: "accept"}})
			if err != nil || sent.Seq != 3 || sent.At.IsZero() {
				t.Fatalf("%+v %v", sent, err)
			}
		}},
		{name: "plan share", method: "POST", path: "/api/folio/plans/pl/shares", response: `{"id":"s","plan_id":"pl","token":"token","label":"Review"}`, call: func(t *testing.T, c *remote.Client) {
			s, err := c.CreatePlanShare(ctx, "pl", "Review")
			if err != nil || s.PlanID != "pl" {
				t.Fatalf("%v %v", s, err)
			}
		}},
		{name: "public ticket", method: "GET", path: "/api/share/secret", public: true, response: `{"kind":"issue","label":"Review","brief":{"issue":{"id":"i","title":"Decide"},"children":[{"id":"child","title":"Research"}],"docs":[{"id":"d","kind":"doc","body":"Detail"}]}}`, call: func(t *testing.T, c *remote.Client) {
			s, err := c.Shared(ctx, "secret")
			if err != nil || s.Kind != "issue" || s.Issue.Title != "Decide" || len(s.Tickets) != 1 || len(s.Docs) != 1 {
				t.Fatalf("%+v %v", s, err)
			}
		}},
		{name: "public plan", method: "GET", path: "/api/share/secret", public: true, response: `{"kind":"plan","label":"Review","plan":{"id":"pl","title":"Ship","progress":{"done":1,"total":2}},"tickets":[{"id":"i","title":"Build"}]}`, call: func(t *testing.T, c *remote.Client) {
			s, err := c.Shared(ctx, "secret")
			if err != nil || s.Plan.Title != "Ship" || s.Plan.Progress.Total != 2 || len(s.Tickets) != 1 {
				t.Fatalf("%+v %v", s, err)
			}
		}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.Method != tc.method || r.URL.Path != tc.path {
					t.Errorf("unexpected %s %s", r.Method, r.URL)
				}
				wantAuth := "tok"
				if tc.public {
					wantAuth = ""
				}
				if r.Header.Get("Authorization") != wantAuth {
					t.Error("incorrect auth header")
				}
				if tc.name == "knowledge" && (r.URL.Query().Get("q") != "retry writes" || r.URL.Query().Get("limit") != "500") {
					t.Error(r.URL)
				}
				if tc.name == "search" && (r.URL.Query().Get("q") != "retry writes" || r.URL.Query().Get("kind") != "knowledge,ticket,plan,doc,journal") {
					t.Error(r.URL)
				}
				if tc.body != nil {
					var body map[string]any
					if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
						t.Error(err)
					} else {
						tc.body(t, body)
					}
				}
				_, _ = w.Write([]byte(tc.response))
			}))
			defer server.Close()
			tc.call(t, remote.New(server.URL, func() string { return "tok" }))
		})
	}
}
