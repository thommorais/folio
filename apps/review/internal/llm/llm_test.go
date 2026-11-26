package llm

import (
	"context"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

type call struct {
	argv  []string
	dir   string
	env   []string
	stdin string
}

func fake(reply string) (*Claude, *call) {
	got := &call{}
	c := &Claude{Bin: "claude", Model: "claude-sonnet-5-5", run: func(_ context.Context, argv []string, dir string, env []string, stdin string) ([]byte, error) {
		got.argv, got.dir, got.env, got.stdin = argv, dir, env, stdin
		return []byte(reply), nil
	}}
	return c, got
}

func copyDir(t *testing.T) string {
	t.Helper()
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "a.go"), []byte("package a\n\nfunc A(n int) int { return 10 / n }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	return dir
}

const found = `{"category":"correctness","severity":"high","claim":"A divides by n without a check","trigger":"A(0)","impact":"panic","location":{"file":"a.go","symbol":"A","line":3},"citations":[{"file":"a.go","line":3,"text":"return 10 / n"}]}`

func TestDiscoverRunsClaudeReadOnlyInTheCopy(t *testing.T) {
	dir := copyDir(t)
	c, got := fake(`{"is_error":false,"structured_output":{"findings":[` + found + `]}}`)

	findings, run, err := c.Discover(context.Background(), DiscoverRequest{Dir: dir, Goal: "add A", Snapshot: "snap_1", Diff: "+func A", Verification: `{"failed":false}`, Untracked: []string{"new_test.go"}, Excluded: []string{".env"}})

	if err != nil {
		t.Fatal(err)
	}
	if len(findings) != 1 || findings[0].Claim != "A divides by n without a check" || len(findings[0].Citations) != 1 {
		t.Fatalf("findings %+v", findings)
	}
	if run.Model != "claude-sonnet-5-5" || !strings.HasPrefix(run.Prompt, "sha256:") || run.Schema != SchemaVersion {
		t.Fatalf("run %+v", run)
	}
	argv := strings.Join(got.argv, " ")
	for _, want := range []string{"claude -p", "--tools Read,Glob,Grep", "--json-schema ", "--permission-mode dontAsk", "--no-session-persistence", "--max-budget-usd ", "--system-prompt "} {
		if !strings.Contains(argv, want) {
			t.Fatalf("argv missing %q: %s", want, argv)
		}
	}
	if got.dir != dir || !slices.Contains(got.env, "FOLIO_REVIEW_INNER=1") || !slices.Contains(got.env, "FOLIO_VERIFY_INNER=1") {
		t.Fatalf("dir %q env has inner flags: %v", got.dir, slices.Contains(got.env, "FOLIO_REVIEW_INNER=1"))
	}
	for _, want := range []string{"add A", "snap_1", "+func A", `{"failed":false}`, "new_test.go", ".env"} {
		if !strings.Contains(got.stdin, want) {
			t.Fatalf("prompt missing %q:\n%s", want, got.stdin)
		}
	}
}

func TestDiscoverKeepsOnlyCitationsFoundInTheCopy(t *testing.T) {
	dir := copyDir(t)
	reply := strings.Replace(found, `"citations":[{"file":"a.go","line":3,"text":"return 10 / n"}]`,
		`"citations":[{"file":"a.go","line":3,"text":"return 10 / n"},{"file":"a.go","line":3,"text":"return 10 / m"},{"file":"../a.go","line":1,"text":"package a"},{"file":"b.go","line":1,"text":"package a"}]`, 1)
	c, _ := fake(`{"is_error":false,"structured_output":{"findings":[` + reply + `]}}`)

	findings, _, err := c.Discover(context.Background(), DiscoverRequest{Dir: dir})

	if err != nil || len(findings) != 1 {
		t.Fatalf("err %v findings %+v", err, findings)
	}
	if cs := findings[0].Citations; len(cs) != 1 || cs[0].Text != "return 10 / n" {
		t.Fatalf("citations %+v", cs)
	}
}

func TestDiscoverDropsAFindingWithoutAClaimTriggerImpactOrFile(t *testing.T) {
	incomplete := strings.Replace(found, `"trigger":"A(0)"`, `"trigger":" "`, 1)
	c, _ := fake(`{"is_error":false,"structured_output":{"findings":[` + found + `,` + incomplete + `]}}`)

	findings, _, err := c.Discover(context.Background(), DiscoverRequest{Dir: copyDir(t)})

	if err != nil || len(findings) != 1 {
		t.Fatalf("err %v findings %+v", err, findings)
	}
}

func TestDiscoverCutsALongDiff(t *testing.T) {
	c, got := fake(`{"is_error":false,"structured_output":{"findings":[]}}`)

	c.Discover(context.Background(), DiscoverRequest{Dir: copyDir(t), Diff: strings.Repeat("q", MaxDiff+500)})

	if strings.Count(got.stdin, "q") > MaxDiff || !strings.Contains(got.stdin, "cut") {
		t.Fatalf("prompt has %d bytes of diff", strings.Count(got.stdin, "q"))
	}
}

func TestDiscoverReturnsAClaudeError(t *testing.T) {
	c, _ := fake(`{"is_error":true,"subtype":"error_max_budget_usd"}`)

	if _, _, err := c.Discover(context.Background(), DiscoverRequest{Dir: copyDir(t)}); err == nil || !strings.Contains(err.Error(), "error_max_budget_usd") {
		t.Fatalf("err %v", err)
	}
}

func TestValidateSendsBothSetsAndKeepsOnlyKnownVerdicts(t *testing.T) {
	dir := copyDir(t)
	c, got := fake(`{"is_error":false,"structured_output":{"verdicts":[
		{"finding":"f1","stance":"disputed","rationale":"n is never 0","citations":[{"file":"a.go","line":3,"text":"return 10 / n"}]},
		{"finding":"f9","stance":"confirmed","rationale":"x","citations":[]},
		{"finding":"f2","stance":"maybe","rationale":"x","citations":[]}]}}`)
	theirs := []Claim{{ID: "f1", Claim: "A panics on zero", Trigger: "A(0)", Impact: "panic", File: "a.go", Line: 3}, {ID: "f2", Claim: "c2", File: "a.go"}}
	own := []Claim{{ID: "b_1", Claim: "B saw a missing test", File: "a.go"}}

	verdicts, run, err := c.Validate(context.Background(), ValidateRequest{Dir: dir, Goal: "add A", Findings: theirs, Own: own})

	if err != nil {
		t.Fatal(err)
	}
	if len(verdicts) != 1 || verdicts[0].Finding != "f1" || verdicts[0].Stance != "disputed" || len(verdicts[0].Citations) != 1 {
		t.Fatalf("verdicts %+v", verdicts)
	}
	if run.Schema != SchemaVersion || !strings.HasPrefix(run.Prompt, "sha256:") {
		t.Fatalf("run %+v", run)
	}
	for _, want := range []string{"A panics on zero", "B saw a missing test", "add A"} {
		if !strings.Contains(got.stdin, want) {
			t.Fatalf("prompt missing %q:\n%s", want, got.stdin)
		}
	}
	if got.dir != dir || !strings.Contains(strings.Join(got.argv, " "), "--tools Read,Glob,Grep") {
		t.Fatalf("dir %q argv %v", got.dir, got.argv)
	}
}
