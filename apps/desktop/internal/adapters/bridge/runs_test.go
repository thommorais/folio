package bridge

import (
	"context"
	"errors"
	"testing"
	"time"

	"folio/desktop/internal/domain"
)

type stubRuns struct {
	runs    []domain.VerifyRun
	updates []domain.VerifyRun
	err     error
}

func (s stubRuns) Watch(_ context.Context, changed func(domain.VerifyRun)) error {
	for _, run := range s.updates {
		changed(run)
	}
	return s.err
}

func (s stubRuns) Runs() []domain.VerifyRun { return s.runs }

func (s stubRuns) Run(string) (domain.VerifyRun, bool) { return domain.VerifyRun{}, false }

func TestRunsListsRunsForTheWebview(t *testing.T) {
	exit := 1
	started := time.Date(2026, 10, 26, 10, 0, 0, 0, time.UTC)
	runs := NewRuns(stubRuns{runs: []domain.VerifyRun{{
		ID: "r1", Repo: "git@github.com:thom/folio.git", Goal: "g", StartedAt: started,
		Checks:    []domain.VerifyCheck{{Name: "test", Package: "pkgs/a", State: domain.CheckFail, ExitCode: &exit, Duration: 1500 * time.Millisecond}},
		Judgments: []domain.RunJudgment{{Kind: "risk", Package: "pkgs/a", Verdict: "v"}},
		Finished:  true, Failed: true, FinishedAt: started.Add(2 * time.Second),
	}}}, nil, func(Run) {})

	list, err := runs.List()
	if err != nil {
		t.Fatal(err)
	}
	if len(list) != 1 {
		t.Fatalf("list %+v", list)
	}
	got := list[0]
	if got.ID != "r1" || !got.Finished || !got.Failed || got.FinishedAt == nil || !got.FinishedAt.Equal(started.Add(2*time.Second)) {
		t.Fatalf("run %+v", got)
	}
	if c := got.Checks[0]; c.State != "fail" || c.Package != "pkgs/a" || c.DurationMS != 1500 || c.ExitCode == nil || *c.ExitCode != 1 {
		t.Fatalf("check %+v", c)
	}
	if got.Judgments[0].Kind != "risk" || got.Judgments[0].Package != "pkgs/a" || got.Judgments[0].Lines == nil {
		t.Fatalf("judgment %+v", got.Judgments[0])
	}
}

func TestRunsLeavesFinishedAtEmptyWhileRunning(t *testing.T) {
	runs := NewRuns(stubRuns{runs: []domain.VerifyRun{{ID: "r1"}}}, nil, func(Run) {})

	list, _ := runs.List()
	if list[0].FinishedAt != nil || list[0].Checks == nil || list[0].Judgments == nil {
		t.Fatalf("run %+v", list[0])
	}
}

func TestRunsEmitsEachChange(t *testing.T) {
	var emitted []string
	runs := NewRuns(stubRuns{updates: []domain.VerifyRun{{ID: "a"}, {ID: "b"}}}, nil, func(r Run) { emitted = append(emitted, r.ID) })

	runs.watch(context.Background())

	if len(emitted) != 2 || emitted[0] != "a" || emitted[1] != "b" {
		t.Fatalf("emitted %v", emitted)
	}
}

func TestRunsReportsWhyChecksAreNotReceived(t *testing.T) {
	runs := NewRuns(stubRuns{err: errors.New("another folio desktop is listening")}, nil, func(Run) {})

	runs.watch(context.Background())

	if _, err := runs.List(); err == nil || err.Error() != "another folio desktop is listening" {
		t.Fatalf("err %v", err)
	}
}

func TestRunsReportsAMissingFeed(t *testing.T) {
	runs := NewRuns(nil, errors.New("no socket path"), func(Run) {})

	runs.watch(context.Background())

	if _, err := runs.List(); err == nil || err.Error() != "no socket path" {
		t.Fatalf("err %v", err)
	}
}
