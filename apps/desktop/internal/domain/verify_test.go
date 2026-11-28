package domain

import (
	"testing"
	"time"
)

func code(n int) *int { return &n }

func startedRun() VerifyRun {
	var r VerifyRun
	at := time.Date(2026, 10, 22, 12, 0, 0, 0, time.UTC)
	r.Apply(RunUpdate{Kind: RunStarted, RunID: "r1", At: at, Repo: "repo", Path: "apps/web", Goal: "green labels", Checks: []VerifyCheck{
		{Name: "types", State: CheckPending, Command: "tsc"},
		{Name: "test", State: CheckPending},
		{Name: "ui", State: CheckNotConfigured},
	}})
	return r
}

func TestRunStartsWithItsPlannedChecks(t *testing.T) {
	r := startedRun()
	if r.ID != "r1" || r.Goal != "green labels" || r.Path != "apps/web" || len(r.Checks) != 3 || !r.Running() {
		t.Fatalf("run %+v", r)
	}
}

func TestCheckUpdatesReplaceTheCheckByName(t *testing.T) {
	r := startedRun()
	r.Apply(RunUpdate{Kind: CheckStarted, Check: &VerifyCheck{Name: "types", State: CheckRunning, Command: "tsc --noEmit"}})
	if c := r.Checks[0]; c.State != CheckRunning || c.Command != "tsc --noEmit" {
		t.Fatalf("started %+v", c)
	}
	r.Apply(RunUpdate{Kind: CheckFinished, Check: &VerifyCheck{Name: "types", State: CheckFail, ExitCode: code(2), Duration: time.Second, Output: "bad"}})
	if c := r.Checks[0]; c.State != CheckFail || *c.ExitCode != 2 || c.Output != "bad" {
		t.Fatalf("finished %+v", c)
	}
	r.Apply(RunUpdate{Kind: CheckFinished, Check: &VerifyCheck{Name: "security", State: CheckPass}})
	if len(r.Checks) != 4 || r.Checks[3].Name != "security" {
		t.Fatalf("an unplanned check was not appended: %+v", r.Checks)
	}
}

func TestRunFinishesOrIsLost(t *testing.T) {
	at := time.Date(2026, 10, 22, 12, 1, 0, 0, time.UTC)
	r := startedRun()
	r.Apply(RunUpdate{Kind: Judged, Judgment: &RunJudgment{Kind: "ui", Verdict: "labels are green"}})
	r.Apply(RunUpdate{Kind: RunFinished, At: at, Failed: true})
	if r.Running() || !r.Failed || !r.FinishedAt.Equal(at) || len(r.Judgments) != 1 {
		t.Fatalf("finished %+v", r)
	}

	lost := startedRun()
	lost.Apply(RunUpdate{Kind: CheckStarted, Check: &VerifyCheck{Name: "test", State: CheckRunning}})
	lost.Apply(RunUpdate{Kind: RunLost, At: at})
	if lost.Running() || !lost.Lost || lost.Checks[0].State != CheckUnfinished || lost.Checks[1].State != CheckUnfinished || lost.Checks[2].State != CheckNotConfigured {
		t.Fatalf("lost %+v", lost)
	}
}

func TestLostRunsStopShowingRunningChecks(t *testing.T) {
	r := startedRun()
	r.Apply(RunUpdate{Kind: CheckStarted, Check: &VerifyCheck{Name: "test", State: CheckRunning}})
	r.Apply(RunUpdate{Kind: RunLost})
	for _, c := range r.Checks {
		if c.State == CheckRunning {
			t.Fatalf("check %s still running after the run was lost", c.Name)
		}
	}
}

func TestApplyKeepsSameNamedChecksOfDifferentPackagesApart(t *testing.T) {
	var run VerifyRun
	run.Apply(RunUpdate{Kind: RunStarted, RunID: "r", Checks: []VerifyCheck{{Name: "test", Package: "pkgs/a", State: CheckPending}, {Name: "test", Package: "pkgs/b", State: CheckPending}}})
	run.Apply(RunUpdate{Kind: CheckFinished, RunID: "r", Check: &VerifyCheck{Name: "test", Package: "pkgs/b", State: CheckFail}})

	if len(run.Checks) != 2 || run.Checks[0].State != CheckPending || run.Checks[1].State != CheckFail {
		t.Fatalf("checks %+v", run.Checks)
	}
}
