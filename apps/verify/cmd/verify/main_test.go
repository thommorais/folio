package main

import (
	"bytes"
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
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
