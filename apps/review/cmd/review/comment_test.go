package main

import (
	"encoding/json"
	"os"
	"strings"
	"testing"
)

func (f *fixture) editor(edit func(buffer string) string) *string {
	f.t.Helper()
	var seen string
	old := editFile
	editFile = func(path string) error {
		data, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		seen = string(data)
		return os.WriteFile(path, []byte(edit(seen)), 0o600)
	}
	f.t.Cleanup(func() { editFile = old })
	return &seen
}

func commentUnder(line, text string) func(string) string {
	return func(buffer string) string {
		return strings.Replace(buffer, line+"\n", line+"\n> "+text+"\n", 1)
	}
}

func TestDecideWithCommentsRejectsWithEveryComment(t *testing.T) {
	f := setup(t, report, 1, nil)
	write(t, f.dir, "b.go", "package b\n")
	id := f.start()
	seen := f.editor(func(buffer string) string {
		return commentUnder("+package b", "Name the package for what it does.")(commentUnder("+func A() {}", "Add a test.")(buffer))
	})

	code, out, errOut := f.decide(true, "reject\n", id, "--outcome", "reject", "--comment")

	if code != 0 || !strings.Contains(out, "2 line comments") || !strings.Contains(out, "rejected") {
		t.Fatalf("exit %d out %q err %q", code, out, errOut)
	}
	if !strings.Contains(*seen, "## a.go") || !strings.Contains(*seen, "## b.go\n@@ -0,0 +1,1 @@\n+package b\n") {
		t.Fatalf("the editor did not show the diff and the untracked file:\n%s", *seen)
	}
	if _, s := f.status(id); s.Status != "rejected" || !contains(s.Reasons, "2 line comments") {
		t.Fatalf("status %+v", s)
	}
}

func TestCommentsListsTheCommentsOfTheRejectionAtOnce(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	f.editor(commentUnder("+func A() {}", "Add a test.\n> And a doc comment."))
	if code, out, errOut := f.decide(true, "reject\n", id, "--outcome", "reject", "--comment", "--reason", "not done"); code != 0 {
		t.Fatalf("exit %d out %q err %q", code, out, errOut)
	}

	code, out, _ := f.run("comments", id)

	want := "not done\n\na.go:3\n  + func A() {}\n  Add a test.\n  And a doc comment.\n"
	if code != 0 || !strings.Contains(out, want) {
		t.Fatalf("exit %d out %q", code, out)
	}

	code, out, _ = f.run("comments", id, "--format", "json")
	var rows struct {
		Reason   string `json:"reason"`
		Comments []struct {
			File string `json:"file"`
			Line int    `json:"line"`
			Text string `json:"text"`
		} `json:"comments"`
	}
	if err := json.Unmarshal([]byte(out), &rows); err != nil || code != 0 {
		t.Fatalf("exit %d out %q: %v", code, out, err)
	}
	if rows.Reason != "not done" || len(rows.Comments) != 1 || rows.Comments[0].File != "a.go" || rows.Comments[0].Line != 3 {
		t.Fatalf("rows %+v", rows)
	}
}

func TestCommentsSaysWhenThereAreNone(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()

	code, out, _ := f.run("comments", id)

	if code != 0 || out != "no line comments on "+id+"\n" {
		t.Fatalf("exit %d out %q", code, out)
	}
}

func TestDecideWithCommentsOnlyRejects(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	seen := f.editor(func(buffer string) string { return buffer })
	before := f.events(id)

	code, _, errOut := f.decide(true, "accept\n", id, "--outcome", "accept", "--reason", "r", "--comment")

	if code != 2 || !strings.Contains(errOut, "--outcome reject") || *seen != "" || f.events(id) != before {
		t.Fatalf("exit %d stderr %q", code, errOut)
	}
}

func TestDecideWithNoCommentWrittenRecordsNothing(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	f.editor(func(buffer string) string { return buffer })
	before := f.events(id)

	code, _, errOut := f.decide(true, "reject\n", id, "--outcome", "reject", "--comment")

	if code != 2 || !strings.Contains(errOut, "no line comment") || f.events(id) != before {
		t.Fatalf("exit %d stderr %q", code, errOut)
	}
}
