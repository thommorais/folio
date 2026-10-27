package folio

import (
	"context"
	"errors"
	"os/exec"
	"slices"
	"strings"
	"testing"

	"folio/verify/internal/report"
)

type call struct {
	argv  []string
	stdin string
}

func fake(stdout, stderr string, code int, err error) (Runner, *call) {
	got := &call{}
	return func(_ context.Context, argv []string, stdin string) (string, string, int, error) {
		got.argv, got.stdin = argv, stdin
		return stdout, stderr, code, err
	}, got
}

func TestLogWritesAWorklogOnTheTicket(t *testing.T) {
	run, got := fake("wl123\n", "", 0, nil)

	note := Log(context.Background(), Target{Ticket: "abc", Project: "journ/folio/folio"}, "body", run)

	if !slices.Equal(got.argv, []string{"folio", "worklog", "write", "-", "--ticket", "abc", "--project", "journ/folio/folio"}) || got.stdin != "body" {
		t.Fatalf("call %+v", got)
	}
	if note != "Wrote the run log to ticket abc as work log wl123." {
		t.Fatalf("note %q", note)
	}
}

func TestLogWritesOnThePlanWithoutAProject(t *testing.T) {
	run, got := fake("wl9\n", "", 0, nil)

	note := Log(context.Background(), Target{Plan: "p1"}, "body", run)

	if !slices.Equal(got.argv, []string{"folio", "worklog", "write", "-", "--plan", "p1"}) || note != "Wrote the run log to plan p1 as work log wl9." {
		t.Fatalf("call %+v note %q", got, note)
	}
}

func TestLogSaysWhyNothingWasWritten(t *testing.T) {
	cases := map[string]struct {
		stderr string
		code   int
		err    error
		want   string
	}{
		"not installed": {err: exec.ErrNotFound, want: "folio is not installed, so the run log was not written."},
		"no login":      {stderr: "folio: not logged in", code: 2, want: "folio needs a login, so the run log was not written. Run folio login."},
		"not found":     {stderr: "folio: 404", code: 3, want: "folio did not find ticket abc, so the run log was not written."},
		"invalid":       {stderr: "folio: body is too long", code: 4, want: "folio refused the run log as invalid. This is a folio-verify bug: folio: body is too long"},
		"unavailable":   {stderr: "folio: dial tcp: connection refused", code: 1, want: "folio is not available, so the run log was not written: folio: dial tcp: connection refused"},
		"other error":   {err: errors.New("signal: killed"), code: -1, want: "folio is not available, so the run log was not written: signal: killed"},
	}
	for name, c := range cases {
		t.Run(name, func(t *testing.T) {
			run, _ := fake("", c.stderr, c.code, c.err)

			if note := Log(context.Background(), Target{Ticket: "abc"}, "body", run); note != c.want {
				t.Fatalf("note %q", note)
			}
		})
	}
}

func code(n int) *int { return &n }

func TestBodySummarisesTheRun(t *testing.T) {
	r := report.Report{
		Repo: "git@github.com:thom/folio.git", Path: "apps/web", Goal: "add login",
		Measured: report.Measured{Checks: []report.Check{
			{Name: "lint", Status: report.Pass, Command: "pnpm lint", Source: "package.json", ExitCode: code(0), DurationMS: 1200},
			{Name: "test", Status: report.Fail, Command: "pnpm test", Source: "package.json", ExitCode: code(1), DurationMS: 340},
			{Name: "security", Status: report.NotConfigured},
			{Name: "ui", Status: report.Skipped, Reason: "node is not installed"},
		}},
		Judgment: []report.Judgment{
			{Kind: "failure", Check: "test", Verdict: "One test fails."},
			{Kind: "ui", Check: "ui", Verdict: "The form shows.", Evidence: "/cache/a.png"},
		},
	}

	body := Body(r)

	for _, want := range []string{
		"## folio-verify: 1 check failed",
		"- Goal: add login",
		"- Repo: `git@github.com:thom/folio.git` `apps/web`",
		"- pass `lint`: `pnpm lint` (package.json), 1.2s",
		"- fail `test`: `pnpm test` (package.json), exit 1, 340ms",
		"- not configured `security`",
		"- skipped `ui`: node is not installed",
		"## Judgment",
		"- failure, test: One test fails.",
		"- ui, ui: The form shows. Evidence: `/cache/a.png`",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("body missing %q:\n%s", want, body)
		}
	}
}

func TestBodyHeadlineWhenNothingFailed(t *testing.T) {
	body := Body(report.Report{Repo: "r", Measured: report.Measured{Checks: []report.Check{{Name: "lint", Status: report.Pass, ExitCode: code(0)}}}})

	if !strings.HasPrefix(body, "## folio-verify: no check failed\n") || strings.Contains(body, "Judgment") || strings.Contains(body, "Goal") {
		t.Fatalf("body:\n%s", body)
	}
}

func TestBodyNamesThePackageOfEachCheck(t *testing.T) {
	body := Body(report.Report{Repo: "r", Measured: report.Measured{Checks: []report.Check{
		{Name: "test", Package: "packages/ui", Status: report.Pass, Command: "make test", Source: "Makefile", ExitCode: code(0)},
		{Name: "security", Package: "packages/ui", Status: report.NotConfigured},
	}}, Judgment: []report.Judgment{{Kind: "failure", Check: "test", Package: "packages/ui", Verdict: "v"}}})

	for _, want := range []string{"- pass `test` in `packages/ui`: `make test` (Makefile), 0ms", "- not configured `security` in `packages/ui`", "- failure, test in packages/ui: v"} {
		if !strings.Contains(body, want) {
			t.Fatalf("body missing %q:\n%s", want, body)
		}
	}
}
