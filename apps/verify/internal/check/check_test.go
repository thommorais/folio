package check

import (
	"context"
	"os"
	"path/filepath"
	"slices"
	"sync"
	"testing"
	"time"

	"folio/verify/internal/plan"
	"folio/verify/internal/profile"
	"folio/verify/internal/report"
)

func TestRunReportsMeasuredFactsPerStep(t *testing.T) {
	steps := []plan.Step{
		{Check: profile.Types, Status: plan.Pending, Argv: []string{"sh", "-c", "echo typed"}, Source: "package.json"},
		{Check: profile.Lint, Status: plan.Pending, Argv: []string{"sh", "-c", "echo bad >&2; exit 2"}, Source: "biome.json", ChangedOnly: true},
		{Check: profile.Test, Status: plan.Skipped, Reason: "--skip"},
		{Check: profile.UI, Status: plan.NotConfigured},
	}
	got := Run(context.Background(), t.TempDir(), steps, 5*time.Second, nil, nil)

	if len(got) != 4 {
		t.Fatalf("checks %+v", got)
	}
	types := got[0]
	if types.Name != "types" || types.Status != report.Pass || *types.ExitCode != 0 || types.Output != "typed" || types.Source != "package.json" || types.Command != `sh -c "echo typed"` {
		t.Fatalf("types %+v", types)
	}
	lint := got[1]
	if lint.Status != report.Fail || *lint.ExitCode != 2 || lint.Output != "bad" || lint.Scope != "changed" {
		t.Fatalf("lint %+v", lint)
	}
	if got[2].Status != report.Skipped || got[2].ExitCode != nil || got[2].Reason != "--skip" {
		t.Fatalf("test %+v", got[2])
	}
	if got[3].Status != report.NotConfigured || got[3].ExitCode != nil {
		t.Fatalf("ui %+v", got[3])
	}
}

func TestLintAndTypesRunTogetherAndTestsRunAlone(t *testing.T) {
	dir := t.TempDir()
	steps := []plan.Step{
		{Check: profile.Types, Status: plan.Pending, Argv: []string{"sh", "-c", "touch types.started; while [ ! -f lint.started ]; do sleep 0.01; done"}},
		{Check: profile.Lint, Status: plan.Pending, Argv: []string{"sh", "-c", "touch lint.started; while [ ! -f types.started ]; do sleep 0.01; done"}},
		{Check: profile.Test, Status: plan.Pending, Argv: []string{"sh", "-c", "[ -f types.started ] && [ -f lint.started ]"}},
	}
	got := Run(context.Background(), dir, steps, 3*time.Second, nil, nil)
	for _, c := range got {
		if c.Status != report.Pass {
			t.Fatalf("%s %+v", c.Name, c)
		}
	}
}

type recorder struct {
	mu     sync.Mutex
	events []string
}

func (r *recorder) CheckStarted(c report.Check) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.events = append(r.events, "start "+c.Name+" "+c.Command+" "+c.Source)
}

func (r *recorder) CheckFinished(c report.Check) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.events = append(r.events, "finish "+c.Name+" "+string(c.Status))
}

func TestRunTellsTheObserverAboutEachCheckThatRuns(t *testing.T) {
	steps := []plan.Step{
		{Check: profile.Test, Status: plan.Pending, Argv: []string{"true"}, Source: "Makefile"},
		{Check: profile.UI, Status: plan.NotConfigured},
	}
	r := &recorder{}
	Run(context.Background(), t.TempDir(), steps, 5*time.Second, r, nil)
	want := []string{"start test true Makefile", "finish test pass"}
	if !slices.Equal(r.events, want) {
		t.Fatalf("events %v", r.events)
	}
}

func TestTheUIStepRunsThroughTheUIRunnerAfterTests(t *testing.T) {
	dir := t.TempDir()
	steps := []plan.Step{
		{Check: profile.UI, Status: plan.Pending, Argv: []string{"pnpm", "dev"}, URL: "http://localhost:5173", Source: ".verify.yaml"},
		{Check: profile.Test, Status: plan.Pending, Argv: []string{"sh", "-c", "sleep 0.2; touch test.done"}},
	}
	var seen plan.Step
	ui := func(_ context.Context, s plan.Step) report.Check {
		seen = s
		status := report.Fail
		if _, err := os.Stat(filepath.Join(dir, "test.done")); err == nil {
			status = report.Pass
		}
		return report.Check{Name: "ui", Status: status}
	}

	got := Run(context.Background(), dir, steps, 3*time.Second, nil, ui)

	if seen.URL != "http://localhost:5173" || got[0].Status != report.Pass || got[0].Source != ".verify.yaml" {
		t.Fatalf("seen %+v got %+v", seen, got[0])
	}
}

func TestTheUIStepIsSkippedWithoutAUIRunner(t *testing.T) {
	got := Run(context.Background(), t.TempDir(), []plan.Step{{Check: profile.UI, Status: plan.Pending, Argv: []string{"pnpm", "dev"}}}, time.Second, nil, nil)

	if got[0].Status != report.Skipped {
		t.Fatalf("ui %+v", got[0])
	}
}
