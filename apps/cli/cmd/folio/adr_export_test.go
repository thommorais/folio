package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"folio/cli/internal/client"
)

const twoADRs = `{"decisions":[
{"id":"d1","number":1,"ref":"ADR-0001","slug":"tree-or-graph","status":"superseded","superseded_by":"d2","version":3,
 "content":{"title":"Tree or graph","outcome":"Tree"},"created_at":"2026-11-20T10:00:00Z"},
{"id":"d2","number":2,"ref":"ADR-0002","slug":"tree-or-graph-2","status":"accepted","supersedes":"d1","version":2,
 "content":{"title":"Graph after all","outcome":"Graph"},"decided_at":"2026-11-21T10:00:00Z","created_at":"2026-11-21T09:00:00Z"}]}`

func exportDecisions(t *testing.T) []client.Decision {
	t.Helper()
	return []client.Decision{
		{ID: "d1", Number: 1, Ref: "ADR-0001", Slug: "tree-or-graph", Status: "superseded", SupersededBy: "d2",
			Content: client.DecisionContent{Title: "Tree or graph", Outcome: "Tree"}, CreatedAt: "2026-11-20T10:00:00Z"},
		{ID: "d2", Number: 2, Ref: "ADR-0002", Slug: "tree-or-graph-2", Status: "accepted", Supersedes: "d1",
			Content: client.DecisionContent{Title: "Graph after all", Outcome: "Graph"}, CreatedAt: "2026-11-21T09:00:00Z"},
	}
}

func TestExportFilesNamesEachADRAndTheIndex(t *testing.T) {
	files := exportFiles(exportDecisions(t))
	if len(files) != 3 {
		t.Fatalf("files = %v", keys(files))
	}
	if !strings.Contains(files["0001-tree-or-graph.md"], "- Status: superseded by ADR-0002") {
		t.Errorf("0001 = %s", files["0001-tree-or-graph.md"])
	}
	if !strings.Contains(files["0002-tree-or-graph-2.md"], "- Supersedes ADR-0001") {
		t.Errorf("0002 = %s", files["0002-tree-or-graph-2.md"])
	}
	want := indexMarker + `
# Architecture decision records

| ADR | Title | Status |
| --- | --- | --- |
| [ADR-0001](0001-tree-or-graph.md) | Tree or graph | superseded by ADR-0002 |
| [ADR-0002](0002-tree-or-graph-2.md) | Graph after all | accepted |
`
	if files["README.md"] != want {
		t.Errorf("index:\n%s\nwant:\n%s", files["README.md"], want)
	}
}

func TestExportIndexEscapesPipesInTitles(t *testing.T) {
	d := exportDecisions(t)[:1]
	d[0].Status, d[0].SupersededBy = "accepted", ""
	d[0].Content.Title = "Tree | graph"
	if index := exportFiles(d)["README.md"]; !strings.Contains(index, `| Tree \| graph |`) {
		t.Errorf("index = %s", index)
	}
}

func keys(m map[string]string) []string {
	out := make([]string, 0, len(m))
	for k := range m {
		out = append(out, k)
	}
	return out
}

func TestExportWritesTheFilesAndRunsAgain(t *testing.T) {
	knowledgeServer(t, twoADRs)
	dir := filepath.Join(t.TempDir(), "docs", "adr")
	for range 2 {
		if err := runADR(t, "export", "-p", "p1", "--dir", dir); err != nil {
			t.Fatal(err)
		}
	}
	for _, name := range []string{"0001-tree-or-graph.md", "0002-tree-or-graph-2.md", "README.md"} {
		if _, err := os.Stat(filepath.Join(dir, name)); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestExportRefusesANumberTakenByAnotherFile(t *testing.T) {
	knowledgeServer(t, twoADRs)
	dir := t.TempDir()
	hand := filepath.Join(dir, "0002-use-postgres.md")
	if err := os.WriteFile(hand, []byte("# Use Postgres\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	err := runADR(t, "export", "-p", "p1", "--dir", dir)
	if err == nil || !strings.Contains(err.Error(), "0002-use-postgres.md") {
		t.Fatalf("err = %v", err)
	}
	if _, statErr := os.Stat(filepath.Join(dir, "0001-tree-or-graph.md")); !os.IsNotExist(statErr) {
		t.Fatal("export wrote files before it refused")
	}
}

func TestExportRefusesAnIndexItDidNotWrite(t *testing.T) {
	knowledgeServer(t, twoADRs)
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "README.md"), []byte("# Our decisions\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := runADR(t, "export", "-p", "p1", "--dir", dir); err == nil || !strings.Contains(err.Error(), "README.md") {
		t.Fatalf("err = %v", err)
	}
}

func TestExportDefaultsToTheRepoRoot(t *testing.T) {
	if got := defaultExportDir("/repo", "/repo/apps/cli"); got != filepath.Join("/repo", "docs", "adr") {
		t.Errorf("in a repo = %q", got)
	}
	if got := defaultExportDir("", "/tmp/work"); got != filepath.Join("/tmp/work", "docs", "adr") {
		t.Errorf("outside a repo = %q", got)
	}
}
