package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	events "folio/verify-events"

	"folio/verify/internal/llm"
	"folio/verify/internal/ui"
)

func fixture(t *testing.T, makefile string) string {
	t.Helper()
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "Makefile"), []byte(makefile), 0o644); err != nil {
		t.Fatal(err)
	}
	for _, args := range [][]string{{"init", "-q"}, {"add", "."}, {"commit", "-qm", "init"}} {
		cmd := exec.Command("git", args...)
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GIT_AUTHOR_NAME=t", "GIT_AUTHOR_EMAIL=t@t", "GIT_COMMITTER_NAME=t", "GIT_COMMITTER_EMAIL=t@t", "GIT_CONFIG_GLOBAL=/dev/null")
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("git %v: %v\n%s", args, err, out)
		}
	}
	return dir
}

type result struct {
	Goal     string `json:"goal"`
	Measured struct {
		Checks []struct {
			Name     string `json:"name"`
			Status   string `json:"status"`
			ExitCode *int   `json:"exit_code"`
			Output   string `json:"output"`
		} `json:"checks"`
	} `json:"measured"`
}

func verify(t *testing.T, args ...string) (int, result, string) {
	t.Helper()
	var stdout, stderr bytes.Buffer
	code := run(append(args, "--full"), &stdout, &stderr, false)
	var r result
	if stdout.Len() > 0 {
		if err := json.Unmarshal(stdout.Bytes(), &r); err != nil {
			t.Fatalf("stdout is not JSON: %v\n%s", err, stdout.String())
		}
	}
	return code, r, stderr.String()
}

func TestPassingRepoExitsZero(t *testing.T) {
	dir := fixture(t, "test:\n\t@echo ok\n")
	code, r, _ := verify(t, "--repo", dir, "--goal", "parse a csv", "--scope", "test,lint")

	if code != 0 || r.Goal != "parse a csv" || len(r.Measured.Checks) != 2 {
		t.Fatalf("code %d report %+v", code, r)
	}
	if c := r.Measured.Checks[0]; c.Name != "test" || c.Status != "pass" || *c.ExitCode != 0 || c.Output != "ok" {
		t.Fatalf("test %+v", c)
	}
	if c := r.Measured.Checks[1]; c.Status != "not_configured" || c.ExitCode != nil {
		t.Fatalf("lint %+v", c)
	}
}

func TestFailingCheckExitsOne(t *testing.T) {
	dir := fixture(t, "test:\n\t@echo broken; exit 3\n")
	code, r, _ := verify(t, "--repo", dir, "--scope", "test")
	if code != 1 || r.Measured.Checks[0].Status != "fail" || *r.Measured.Checks[0].ExitCode != 2 {
		t.Fatalf("code %d report %+v", code, r)
	}
}

func TestJSONIsCompactUnlessFull(t *testing.T) {
	dir := fixture(t, "test:\n\t@echo ok\n")
	var stdout, stderr bytes.Buffer

	code := run([]string{"--repo", dir, "--scope", "test,lint", "--no-desktop", "--no-model"}, &stdout, &stderr, false)

	if code != 0 || !strings.HasPrefix(stdout.String(), `{"failed":false,"passed":["test"],"not_configured":["lint"]`) {
		t.Fatalf("code %d stdout %s stderr %s", code, stdout.String(), stderr.String())
	}
}

func TestUsageErrorsExitTwo(t *testing.T) {
	dir := fixture(t, "test:\n\t@true\n")
	cases := map[string][]string{
		`unknown check "format"`:        {"--repo", dir, "--scope", "format"},
		"no such directory":             {"--repo", filepath.Join(dir, "missing")},
		"--format must be json or text": {"--repo", dir, "--format", "yaml"},
	}
	for want, args := range cases {
		code, _, stderr := verify(t, args...)
		if code != 2 || !strings.Contains(stderr, want) {
			t.Fatalf("args %v: code %d stderr %q", args, code, stderr)
		}
	}
}

func TestChangedOnlyNeedsGit(t *testing.T) {
	code, _, stderr := verify(t, "--repo", t.TempDir(), "--changed-only")
	if code != 2 || !strings.Contains(stderr, "--changed-only needs a git repository") {
		t.Fatalf("code %d stderr %q", code, stderr)
	}
}

func TestTextFormat(t *testing.T) {
	dir := fixture(t, "test:\n\t@true\n")
	var stdout, stderr bytes.Buffer
	code := run([]string{"--repo", dir, "--scope", "test", "--format", "text"}, &stdout, &stderr, false)
	if code != 0 || !strings.Contains(stdout.String(), "pass  test  make test  (Makefile)") {
		t.Fatalf("code %d text %q", code, stdout.String())
	}
}

