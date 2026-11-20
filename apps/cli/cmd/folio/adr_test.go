package main

import (
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"

	"folio/cli/internal/client"
)

const anADR = `{"id":"d3","project_id":"p1","number":3,"ref":"ADR-0003","slug":"tree-or-graph","status":"proposed","version":1,
"content":{"title":"Tree or graph","context":"Blockers cross branches.","drivers":[],"options":[{"k":"a","text":"Tree","pros":["simple"],"cons":["no cross links"]},{"k":"b","text":"Graph","pros":[],"cons":[]}],
"chosen":"b","outcome":"Graph","why":"Edges show blockers.","positive":[],"negative":[],"links":[]},
"created_at":"2026-11-20T10:00:00Z","updated_at":"2026-11-20T10:00:00Z"}`

func runADR(t *testing.T, args ...string) error {
	t.Helper()
	stdout := os.Stdout
	devnull, err := os.OpenFile(os.DevNull, os.O_WRONLY, 0)
	if err != nil {
		t.Fatal(err)
	}
	os.Stdout = devnull
	t.Cleanup(func() {
		os.Stdout = stdout
		_ = devnull.Close()
		flagProject = ""
	})
	cmd := adrCommand()
	cmd.SetOut(devnull)
	cmd.SetErr(devnull)
	cmd.SetArgs(args)
	return cmd.Execute()
}

func TestParseDecisionRef(t *testing.T) {
	for in, want := range map[string]int{"ADR-0003": 3, "adr-3": 3, "0003": 3, "3": 3, " ADR-12 ": 12} {
		got, err := parseDecisionRef(in)
		if err != nil || got != want {
			t.Errorf("parseDecisionRef(%q) = %d, %v", in, got, err)
		}
	}
	for _, in := range []string{"", "x", "0", "ADR-", "-2", "ADR-1.5"} {
		if _, err := parseDecisionRef(in); err == nil {
			t.Errorf("parseDecisionRef(%q) accepted", in)
		}
	}
}

func TestADRRoutes(t *testing.T) {
	base := "/api/folio/projects/p1/decisions"
	cases := []struct {
		name   string
		args   []string
		method string
		path   string
		body   map[string]any
	}{
		{"list", []string{"list", "--status", "proposed"}, http.MethodGet, base + "?status=proposed", nil},
		{"show", []string{"show", "ADR-0003"}, http.MethodGet, base + "/3", nil},
		{"history", []string{"history", "3"}, http.MethodGet, base + "/3/versions", nil},
		{"accept", []string{"accept", "adr-3"}, http.MethodPost, base + "/3/status", map[string]any{"status": "accepted"}},
		{"reject", []string{"reject", "3"}, http.MethodPost, base + "/3/status", map[string]any{"status": "rejected"}},
		{"deprecate", []string{"deprecate", "3"}, http.MethodPost, base + "/3/status", map[string]any{"status": "deprecated"}},
		{"supersede", []string{"supersede", "3"}, http.MethodPost, base + "/3/supersede", nil},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got := knowledgeServer(t, anADR)
			if err := runADR(t, append(tc.args, "-p", "p1")...); err != nil {
				t.Fatal(err)
			}
			var sent *request
			for i, r := range *got {
				if r.method == tc.method && r.path == tc.path {
					sent = &(*got)[i]
				}
			}
			if sent == nil {
				t.Fatalf("no %s %s among %+v", tc.method, tc.path, *got)
			}
			for k, v := range tc.body {
				if sent.body[k] != v {
					t.Fatalf("body %v, want %s=%v", sent.body, k, v)
				}
			}
		})
	}
}

func TestReviseChangesOnlyTheGivenFields(t *testing.T) {
	got := knowledgeServer(t, anADR)
	err := runADR(t, "revise", "3", "-p", "p1", "--why", "Blockers cross branches.", "--good", "one view", "--good", "fewer tickets")
	if err != nil {
		t.Fatal(err)
	}
	reqs := *got
	if len(reqs) != 2 || reqs[0].method != http.MethodGet || reqs[1].method != http.MethodPatch || reqs[1].path != "/api/folio/projects/p1/decisions/3" {
		t.Fatalf("requests = %+v", reqs)
	}
	content, _ := reqs[1].body["content"].(map[string]any)
	if content["why"] != "Blockers cross branches." || content["outcome"] != "Graph" || content["title"] != "Tree or graph" {
		t.Fatalf("content = %v", content)
	}
	positive, _ := content["positive"].([]any)
	if len(positive) != 2 || positive[1] != "fewer tickets" {
		t.Fatalf("positive = %v", content["positive"])
	}
	if options, _ := content["options"].([]any); len(options) != 2 {
		t.Fatalf("options lost: %v", content["options"])
	}
}

