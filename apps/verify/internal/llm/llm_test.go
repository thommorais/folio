package llm

import (
	"context"
	"errors"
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

func fake(reply string, err error) (*Claude, *call) {
	got := &call{}
	c := &Claude{Bin: "claude", Model: "claude-sonnet-5-5", Dir: "/repo", run: func(_ context.Context, argv []string, dir string, env []string, stdin string) ([]byte, error) {
		got.argv, got.dir, got.env, got.stdin = argv, dir, env, stdin
		return []byte(reply), err
	}}
	return c, got
}

const output = "src/a.ts:3:1 error x is never used\nsrc/b.ts:9:2 error y is never used\n2 problems"

func TestExcerptCallsClaudeHeadlessWithTheUsersLogin(t *testing.T) {
	c, got := fake(`{"type":"result","subtype":"success","is_error":false,"structured_output":{"summary":"Two variables are never used.","lines":["src/a.ts:3:1 error x is never used"]}}`, nil)
	ex, err := c.Excerpt(context.Background(), ExcerptRequest{Check: "lint", Command: "pnpm run lint", Output: output})
	if err != nil {
		t.Fatal(err)
	}
	if ex.Summary != "Two variables are never used." || !slices.Equal(ex.Lines, []string{"src/a.ts:3:1 error x is never used"}) {
		t.Fatalf("excerpt %+v", ex)
	}
	argv := strings.Join(got.argv, " ")
	for _, want := range []string{"claude -p", "--model claude-sonnet-5-5", "--output-format json", "--json-schema ", "--tools  ", "--permission-mode dontAsk", "--no-session-persistence", "--max-budget-usd ", "--system-prompt "} {
		if !strings.Contains(argv, want) {
			t.Fatalf("argv missing %q: %s", want, argv)
		}
	}
	if slices.Contains(got.argv, "--bare") {
		t.Fatal("--bare drops the user's login")
	}
	if got.dir != "/repo" || !slices.Contains(got.env, "FOLIO_VERIFY_INNER=1") {
		t.Fatalf("dir %q env %v", got.dir, got.env)
	}
	for _, want := range []string{"Check: lint", "Command: pnpm run lint", output} {
		if !strings.Contains(got.stdin, want) {
			t.Fatalf("prompt missing %q:\n%s", want, got.stdin)
		}
	}
}

func TestExcerptKeepsOnlyVerbatimLines(t *testing.T) {
	c, _ := fake(`{"is_error":false,"structured_output":{"summary":"x","lines":["src/a.ts:3:1 error x is never used","src/a.ts:3 x unused","","  src/b.ts:9:2 error y is never used  "]}}`, nil)
	ex, err := c.Excerpt(context.Background(), ExcerptRequest{Check: "lint", Output: output})
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"src/a.ts:3:1 error x is never used", "src/b.ts:9:2 error y is never used"}
	if !slices.Equal(ex.Lines, want) {
		t.Fatalf("lines %q", ex.Lines)
	}
}

func TestExcerptCapsLines(t *testing.T) {
	lines := make([]string, 30)
	for i := range lines {
		lines[i] = `"2 problems"`
	}
	c, _ := fake(`{"is_error":false,"structured_output":{"summary":"x","lines":[`+strings.Join(lines, ",")+`]}}`, nil)
	ex, _ := c.Excerpt(context.Background(), ExcerptRequest{Output: output})
	if len(ex.Lines) != MaxLines {
		t.Fatalf("kept %d lines", len(ex.Lines))
	}
}

func TestExcerptErrors(t *testing.T) {
	cases := map[string]struct {
		reply string
		err   error
		want  string
	}{
		"not installed": {"", errors.New(`exec: "claude": executable file not found in $PATH`), "claude: exec"},
		"model error":   {`{"is_error":true,"subtype":"error_max_budget_usd","result":"budget"}`, nil, "claude returned an error: error_max_budget_usd"},
		"no structure":  {`{"is_error":false,"result":"plain text"}`, nil, "claude returned no structured output"},
		"not json":      {`oops`, nil, "claude: "},
		"empty summary": {`{"is_error":false,"structured_output":{"summary":"  ","lines":[]}}`, nil, "claude returned an empty summary"},
	}
	for name, tc := range cases {
		c, _ := fake(tc.reply, tc.err)
		if _, err := c.Excerpt(context.Background(), ExcerptRequest{Output: output}); err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Fatalf("%s: err %v, want %q", name, err, tc.want)
		}
	}
}