func listen(t *testing.T) (string, net.Listener) {
	t.Helper()
	dir, err := os.MkdirTemp("/tmp", "fv")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	ln, err := net.Listen("unix", filepath.Join(dir, events.SocketName))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { ln.Close() })
	return dir, ln
}

type desktopReport struct {
	Desktop *struct {
		Connected bool   `json:"connected"`
		Reason    string `json:"reason"`
	} `json:"desktop"`
}

func desktopOf(t *testing.T, args ...string) (int, desktopReport) {
	t.Helper()
	var stdout, stderr bytes.Buffer
	code := run(append(args, "--full"), &stdout, &stderr, false)
	var r desktopReport
	if err := json.Unmarshal(stdout.Bytes(), &r); err != nil {
		t.Fatalf("stdout %q stderr %q: %v", stdout.String(), stderr.String(), err)
	}
	return code, r
}

func TestRunStreamsToTheDesktop(t *testing.T) {
	dir, ln := listen(t)
	t.Setenv("FOLIO_DESKTOP_CONFIG_DIR", dir)
	got := make(chan []events.Type, 1)
	go func() {
		conn, err := ln.Accept()
		if err != nil {
			got <- nil
			return
		}
		defer conn.Close()
		dec := events.NewDecoder(conn)
		var types []events.Type
		for {
			e, err := dec.Decode()
			if err != nil {
				got <- types
				return
			}
			types = append(types, e.Type)
		}
	}()

	code, r := desktopOf(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test,lint")
	if code != 0 || r.Desktop == nil || !r.Desktop.Connected {
		t.Fatalf("code %d desktop %+v", code, r.Desktop)
	}
	want := []events.Type{events.RunStarted, events.CheckStarted, events.CheckFinished, events.RunFinished}
	if types := <-got; !slices.Equal(types, want) {
		t.Fatalf("desktop got %v", types)
	}
}

func TestNoDesktopIsReportedNotFailed(t *testing.T) {
	t.Setenv("FOLIO_DESKTOP_CONFIG_DIR", t.TempDir())
	code, r := desktopOf(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test")
	if code != 0 || r.Desktop.Connected || !strings.HasPrefix(r.Desktop.Reason, "no desktop listening at ") {
		t.Fatalf("code %d desktop %+v", code, r.Desktop)
	}

	code, r = desktopOf(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test", "--no-desktop")
	if code != 0 || r.Desktop.Connected || r.Desktop.Reason != "--no-desktop" {
		t.Fatalf("code %d desktop %+v", code, r.Desktop)
	}
}

func TestInvalidOverridesExitTwo(t *testing.T) {
	dir := fixture(t, "test:\n\t@true\n")
	if err := os.WriteFile(filepath.Join(dir, ".verify.yaml"), []byte("checks:\n  format:\n    run: prettier .\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	code, _, stderr := verify(t, "--repo", dir, "--no-desktop")
	if code != 2 || !strings.Contains(stderr, `.verify.yaml: unknown check "format"`) {
		t.Fatalf("code %d stderr %q", code, stderr)
	}
}

func TestOverridesDriveTheRun(t *testing.T) {
	dir := fixture(t, "test:\n\t@exit 1\n")
	if err := os.WriteFile(filepath.Join(dir, ".verify.yaml"), []byte("checks:\n  test:\n    run: echo from-override\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	code, r, _ := verify(t, "--repo", dir, "--scope", "test", "--no-desktop")
	if c := r.Measured.Checks[0]; code != 0 || c.Status != "pass" || c.Output != "from-override" {
		t.Fatalf("code %d check %+v", code, c)
	}
}

type fakeBackend struct {
	err        error
	calls      int
	proposals  []llm.Proposal
	proposeErr error
	asked      [][]string
	judged     []llm.JudgeRequest
	judgeErr   error
}

func (f *fakeBackend) Judge(_ context.Context, req llm.JudgeRequest) (string, error) {
	f.judged = append(f.judged, req)
	return "The page shows the change.", f.judgeErr
}

func (f *fakeBackend) Propose(_ context.Context, req llm.ProposeRequest) ([]llm.Proposal, error) {
	f.asked = append(f.asked, req.Checks)
	return f.proposals, f.proposeErr
}

func (f *fakeBackend) Excerpt(_ context.Context, req llm.ExcerptRequest) (llm.Excerpt, error) {
	f.calls++
	if f.err != nil {
		return llm.Excerpt{}, f.err
	}
	return llm.Excerpt{Summary: "The " + req.Check + " check failed.", Lines: []string{"broken"}}, nil
}

func withBackend(t *testing.T, b llm.Backend) {
	t.Helper()
	previous := newBackend
	newBackend = func(string) llm.Backend { return b }
	t.Cleanup(func() { newBackend = previous })
}

type judged struct {
	Judgment []struct {
		Kind     string   `json:"kind"`
		Check    string   `json:"check"`
		Verdict  string   `json:"verdict"`
		Lines    []string `json:"lines"`
		Evidence string   `json:"evidence"`
	} `json:"judgment"`
	Notes []string `json:"notes"`
}

func judgedRun(t *testing.T, args ...string) (int, judged) {
	t.Helper()
	var stdout, stderr bytes.Buffer
	code := run(append(args, "--full"), &stdout, &stderr, false)
	var r judged
	if err := json.Unmarshal(stdout.Bytes(), &r); err != nil {
		t.Fatalf("stdout %q stderr %q: %v", stdout.String(), stderr.String(), err)
	}
	return code, r
}

func TestFailedChecksGetAnExcerptInJudgment(t *testing.T) {
	backend := &fakeBackend{}
	withBackend(t, backend)
	dir := fixture(t, "test:\n\t@echo broken; exit 1\nlint:\n\t@true\n")
	code, r := judgedRun(t, "--repo", dir, "--scope", "test,lint", "--no-desktop", "--interpret")

	if code != 1 || backend.calls != 1 || len(r.Judgment) != 1 {
		t.Fatalf("code %d calls %d judgment %+v", code, backend.calls, r.Judgment)
	}
	j := r.Judgment[0]
	if j.Kind != "failure" || j.Check != "test" || j.Verdict != "The test check failed." || !slices.Equal(j.Lines, []string{"broken"}) {
		t.Fatalf("judgment %+v", j)
	}
}

func TestPassingRunsAndNoModelSkipTheModel(t *testing.T) {
	backend := &fakeBackend{}
	withBackend(t, backend)
	judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test", "--no-desktop")
	judgedRun(t, "--repo", fixture(t, "test:\n\t@exit 1\n"), "--scope", "test", "--no-desktop", "--no-model")
	if backend.calls != 0 {
		t.Fatalf("model called %d times", backend.calls)
	}
}

func TestFailingRunsDoNotUseAModelByDefault(t *testing.T) {
	backend := &fakeBackend{}
	withBackend(t, backend)
	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@echo broken; exit 1\n"), "--scope", "test", "--no-desktop", "--goal", "repair a check")
	if code != 1 || backend.calls != 0 || len(r.Judgment) != 0 {
		t.Fatalf("code %d calls %d judgment %+v", code, backend.calls, r.Judgment)
	}
}

func TestUIGoalsDoNotEnableModelJudgmentByDefault(t *testing.T) {
	withBrowser(t, fakeBrowser{page: ui.Page{Status: 200}})
	backend := &fakeBackend{}
	withBackend(t, backend)
	code, r := judgedRun(t, "--repo", uiFixture(t), "--scope", "ui", "--no-desktop", "--goal", "add a login form")
	if code != 0 || len(backend.judged) != 0 || len(r.Judgment) != 0 {
		t.Fatalf("code %d calls %d judgment %+v", code, len(backend.judged), r.Judgment)
	}
}

func TestModelFailureIsANoteNotAVerdict(t *testing.T) {
	withBackend(t, &fakeBackend{err: errors.New("claude: not found")})
	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@exit 1\n"), "--scope", "test", "--no-desktop", "--interpret")
	if code != 1 || len(r.Judgment) != 0 || !slices.Contains(r.Notes, "The failure excerpt for test is not available: claude: not found") {
		t.Fatalf("code %d judgment %+v notes %q", code, r.Judgment, r.Notes)
	}
}

var lintFromMakefile = llm.Proposal{Check: "lint", Run: []string{"make", "test"}, Reason: "The Makefile has a test target.", Evidence: []llm.Evidence{{File: "Makefile", Line: 1, Text: "test:"}}}

func TestProposeAsksOnlyForUnconfiguredChecks(t *testing.T) {
	backend := &fakeBackend{proposals: []llm.Proposal{lintFromMakefile}}
	withBackend(t, backend)
	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test,lint,ui", "--no-desktop", "--propose")

	if code != 0 || len(backend.asked) != 1 || !slices.Equal(backend.asked[0], []string{"lint"}) {
		t.Fatalf("code %d asked %v", code, backend.asked)
	}
	if len(r.Judgment) != 1 {
		t.Fatalf("judgment %+v", r.Judgment)
	}
	j := r.Judgment[0]
	if j.Kind != "proposal" || j.Check != "lint" || j.Evidence != "Makefile:1" || !slices.Contains(j.Lines, "    run: [make, test]") {
		t.Fatalf("judgment %+v", j)
	}
}

func TestProposeSkipsTheModelWhenEveryCheckIsConfigured(t *testing.T) {
	backend := &fakeBackend{}
	withBackend(t, backend)
	judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test", "--no-desktop", "--propose")

	if len(backend.asked) != 0 {
		t.Fatalf("asked %v", backend.asked)
	}
}

func TestWithoutProposeAGapGetsANote(t *testing.T) {
	backend := &fakeBackend{}
	withBackend(t, backend)
	_, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test,lint", "--no-desktop")

	if len(backend.asked) != 0 || !slices.Contains(r.Notes, "1 check is not configured: lint. Run folio-verify with --propose to get proposed commands.") {
		t.Fatalf("asked %v notes %q", backend.asked, r.Notes)
	}
}

func TestProposeNeedsTheModel(t *testing.T) {
	for _, flag := range []string{"--propose", "--write-proposals", "--interpret", "--judge-ui"} {
		if code, _, stderr := verify(t, "--repo", fixture(t, "test:\n\t@true\n"), "--no-desktop", "--no-model", flag); code != 2 || !strings.Contains(stderr, "--no-model") {
			t.Fatalf("%s: code %d stderr %q", flag, code, stderr)
		}
	}
}

func TestProposalsAreNotWrittenWithoutTheFlag(t *testing.T) {
	withBackend(t, &fakeBackend{proposals: []llm.Proposal{lintFromMakefile}})
	dir := fixture(t, "test:\n\t@true\n")
	judgedRun(t, "--repo", dir, "--scope", "test,lint", "--no-desktop", "--propose")

	if _, err := os.Stat(filepath.Join(dir, ".verify.yaml")); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf(".verify.yaml: %v", err)
	}
}

func TestWriteProposalsWritesVerifyYaml(t *testing.T) {
	withBackend(t, &fakeBackend{proposals: []llm.Proposal{lintFromMakefile}})
	dir := fixture(t, "test:\n\t@true\n")
	code, r := judgedRun(t, "--repo", dir, "--scope", "test,lint", "--no-desktop", "--write-proposals")

	raw, err := os.ReadFile(filepath.Join(dir, ".verify.yaml"))
	if code != 0 || err != nil || !strings.Contains(string(raw), "run: [make, test]") {
		t.Fatalf("code %d err %v file %q", code, err, raw)
	}
	if !slices.Contains(r.Notes, "Wrote the proposal for lint to .verify.yaml. Run folio-verify again to run it.") {
		t.Fatalf("notes %q", r.Notes)
	}
}

func TestUngroundedProposalsAndModelErrorsAreNotes(t *testing.T) {
	ungrounded := lintFromMakefile
	ungrounded.Evidence = []llm.Evidence{{File: "Makefile", Line: 1, Text: "lint:"}}
	withBackend(t, &fakeBackend{proposals: []llm.Proposal{ungrounded}})
	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test,lint", "--no-desktop", "--propose")
	if code != 0 || len(r.Judgment) != 0 || !slices.Contains(r.Notes, "The lint proposal was dropped: no evidence matches a line in the repository.") {
		t.Fatalf("code %d judgment %+v notes %q", code, r.Judgment, r.Notes)
	}

	withBackend(t, &fakeBackend{proposeErr: errors.New("claude: not found")})
	code, r = judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test,lint", "--no-desktop", "--propose")
	if code != 0 || !slices.Contains(r.Notes, "Proposals are not available: claude: not found") {
		t.Fatalf("code %d notes %q", code, r.Notes)
	}
}

type fakeBrowser struct {
	page ui.Page
	err  error
}

func (f fakeBrowser) Capture(_ context.Context, req ui.CaptureRequest) (ui.Page, error) {
	if f.err != nil {
		return ui.Page{}, f.err
	}
	return f.page, os.WriteFile(req.Screenshot, []byte("png"), 0o644)
}

func withBrowser(t *testing.T, b ui.Browser) string {
	t.Helper()
	cache := t.TempDir()
	previousBrowser, previousCache := newBrowser, cacheDir
	newBrowser = func(string) ui.Browser { return b }
	cacheDir = func() (string, error) { return cache, nil }
	t.Cleanup(func() { newBrowser, cacheDir = previousBrowser, previousCache })
	return cache
}

func uiFixture(t *testing.T) string {
	t.Helper()
	srv := httptest.NewServer(http.HandlerFunc(func(http.ResponseWriter, *http.Request) {}))
	t.Cleanup(srv.Close)
	dir := fixture(t, "test:\n\t@true\n")
	yaml := "ui:\n  dev_server: [\"false\"]\n  url: " + srv.URL + "\n"
	if err := os.WriteFile(filepath.Join(dir, ".verify.yaml"), []byte(yaml), 0o644); err != nil {
		t.Fatal(err)
	}
	return dir
}

func TestUICheckRunsAndTheJudgeReadsTheScreenshot(t *testing.T) {
	cache := withBrowser(t, fakeBrowser{page: ui.Page{Status: 200}})
	backend := &fakeBackend{}
	withBackend(t, backend)

	var stdout, stderr bytes.Buffer
	code := run([]string{"--repo", uiFixture(t), "--scope", "ui", "--no-desktop", "--judge-ui", "--goal", "add a login form", "--full"}, &stdout, &stderr, false)
	var r struct {
		Measured struct {
			Checks []struct {
				Name   string `json:"name"`
				Status string `json:"status"`
				Output string `json:"output"`
			} `json:"checks"`
		} `json:"measured"`
		judged
	}
	if err := json.Unmarshal(stdout.Bytes(), &r); err != nil {
		t.Fatalf("%v: %s %s", err, stdout.String(), stderr.String())
	}

	if code != 0 || r.Measured.Checks[0].Status != "pass" {
		t.Fatalf("code %d checks %+v", code, r.Measured.Checks)
	}
	if len(backend.judged) != 1 || backend.judged[0].Goal != "add a login form" || !strings.HasPrefix(backend.judged[0].Screenshot, filepath.Join(cache, "folio-verify", "screenshots")) {
		t.Fatalf("judged %+v", backend.judged)
	}
	if len(r.Judgment) != 1 || r.Judgment[0].Kind != "ui" || r.Judgment[0].Check != "ui" || r.Judgment[0].Evidence != backend.judged[0].Screenshot {
		t.Fatalf("judgment %+v", r.Judgment)
	}
}

func TestTheUIJudgeNeedsAGoalAndTheModel(t *testing.T) {
	withBrowser(t, fakeBrowser{page: ui.Page{Status: 200}})
	backend := &fakeBackend{}
	withBackend(t, backend)

	judgedRun(t, "--repo", uiFixture(t), "--scope", "ui", "--no-desktop")
	judgedRun(t, "--repo", uiFixture(t), "--scope", "ui", "--no-desktop", "--goal", "g", "--no-model")

	if len(backend.judged) != 0 {
		t.Fatalf("judged %+v", backend.judged)
	}
}

func TestAUIJudgeErrorIsANote(t *testing.T) {
	withBrowser(t, fakeBrowser{page: ui.Page{Status: 200}})
	withBackend(t, &fakeBackend{judgeErr: errors.New("claude: not found")})

	code, r := judgedRun(t, "--repo", uiFixture(t), "--scope", "ui", "--no-desktop", "--judge-ui", "--goal", "g")

	if code != 0 || len(r.Judgment) != 0 || !slices.Contains(r.Notes, "The UI judgment is not available: claude: not found") {
		t.Fatalf("code %d judgment %+v notes %q", code, r.Judgment, r.Notes)
	}
}

func TestASkippedUICheckGetsNoJudgment(t *testing.T) {
	withBrowser(t, fakeBrowser{err: ui.Unavailable{Reason: "node is not installed"}})
	backend := &fakeBackend{}
	withBackend(t, backend)

	code, _ := judgedRun(t, "--repo", uiFixture(t), "--scope", "ui", "--no-desktop", "--judge-ui", "--goal", "g")

	if code != 0 || len(backend.judged) != 0 {
		t.Fatalf("code %d judged %+v", code, backend.judged)
	}
}

type folioCall struct {
	argv  []string
	stdin string
}

func withFolio(t *testing.T, stdout, stderr string, code int) *[]folioCall {
	t.Helper()
	var calls []folioCall
	previous := runFolio
	runFolio = func(_ context.Context, argv []string, stdin string) (string, string, int, error) {
		calls = append(calls, folioCall{argv, stdin})
		return stdout, stderr, code, nil
	}
	t.Cleanup(func() { runFolio = previous })
	return &calls
}

func TestTicketGetsTheRunLog(t *testing.T) {
	calls := withFolio(t, "wl1\n", "", 0)

	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@exit 1\n"), "--scope", "test", "--no-desktop", "--no-model", "--goal", "g", "--ticket", "abc", "--folio-project", "journ/folio/folio")

	if code != 1 || len(*calls) != 1 {
		t.Fatalf("code %d calls %+v", code, *calls)
	}
	c := (*calls)[0]
	if !slices.Equal(c.argv, []string{"folio", "worklog", "write", "-", "--ticket", "abc", "--project", "journ/folio/folio"}) || !strings.Contains(c.stdin, "## folio-verify: 1 check failed") || !strings.Contains(c.stdin, "- Goal: g") {
		t.Fatalf("call %+v", c)
	}
	if !slices.Contains(r.Notes, "Wrote the run log to ticket abc as work log wl1.") {
		t.Fatalf("notes %q", r.Notes)
	}
}

func TestNoTargetMeansNoRunLog(t *testing.T) {
	calls := withFolio(t, "wl1\n", "", 0)

	judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test", "--no-desktop")

	if len(*calls) != 0 {
		t.Fatalf("calls %+v", *calls)
	}
}

func TestAFolioFailureIsANoteNotAVerdict(t *testing.T) {
	withFolio(t, "", "folio: dial tcp: connection refused", 1)

	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@true\n"), "--scope", "test", "--no-desktop", "--plan", "p1")

	if code != 0 || !slices.Contains(r.Notes, "folio is not available, so the run log was not written: folio: dial tcp: connection refused") {
		t.Fatalf("code %d notes %q", code, r.Notes)
	}
}

func TestRunLogFlagsAreChecked(t *testing.T) {
	withFolio(t, "", "", 0)
	for _, args := range [][]string{
		{"--ticket", "a", "--plan", "b"},
		{"--folio-project", "journ/folio/folio"},
	} {
		code, _, stderr := verify(t, append([]string{"--repo", fixture(t, "test:\n\t@true\n"), "--no-desktop"}, args...)...)
		if code != 2 || stderr == "" {
			t.Fatalf("%v: code %d stderr %q", args, code, stderr)
		}
	}
}

func repoFixture(t *testing.T, files map[string]string, change ...string) string {
	t.Helper()
	dir := t.TempDir()
	write := func(name, body string) {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	for name, body := range files {
		write(name, body)
	}
	for _, args := range [][]string{{"init", "-q"}, {"add", "."}, {"commit", "-qm", "init"}} {
		cmd := exec.Command("git", args...)
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GIT_AUTHOR_NAME=t", "GIT_AUTHOR_EMAIL=t@t", "GIT_COMMITTER_NAME=t", "GIT_COMMITTER_EMAIL=t@t", "GIT_CONFIG_GLOBAL=/dev/null")
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("git %v: %v\n%s", args, err, out)
		}
	}
	for _, name := range change {
		write(name, "changed")
	}
	return dir
}

func workspaceRepo(t *testing.T, bTest string, change ...string) string {
	return repoFixture(t, map[string]string{
		"package.json":        `{"name":"root","workspaces":["pkgs/*"]}`,
		"Makefile":            "lint:\n\t@true\n",
		"pkgs/a/package.json": `{"name":"a"}`,
		"pkgs/a/Makefile":     "test:\n\t@true\n",
		"pkgs/a/src.txt":      "a",
		"pkgs/b/package.json": `{"name":"b","dependencies":{"a":"workspace:*"}}`,
		"pkgs/b/Makefile":     "test:\n\t" + bTest + "\n",
		"pkgs/c/package.json": `{"name":"c"}`,
		"pkgs/c/Makefile":     "test:\n\t@true\n",
	}, change...)
}

type packaged struct {
	Measured struct {
		Checks []struct {
			Name    string `json:"name"`
			Package string `json:"package"`
			Status  string `json:"status"`
		} `json:"checks"`
	} `json:"measured"`
	Judgment []struct {
		Check   string `json:"check"`
		Package string `json:"package"`
	} `json:"judgment"`
	Notes []string `json:"notes"`
}

func packagedRun(t *testing.T, args ...string) (int, packaged) {
	t.Helper()
	var stdout, stderr bytes.Buffer
	code := run(append(args, "--full"), &stdout, &stderr, false)
	var r packaged
	if err := json.Unmarshal(stdout.Bytes(), &r); err != nil {
		t.Fatalf("stdout %q stderr %q: %v", stdout.String(), stderr.String(), err)
	}
	return code, r
}

func ran(r packaged) []string {
	var out []string
	for _, c := range r.Measured.Checks {
		if c.Status == "pass" || c.Status == "fail" {
			out = append(out, c.Package+":"+c.Name)
		}
	}
	return out
}

func TestAWorkspaceRootChecksTouchedPackagesAndTheirDependents(t *testing.T) {
	dir := workspaceRepo(t, "@true", "pkgs/a/src.txt")

	code, r := packagedRun(t, "--repo", dir, "--scope", "lint,test", "--no-desktop", "--no-model")

	if code != 0 || !slices.Equal(ran(r), []string{":lint", "pkgs/a:test", "pkgs/b:test"}) {
		t.Fatalf("code %d ran %q checks %+v", code, ran(r), r.Measured.Checks)
	}
}

func TestAFailingDependentFailsTheRunAndItsExcerptNamesThePackage(t *testing.T) {
	withBackend(t, &fakeBackend{})
	dir := workspaceRepo(t, "@exit 1", "pkgs/a/src.txt")

	code, r := packagedRun(t, "--repo", dir, "--scope", "test", "--no-desktop", "--interpret")

	if code != 1 || len(r.Judgment) != 1 || r.Judgment[0].Package != "pkgs/b" {
		t.Fatalf("code %d judgment %+v", code, r.Judgment)
	}
}

func TestAWorkspaceRootWithNoPackageChangesChecksOnlyTheRoot(t *testing.T) {
	dir := workspaceRepo(t, "@true", "README.md")

	_, r := packagedRun(t, "--repo", dir, "--scope", "lint,test", "--no-desktop", "--no-model")

	for _, c := range r.Measured.Checks {
		if c.Package != "" {
			t.Fatalf("checks %+v", r.Measured.Checks)
		}
	}
}

func testFileRepo(t *testing.T) string {
	return repoFixture(t, map[string]string{
		"package.json":         `{"name":"root","workspaces":["pkgs/*"]}`,
		"Makefile":             "lint:\n\t@true\ntest:\n\t@true\n",
		"pkgs/a/package.json":  `{"name":"a"}`,
		"pkgs/a/.verify.yaml":  "checks:\n  test:\n    run: [echo]\n    paths: true\n",
		"pkgs/a/src/x.test.ts": "",
		"pkgs/b/package.json":  `{"name":"b","dependencies":{"a":"workspace:*"}}`,
		"pkgs/b/Makefile":      "test:\n\t@true\n",
		"pkgs/b/y.test.ts":     "",
	}, "pkgs/a/src/x.test.ts")
}

func TestOneTestFileRunsOnlyThatFileInItsPackage(t *testing.T) {
	dir := testFileRepo(t)
	var stdout, stderr bytes.Buffer

	code := run([]string{"--repo", dir, "--test", filepath.Join(dir, "pkgs/a/src/x.test.ts"), "--no-desktop", "--no-model", "--full"}, &stdout, &stderr, false)

	var r struct {
		Measured struct {
			Checks []struct {
				Name    string `json:"name"`
				Package string `json:"package"`
				Status  string `json:"status"`
				Output  string `json:"output"`
				Scope   string `json:"scope"`
			} `json:"checks"`
		} `json:"measured"`
	}
	if err := json.Unmarshal(stdout.Bytes(), &r); err != nil {
		t.Fatalf("stdout %q stderr %q: %v", stdout.String(), stderr.String(), err)
	}
	if code != 0 || len(r.Measured.Checks) != 1 {
		t.Fatalf("code %d checks %+v", code, r.Measured.Checks)
	}
	if c := r.Measured.Checks[0]; c.Name != "test" || c.Package != "pkgs/a" || c.Status != "pass" || c.Output != "src/x.test.ts" || c.Scope != "file" {
		t.Fatalf("check %+v", c)
	}
}

func TestTestFlagErrorsExitTwo(t *testing.T) {
	dir := testFileRepo(t)
	file := filepath.Join(dir, "pkgs/a/src/x.test.ts")
	cases := map[string][]string{
		"--test runs only the test check": {"--test", file, "--scope", "lint"},
		"--test and --skip":               {"--test", file, "--skip", "lint"},
		"--test and --changed-only":       {"--test", file, "--changed-only"},
		"no such file":                    {"--test", filepath.Join(dir, "missing.test.ts")},
		"outside the repo":                {"--test", filepath.Join(t.TempDir())},
		"pkgs/b: the test command":        {"--test", filepath.Join(dir, "pkgs/b/y.test.ts")},
	}
	for want, args := range cases {
		code, _, stderr := verify(t, append([]string{"--repo", dir, "--no-desktop", "--no-model"}, args...)...)
		if code != 2 || !strings.Contains(stderr, want) {
			t.Errorf("%v: code %d stderr %q, want %q", args, code, stderr, want)
		}
	}
}

func TestGapsAreGroupedByCheck(t *testing.T) {
	dir := workspaceRepo(t, "@true", "pkgs/a/src.txt")

	_, r := packagedRun(t, "--repo", dir, "--scope", "lint,test,security", "--no-desktop", "--no-model")

	want := "6 checks are not configured: lint (pkgs/a, pkgs/b), security (., pkgs/a, pkgs/b), test (.). Run folio-verify with --propose to get proposed commands."
	if !slices.Contains(r.Notes, want) {
		t.Fatalf("notes %q", r.Notes)
	}
}

func TestTextGroupsChecksByPackage(t *testing.T) {
	dir := workspaceRepo(t, "@true", "pkgs/a/src.txt")
	var stdout, stderr bytes.Buffer

	run([]string{"--repo", dir, "--scope", "test", "--no-desktop", "--no-model", "--format", "text"}, &stdout, &stderr, false)

	for _, want := range []string{"\npkgs/a\n", "\npkgs/b\n"} {
		if !strings.Contains(stdout.String(), want) {
			t.Fatalf("missing %q:\n%s", want, stdout.String())
		}
	}
}

func TestPluginInstallWritesThePluginAndRegistersIt(t *testing.T) {
	home, config := t.TempDir(), t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv("XDG_CONFIG_HOME", filepath.Join(home, ".config"))
	t.Setenv("CLAUDE_CONFIG_DIR", config)

	for range 2 {
		var stdout, stderr bytes.Buffer
		if code := run([]string{"plugin", "install"}, &stdout, &stderr, false); code != 0 {
			t.Fatalf("code %d stderr %q", code, stderr.String())
		}
	}

	userConfig, _ := os.UserConfigDir()
	dest := filepath.Join(userConfig, "folio-verify", "plugin")
	for _, name := range []string{".claude-plugin/plugin.json", "hooks/hooks.json", "hooks/reminder.sh", "skills/folio-verify/SKILL.md"} {
		if _, err := os.Stat(filepath.Join(dest, name)); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
	}
	raw, _ := os.ReadFile(filepath.Join(config, "settings.json"))
	var settings struct {
		Env map[string]string `json:"env"`
	}
	if err := json.Unmarshal(raw, &settings); err != nil || settings.Env["CLAUDE_CODE_PLUGIN_DIRS"] != dest {
		t.Fatalf("settings %s: %v", raw, err)
	}
}

func hook(t *testing.T, input string) (int, string) {
	t.Helper()
	old := stdin
	stdin = strings.NewReader(input)
	t.Cleanup(func() { stdin = old })
	var stdout, stderr bytes.Buffer
	code := run([]string{"hook", "pre-tool-use"}, &stdout, &stderr, false)
	return code, stdout.String()
}

func TestTheHookDeniesACheckCommand(t *testing.T) {
	t.Setenv("FOLIO_VERIFY_INNER", "")
	code, out := hook(t, `{"tool_name":"Bash","tool_input":{"command":"pnpm test"}}`)

	var decision struct {
		HookSpecificOutput struct {
			HookEventName            string `json:"hookEventName"`
			PermissionDecision       string `json:"permissionDecision"`
			PermissionDecisionReason string `json:"permissionDecisionReason"`
		} `json:"hookSpecificOutput"`
	}
	if err := json.Unmarshal([]byte(out), &decision); err != nil {
		t.Fatalf("stdout %q: %v", out, err)
	}
	h := decision.HookSpecificOutput
	if code != 0 || h.HookEventName != "PreToolUse" || h.PermissionDecision != "deny" || !strings.Contains(h.PermissionDecisionReason, "folio-verify") {
		t.Fatalf("code %d decision %+v", code, h)
	}
}

func TestTheHookStaysQuiet(t *testing.T) {
	t.Setenv("FOLIO_VERIFY_INNER", "")
	for _, input := range []string{
		`{"tool_name":"Bash","tool_input":{"command":"pnpm install"}}`,
		`{"tool_name":"Read","tool_input":{"file_path":"go test"}}`,
		`not json`,
	} {
		if code, out := hook(t, input); code != 0 || out != "" {
			t.Errorf("%s: code %d stdout %q", input, code, out)
		}
	}
}

func TestTheHookAllowsEverythingInsideAVerifyRun(t *testing.T) {
	t.Setenv("FOLIO_VERIFY_INNER", "1")
	if code, out := hook(t, `{"tool_name":"Bash","tool_input":{"command":"go test ./..."}}`); code != 0 || out != "" {
		t.Fatalf("code %d stdout %q", code, out)
	}
}

func TestTheHookRecognizesNxAndNodeFromEitherAgent(t *testing.T) {
	t.Setenv("FOLIO_VERIFY_INNER", "")
	for _, input := range []string{
		`{"tool_name":"Bash","tool_input":{"command":"pnpm nx run-many -t build test:run -p web"}}`,
		`{"hook_event_name":"PreToolUse","session_id":"codex","tool_name":"Bash","tool_input":{"command":"node --test"}}`,
	} {
		code, out := hook(t, input)
		var decision struct {
			HookSpecificOutput struct {
				PermissionDecision string `json:"permissionDecision"`
			} `json:"hookSpecificOutput"`
		}
		if err := json.Unmarshal([]byte(out), &decision); err != nil || code != 0 || decision.HookSpecificOutput.PermissionDecision != "deny" {
			t.Fatalf("code %d output %q error %v", code, out, err)
		}
	}
}

func TestMain(m *testing.M) {
	runFolio = func(context.Context, []string, string) (string, string, int, error) {
		panic("a test reached the real folio CLI")
	}
	newBrowser = func(string) ui.Browser { return fakeBrowser{err: ui.Unavailable{Reason: "no browser in tests"}} }
	newBackend = func(string) llm.Backend { return &fakeBackend{err: errors.New("no model in tests")} }
	os.Exit(m.Run())
}
