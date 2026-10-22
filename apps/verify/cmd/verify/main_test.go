package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	events "folio/verify-events"

	"folio/verify/internal/llm"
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
	code := run(args, &stdout, &stderr, false)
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
	code := run(args, &stdout, &stderr, false)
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
	err   error
	calls int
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
		Kind    string   `json:"kind"`
		Check   string   `json:"check"`
		Verdict string   `json:"verdict"`
		Lines   []string `json:"lines"`
	} `json:"judgment"`
	Notes []string `json:"notes"`
}

func judgedRun(t *testing.T, args ...string) (int, judged) {
	t.Helper()
	var stdout, stderr bytes.Buffer
	code := run(args, &stdout, &stderr, false)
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
	code, r := judgedRun(t, "--repo", dir, "--scope", "test,lint", "--no-desktop")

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

func TestModelFailureIsANoteNotAVerdict(t *testing.T) {
	withBackend(t, &fakeBackend{err: errors.New("claude: not found")})
	code, r := judgedRun(t, "--repo", fixture(t, "test:\n\t@exit 1\n"), "--scope", "test", "--no-desktop")
	if code != 1 || len(r.Judgment) != 0 || !slices.Contains(r.Notes, "The failure excerpt for test is not available: claude: not found") {
		t.Fatalf("code %d judgment %+v notes %q", code, r.Judgment, r.Notes)
	}
}

func TestMain(m *testing.M) {
	newBackend = func(string) llm.Backend { return &fakeBackend{err: errors.New("no model in tests")} }
	os.Exit(m.Run())
}
