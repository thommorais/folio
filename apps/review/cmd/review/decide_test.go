package main

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func (f *fixture) decide(tty bool, input string, args ...string) (int, string, string) {
	f.t.Helper()
	old := stdin
	stdin = strings.NewReader(input)
	defer func() { stdin = old }()
	var stdout, stderr bytes.Buffer
	code := run(append([]string{"--repo", f.dir, "decide"}, args...), &stdout, &stderr, tty)
	return code, stdout.String(), stderr.String()
}

func (f *fixture) events(id string) string {
	f.t.Helper()
	data, err := os.ReadFile(filepath.Join(git(f.t, f.dir, "rev-parse", "--absolute-git-dir"), "folio-review", id+".ndjson"))
	if err != nil {
		f.t.Fatal(err)
	}
	return string(data)
}

func TestDecideRecordsAnOverrideWithTheUserAfterConfirmation(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()

	code, out, errOut := f.decide(true, "accept\n", id, "--outcome", "accept", "--reason", "test is flaky")

	if code != 0 || !strings.Contains(out, "required check apps/web:test is fail") || !strings.Contains(out, "accepted_override") {
		t.Fatalf("exit %d out %q err %q", code, out, errOut)
	}
	if _, s := f.status(id); s.Status != "accepted_override" {
		t.Fatalf("status %+v", s)
	}
	if !strings.Contains(f.events(id), `"by":"`) {
		t.Fatal("the decision does not name the user")
	}
	if got := f.lastReview(); got.ID != id || got.Status != "accepted_override" {
		t.Fatalf("sent %+v", got)
	}
}

func TestDecideWithoutATerminalExitsTwoAndRecordsNothing(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	before := f.events(id)

	code, _, errOut := f.decide(false, "accept\n", id, "--outcome", "accept", "--reason", "r")

	if code != 2 || !strings.Contains(errOut, "terminal") || f.events(id) != before {
		t.Fatalf("exit %d stderr %q", code, errOut)
	}
}

func TestDecideInsideAReviewerAgentExitsTwoAndRecordsNothing(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	before := f.events(id)
	t.Setenv("FOLIO_REVIEW_INNER", "1")

	code, _, errOut := f.decide(true, "accept\n", id, "--outcome", "accept", "--reason", "r")

	if code != 2 || !strings.Contains(errOut, "FOLIO_REVIEW_INNER") || f.events(id) != before {
		t.Fatalf("exit %d stderr %q", code, errOut)
	}
}

func TestDecideWithoutTheConfirmationWordRecordsNothing(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	before := f.events(id)

	code, _, _ := f.decide(true, "yes\n", id, "--outcome", "accept", "--reason", "r")

	if code != 2 || f.events(id) != before {
		t.Fatalf("exit %d", code)
	}
}

func TestDecideOnStaleCodeIsRefused(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	before := f.events(id)
	write(t, f.dir, "a.go", "package a\n\nfunc Later() {}\n")

	code, _, errOut := f.decide(true, "accept\n", id, "--outcome", "accept", "--reason", "r")

	if code != 2 || !strings.Contains(errOut, "changed") || f.events(id) != before {
		t.Fatalf("exit %d stderr %q", code, errOut)
	}
}

func hook(t *testing.T, tool, command string) string {
	t.Helper()
	event, _ := json.Marshal(map[string]any{"tool_name": tool, "tool_input": map[string]string{"command": command}})
	old := stdin
	stdin = bytes.NewReader(event)
	defer func() { stdin = old }()
	var stdout, stderr bytes.Buffer
	if code := run([]string{"hook", "pre-tool-use"}, &stdout, &stderr, false); code != 0 {
		t.Fatalf("exit %d stderr %q", code, stderr.String())
	}
	return stdout.String()
}

func TestTheHookDeniesDecideAndAllowsTheRest(t *testing.T) {
	denied := []string{
		"folio-review decide rv_abc --outcome accept --reason x",
		"cd /repo && folio-review --repo . decide rv_abc",
		`/usr/local/bin/folio-review "decide" rv_abc`,
		`sh -c 'folio-review decide rv_abc'`,
	}
	for _, c := range denied {
		out := hook(t, "Bash", c)
		if !strings.Contains(out, `"permissionDecision":"deny"`) || !strings.Contains(out, "human") {
			t.Fatalf("%q: %q", c, out)
		}
	}
	for _, c := range []string{"folio-review status rv_abc", "folio-review submit rv_abc --as a --file f.json --expected-revision 3", "git commit -m decide"} {
		if out := hook(t, "Bash", c); out != "" {
			t.Fatalf("%q: %q", c, out)
		}
	}
	if out := hook(t, "Read", "folio-review decide rv_abc"); out != "" {
		t.Fatalf("read: %q", out)
	}
}