func TestReviseWithNoFlagsSendsNothing(t *testing.T) {
	got := knowledgeServer(t, anADR)
	if err := runADR(t, "revise", "3", "-p", "p1"); err == nil {
		t.Fatal("a revise with no change was accepted")
	}
	if len(*got) != 0 {
		t.Fatalf("requests = %+v", *got)
	}
}

func TestRenderMADR(t *testing.T) {
	d := client.Decision{
		Number: 3, Ref: "ADR-0003", Status: "superseded", SupersededBy: "d5", Supersedes: "d1",
		DecidedAt: "2026-11-21T09:00:00Z", CreatedAt: "2026-11-20T10:00:00Z",
		Content: client.DecisionContent{
			Title: "Tree or graph", Context: "Blockers cross branches.", Drivers: []string{"show blockers"},
			Options: []client.DecisionOption{
				{Key: "a", Text: "Tree", Pros: []string{"simple"}, Cons: []string{"no cross links"}},
				{Key: "b", Text: "Graph"},
			},
			Chosen: "b", Outcome: "Graph", Why: "Edges show blockers.",
			Positive: []string{"one view"}, Negative: []string{"cycles need a check"},
			Links: []string{"https://example.test/spec"},
		},
	}
	want := `# Tree or graph

- Status: superseded by ADR-0005
- Date: 2026-11-21

## Context and Problem Statement

Blockers cross branches.

## Decision Drivers

- show blockers

## Considered Options

- Tree
- Graph

## Decision Outcome

Chosen option: "Graph".

Edges show blockers.

### Positive Consequences

- one view

### Negative Consequences

- cycles need a check

## Pros and Cons of the Options

### Tree

- Good, because simple
- Bad, because no cross links

## Links

- Supersedes ADR-0001
- https://example.test/spec
`
	got := renderMADR(d, map[string]int{"d1": 1, "d5": 5})
	if got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestRenderMADRLeavesOutEmptySections(t *testing.T) {
	d := client.Decision{
		Number: 4, Ref: "ADR-0004", Status: "proposed", CreatedAt: "2026-11-20T10:00:00Z",
		Content: client.DecisionContent{Title: "Name the column", Outcome: "Call it state."},
	}
	want := "# Name the column\n\n- Status: proposed\n- Date: 2026-11-20\n\n## Decision Outcome\n\nCall it state.\n"
	if got := renderMADR(d, nil); got != want {
		t.Fatalf("got:\n%q\nwant:\n%q", got, want)
	}
	d.Content.Chosen, d.Content.Options = "a", []client.DecisionOption{{Key: "a", Text: "State"}, {Key: "b", Text: "Status"}}
	d.Content.Outcome = "State"
	if got := renderMADR(d, nil); !strings.HasSuffix(got, "Chosen option: \"State\".\n") {
		t.Fatalf("no why must end the outcome, got:\n%s", got)
	}
	d.Content.Why = "API clients already send state."
	if got := renderMADR(d, nil); !strings.HasSuffix(got, "Chosen option: \"State\".\n\nAPI clients already send state.\n") {
		t.Fatalf("the why must stay as written, got:\n%s", got)
	}
}

func TestHistoryNamesTheAuthors(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/api/folio/projects/p1":
			_, _ = w.Write([]byte(`{"id":"p1","ref":"acme/web/p1","slug":"p1","members":[
				{"user_id":"u1","name":"Ada Lovelace","email":"ada@example.test","role":"owner"},
				{"user_id":"u2","email":"bob@example.test","role":"editor"}]}`))
		case "/api/folio/projects/p1/decisions/3/versions":
			_, _ = w.Write([]byte(`{"versions":[
				{"version":1,"status":"proposed","author":"u1","at":"2026-11-20T10:00:00Z","content":{"title":"Tree or graph"}},
				{"version":2,"status":"proposed","author":"u2","at":"2026-11-20T11:00:00Z","content":{"title":"Tree or graph"}},
				{"version":3,"status":"accepted","author":"u9","at":"2026-11-20T12:00:00Z","content":{"title":"Tree or graph"}}]}`))
		default:
			http.NotFound(w, r)
		}
	}))
	t.Cleanup(server.Close)
	t.Setenv("FOLIO_URL", server.URL)
	t.Setenv("FOLIO_TOKEN", "tok")

	t.Cleanup(func() { flagProject = "" })
	out := captureStdout(t, func() error {
		cmd := adrCommand()
		cmd.SetArgs([]string{"history", "3", "-p", "p1"})
		return cmd.Execute()
	})
	for _, want := range []string{"Ada Lovelace", "bob@example.test", "u9"} {
		if !strings.Contains(out, want) {
			t.Errorf("history does not show %q:\n%s", want, out)
		}
	}
}
