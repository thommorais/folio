package app

import (
	"context"
	"errors"
	"fmt"
	"testing"

	"folio/desktop/internal/domain"
)

type scriptedRuns struct {
	updates []domain.RunUpdate
	err     error
}

func (f scriptedRuns) Listen(_ context.Context, apply func(domain.RunUpdate)) error {
	for _, u := range f.updates {
		apply(u)
	}
	return f.err
}

func started(id string) domain.RunUpdate {
	return domain.RunUpdate{Kind: domain.RunStarted, RunID: id, Goal: "goal " + id, Checks: []domain.VerifyCheck{{Name: "test", State: domain.CheckPending}}}
}

func TestRunsServiceTracksEachRunAndNotifies(t *testing.T) {
	feed := scriptedRuns{updates: []domain.RunUpdate{
		started("a"),
		started("b"),
		{Kind: domain.CheckFinished, RunID: "a", Check: &domain.VerifyCheck{Name: "test", State: domain.CheckPass}},
		{Kind: domain.RunFinished, RunID: "a"},
	}}
	runs := NewRunsService(feed)
	var changed []string
	if err := runs.Watch(context.Background(), func(r domain.VerifyRun) { changed = append(changed, r.ID) }); err != nil {
		t.Fatal(err)
	}

	if fmt.Sprint(changed) != "[a b a a]" {
		t.Fatalf("changed %v", changed)
	}
	list := runs.Runs()
	if len(list) != 2 || list[0].ID != "b" || list[1].ID != "a" {
		t.Fatalf("runs %+v", list)
	}
	a, ok := runs.Run("a")
	if !ok || a.Running() || a.Checks[0].State != domain.CheckPass {
		t.Fatalf("run a %+v", a)
	}
	if b, _ := runs.Run("b"); !b.Running() {
		t.Fatalf("run b %+v", b)
	}
}

func TestRunsServiceIgnoresUpdatesForUnknownRuns(t *testing.T) {
	runs := NewRunsService(scriptedRuns{updates: []domain.RunUpdate{{Kind: domain.RunFinished, RunID: "ghost"}}})
	calls := 0
	_ = runs.Watch(context.Background(), func(domain.VerifyRun) { calls++ })
	if calls != 0 || len(runs.Runs()) != 0 {
		t.Fatalf("calls %d runs %+v", calls, runs.Runs())
	}
}

func TestRunsServiceKeepsTheNewestFifty(t *testing.T) {
	var updates []domain.RunUpdate
	for i := range 60 {
		updates = append(updates, started(fmt.Sprint(i)))
	}
	runs := NewRunsService(scriptedRuns{updates: updates})
	_ = runs.Watch(context.Background(), func(domain.VerifyRun) {})
	list := runs.Runs()
	if len(list) != 50 || list[0].ID != "59" || list[49].ID != "10" {
		t.Fatalf("kept %d, first %s last %s", len(list), list[0].ID, list[len(list)-1].ID)
	}
	if _, ok := runs.Run("0"); ok {
		t.Fatal("the oldest run was kept")
	}
}

func TestRunsServiceReturnsCopies(t *testing.T) {
	runs := NewRunsService(scriptedRuns{updates: []domain.RunUpdate{started("a")}})
	_ = runs.Watch(context.Background(), func(r domain.VerifyRun) { r.Checks[0].State = domain.CheckFail })
	got, _ := runs.Run("a")
	got.Checks[0].Name = "changed"
	again, _ := runs.Run("a")
	if again.Checks[0].State != domain.CheckPending || again.Checks[0].Name != "test" {
		t.Fatalf("stored run changed through a copy: %+v", again.Checks[0])
	}
}

func TestRunsServiceReturnsTheFeedError(t *testing.T) {
	busy := errors.New("another desktop is listening")
	if err := NewRunsService(scriptedRuns{err: busy}).Watch(context.Background(), func(domain.VerifyRun) {}); !errors.Is(err, busy) {
		t.Fatalf("err %v", err)
	}
}