func TestProposeReadsTheRepoWithReadOnlyTools(t *testing.T) {
	c, got := fake(`{"is_error":false,"structured_output":{"proposals":[{"check":"lint","run":["pnpm","exec","eslint","."],"paths":true,"reason":"The repo uses eslint.","evidence":[{"file":"package.json","line":3,"text":"\"eslint\": \"^9.0.0\""}]}]}}`, nil)

	ps, err := c.Propose(context.Background(), ProposeRequest{Checks: []string{"lint", "types"}, Stacks: []string{"node"}})
	if err != nil {
		t.Fatal(err)
	}

	want := Proposal{Check: "lint", Run: []string{"pnpm", "exec", "eslint", "."}, Paths: true, Reason: "The repo uses eslint.", Evidence: []Evidence{{File: "package.json", Line: 3, Text: `"eslint": "^9.0.0"`}}}
	if len(ps) != 1 || !slices.Equal(ps[0].Run, want.Run) || ps[0].Check != want.Check || !ps[0].Paths || ps[0].Reason != want.Reason || !slices.Equal(ps[0].Evidence, want.Evidence) {
		t.Fatalf("proposals %+v", ps)
	}
	argv := strings.Join(got.argv, " ")
	if !strings.Contains(argv, "--tools Read,Glob,Grep") || !strings.Contains(argv, "--permission-mode dontAsk") {
		t.Fatalf("argv %s", argv)
	}
	if got.dir != "/repo" || !slices.Contains(got.env, "FOLIO_VERIFY_INNER=1") {
		t.Fatalf("dir %q env %v", got.dir, got.env)
	}
	for _, want := range []string{"Checks: lint, types", "Stacks: node"} {
		if !strings.Contains(got.stdin, want) {
			t.Fatalf("prompt missing %q:\n%s", want, got.stdin)
		}
	}
}

func TestProposeReturnsTheClaudeError(t *testing.T) {
	c, _ := fake(`{"is_error":true,"subtype":"error_max_budget_usd"}`, nil)

	if _, err := c.Propose(context.Background(), ProposeRequest{Checks: []string{"lint"}}); err == nil || !strings.Contains(err.Error(), "error_max_budget_usd") {
		t.Fatalf("err %v", err)
	}
}

func TestJudgeReadsTheScreenshotAgainstTheGoal(t *testing.T) {
	c, got := fake(`{"is_error":false,"structured_output":{"verdict":"The page shows a login form with email and password fields."}}`, nil)

	verdict, err := c.Judge(context.Background(), JudgeRequest{Goal: "add a login form", URL: "http://localhost:5173/", Screenshot: "/cache/shots/a.png"})
	if err != nil {
		t.Fatal(err)
	}

	if verdict != "The page shows a login form with email and password fields." {
		t.Fatalf("verdict %q", verdict)
	}
	argv := strings.Join(got.argv, " ")
	if !strings.Contains(argv, "--tools Read ") || !strings.Contains(argv, "--add-dir /cache/shots") {
		t.Fatalf("argv %s", argv)
	}
	for _, want := range []string{"Goal: add a login form", "URL: http://localhost:5173/", "Screenshot: /cache/shots/a.png"} {
		if !strings.Contains(got.stdin, want) {
			t.Fatalf("prompt missing %q:\n%s", want, got.stdin)
		}
	}
}

func TestJudgeRefusesAnEmptyVerdict(t *testing.T) {
	c, _ := fake(`{"is_error":false,"structured_output":{"verdict":"  "}}`, nil)

	if _, err := c.Judge(context.Background(), JudgeRequest{Goal: "g", Screenshot: "/s.png"}); err == nil {
		t.Fatal("want an error")
	}
}
