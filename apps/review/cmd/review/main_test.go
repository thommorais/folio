package main

import (
	"bytes"
	"context"
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	events "folio/verify-events"
)

const report = `{"failed":true,"passed":["apps/web:lint"],"failures":[{"name":"test","package":"apps/web","status":"fail"}],"not_configured":["security"],"skipped":[{"name":"ui","reason":"no page"}]}`

func git(t *testing.T, dir string, args ...string) string {
	t.Helper()
	cmd := exec.Command("git", args...)
	cmd.Dir = dir
	cmd.Env = append(os.Environ(),
		"GIT_AUTHOR_NAME=t", "GIT_AUTHOR_EMAIL=t@example.com",
		"GIT_COMMITTER_NAME=t", "GIT_COMMITTER_EMAIL=t@example.com",
		"GIT_CONFIG_GLOBAL=/dev/null", "GIT_CONFIG_SYSTEM=/dev/null",
	)
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("git %v: %v\n%s", args, err, out)
	}
	return strings.TrimSpace(string(out))
}

func write(t *testing.T, dir, name, body string) {
	t.Helper()
	if err := os.WriteFile(filepath.Join(dir, name), []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
}

type fixture struct {
	t    *testing.T
	dir  string
	runs int
	sent []events.Event
}

func setup(t *testing.T, verifyOut string, verifyCode int, during func(dir string)) *fixture {
	t.Helper()
	f := &fixture{t: t, dir: t.TempDir()}
	git(t, f.dir, "init", "-q", "-b", "main")
	write(t, f.dir, "a.go", "package a\n")
	git(t, f.dir, "add", ".")
	git(t, f.dir, "commit", "-q", "-m", "base")
	write(t, f.dir, "a.go", "package a\n\nfunc A() {}\n")

	ids := 0
	oldVerify, oldID, oldNotify := runVerify, newID, notify
	notify = func(e events.Event) { f.sent = append(f.sent, e) }
	runVerify = func(_ context.Context, dir string, goal string) ([]byte, int, error) {
		f.runs++
		if during != nil {
			during(dir)
		}
		return []byte(verifyOut), verifyCode, nil
	}
	newID = func() string { ids++; return "rv_test" + strings.Repeat("x", ids) }
	t.Cleanup(func() { runVerify, newID, notify = oldVerify, oldID, oldNotify })
	return f
}

func (f *fixture) run(args ...string) (int, string, string) {
	f.t.Helper()
	var stdout, stderr bytes.Buffer
	code := run(append([]string{"--repo", f.dir}, args...), &stdout, &stderr, false)
	return code, stdout.String(), stderr.String()
}

func (f *fixture) start() string {
	f.t.Helper()
	code, out, errOut := f.run("start", "--base", "main")
	if code != 0 {
		f.t.Fatalf("start exit %d: %s%s", code, out, errOut)
	}
	id, _, _ := strings.Cut(out, "\n")
	return id
}

func (f *fixture) file(name, body string) string {
	path := filepath.Join(f.t.TempDir(), name)
	write(f.t, filepath.Dir(path), name, body)
	return path
}

type statusJSON struct {
	ID            string   `json:"id"`
	Status        string   `json:"status"`
	Revision      int      `json:"revision"`
	Snapshot      string   `json:"snapshot"`
	Reasons       []string `json:"reasons"`
	NotConfigured []string `json:"not_configured"`
	Excluded      []string `json:"excluded"`
	Notes         []string `json:"notes"`
}

func (f *fixture) status(id string) (int, statusJSON) {
	f.t.Helper()
	code, out, errOut := f.run("status", id, "--format", "json")
	var s statusJSON
	if err := json.Unmarshal([]byte(out), &s); err != nil {
		f.t.Fatalf("status is not JSON: %v\n%s%s", err, out, errOut)
	}
	return code, s
}

func contains(list []string, part string) bool {
	for _, s := range list {
		if strings.Contains(s, part) {
			return true
		}
	}
	return false
}

func TestStartRecordsTheSnapshotAndRequiresOnlyChecksThatRan(t *testing.T) {
	f := setup(t, report, 1, nil)
	write(t, f.dir, ".env", "TOKEN=x\n")

	id := f.start()

	code, s := f.status(id)
	if code != 1 || s.Status != "incomplete" || s.Revision != 3 || !strings.HasPrefix(s.Snapshot, "snap_") {
		t.Fatalf("exit %d status %+v", code, s)
	}
	if !contains(s.Reasons, "required check apps/web:test is fail") || contains(s.Reasons, "security") {
		t.Fatalf("reasons %v", s.Reasons)
	}
	if len(s.NotConfigured) != 1 || s.NotConfigured[0] != "security" || len(s.Excluded) != 1 || s.Excluded[0] != ".env" {
		t.Fatalf("not configured %v excluded %v", s.NotConfigured, s.Excluded)
	}
	if !contains(s.Notes, "can write to the review file") {
		t.Fatalf("notes %v", s.Notes)
	}
}

func TestStartKeepsTheVerifyReportAsEvidence(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()

	common := git(t, f.dir, "rev-parse", "--absolute-git-dir")
	data, err := os.ReadFile(filepath.Join(common, "folio-review", id+".ndjson"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), `"kind":"verify_run"`) {
		t.Fatalf("events %s", data)
	}
	matches, _ := filepath.Glob(filepath.Join(common, "folio-review", id, "verify-snap_*.json"))
	if len(matches) != 1 {
		t.Fatalf("reports %v", matches)
	}
}

func TestStartRefusesWhenTheCodeChangesDuringVerification(t *testing.T) {
	f := setup(t, report, 1, func(dir string) { write(t, dir, "a.go", "package a\n\nfunc Later() {}\n") })

	code, _, errOut := f.run("start", "--base", "main")

	common := git(t, f.dir, "rev-parse", "--absolute-git-dir")
	reviews, _ := filepath.Glob(filepath.Join(common, "folio-review", "*.ndjson"))
	if code != 2 || !strings.Contains(errOut, "changed while folio-verify ran") || len(reviews) != 0 {
		t.Fatalf("exit %d stderr %q reviews %v", code, errOut, reviews)
	}
}

func TestStartFailsWhenFolioVerifyCannotRun(t *testing.T) {
	f := setup(t, "", 2, nil)

	code, _, errOut := f.run("start", "--base", "main")

	if code != 2 || !strings.Contains(errOut, "folio-verify") {
		t.Fatalf("exit %d stderr %q", code, errOut)
	}
}

const finding = `{"action":"finding_submitted","payload":{"id":"f1","snapshot":"%s","category":"correctness","severity":"high","claim":"c","trigger":"t","impact":"i","location":{"file":"a.go","line":3}}}`

func TestSubmitAppendsAFindingThatStatusAndFindingsShow(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	_, s := f.status(id)

	code, out, errOut := f.run("submit", id, "--as", "a", "--file", f.file("f.json", strings.Replace(finding, "%s", s.Snapshot, 1)), "--expected-revision", "3")

	if code != 0 || !strings.HasPrefix(out, "4\n") {
		t.Fatalf("exit %d out %q err %q", code, out, errOut)
	}
	if _, s = f.status(id); !contains(s.Reasons, "finding f1 is open") {
		t.Fatalf("reasons %v", s.Reasons)
	}
	code, out, _ = f.run("findings", id)
	if code != 0 || !strings.Contains(out, "f1") || !strings.Contains(out, "a.go:3") || !strings.Contains(out, "open") {
		t.Fatalf("exit %d findings %q", code, out)
	}
}

func TestSubmitTwiceWithTheSameContentAppendsOnce(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	_, s := f.status(id)
	path := f.file("f.json", strings.Replace(finding, "%s", s.Snapshot, 1))

	f.run("submit", id, "--as", "a", "--file", path, "--expected-revision", "3")
	code, out, _ := f.run("submit", id, "--as", "a", "--file", path, "--expected-revision", "3")

	if _, s = f.status(id); code != 0 || !strings.HasPrefix(out, "4\n") || s.Revision != 4 {
		t.Fatalf("exit %d out %q revision %d", code, out, s.Revision)
	}
}

func TestSubmitWithAStaleRevisionExitsTwoAndChangesNothing(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	_, s := f.status(id)

	code, _, errOut := f.run("submit", id, "--as", "a", "--file", f.file("f.json", strings.Replace(finding, "%s", s.Snapshot, 1)), "--expected-revision", "2")

	if _, after := f.status(id); code != 2 || !strings.Contains(errOut, "revision 3") || after.Revision != 3 {
		t.Fatalf("exit %d stderr %q revision %d", code, errOut, after.Revision)
	}
}

func TestSubmitRefusesADecisionAndABrokenRule(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	_, s := f.status(id)
	decision := `{"action":"decision_recorded","payload":{"snapshot":"` + s.Snapshot + `","outcome":"accept"}}`
	signoff := `{"action":"agent_signed_off","payload":{"snapshot":"snap_old"}}`

	for _, body := range []string{decision, signoff} {
		code, _, errOut := f.run("submit", id, "--as", "b", "--file", f.file("e.json", body), "--expected-revision", "3")
		if code != 2 || errOut == "" {
			t.Fatalf("%s: exit %d", body, code)
		}
	}
}

func TestStatusIsStaleAfterACodeChange(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()

	write(t, f.dir, "a.go", "package a\n\nfunc B() {}\n")

	if code, s := f.status(id); code != 1 || s.Status != "stale" {
		t.Fatalf("exit %d status %+v", code, s)
	}
}

func TestAnUnknownOrInvalidReviewIDExitsTwo(t *testing.T) {
	f := setup(t, report, 1, nil)

	for _, id := range []string{"rv_missing", "../../etc/passwd"} {
		if code, _, _ := f.run("status", id); code != 2 {
			t.Fatalf("%s: exit %d", id, code)
		}
	}
}

func (f *fixture) lastReview() events.Review {
	f.t.Helper()
	if len(f.sent) == 0 {
		f.t.Fatal("nothing was sent to the desktop")
	}
	e := f.sent[len(f.sent)-1]
	if e.Type != events.ReviewChanged || e.Review == nil {
		f.t.Fatalf("last event %+v", e)
	}
	return *e.Review
}

func TestStartTellsTheDesktopAboutTheReview(t *testing.T) {
	f := setup(t, report, 1, nil)

	code, out, errOut := f.run("start", "--base", "main", "--goal", "gate the release")
	if code != 0 {
		t.Fatalf("exit %d: %s%s", code, out, errOut)
	}
	id, _, _ := strings.Cut(out, "\n")

	top := git(t, f.dir, "rev-parse", "--show-toplevel")
	want := events.Review{ID: id, Repo: top, Dir: top, Goal: "gate the release", Status: "incomplete"}
	if got := f.lastReview(); got != want {
		t.Fatalf("sent %+v, want %+v", got, want)
	}
	if len(f.sent) != 1 {
		t.Fatalf("sent %d events", len(f.sent))
	}
}

func TestSubmitTellsTheDesktopAndNamesTheRemote(t *testing.T) {
	f := setup(t, report, 1, nil)
	git(t, f.dir, "remote", "add", "origin", "git@github.com:thom/folio.git")
	id := f.start()
	_, s := f.status(id)
	f.sent = nil

	f.run("submit", id, "--as", "a", "--file", f.file("f.json", strings.Replace(finding, "%s", s.Snapshot, 1)), "--expected-revision", "3")

	if got := f.lastReview(); got.ID != id || got.Repo != "git@github.com:thom/folio.git" || got.Status != "incomplete" {
		t.Fatalf("sent %+v", got)
	}
}

func TestARefusedSubmitSendsNothing(t *testing.T) {
	f := setup(t, report, 1, nil)
	id := f.start()
	_, s := f.status(id)
	f.sent = nil

	f.run("submit", id, "--as", "a", "--file", f.file("f.json", strings.Replace(finding, "%s", s.Snapshot, 1)), "--expected-revision", "2")

	if len(f.sent) != 0 {
		t.Fatalf("sent %+v", f.sent)
	}
}
