package ui

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"

	"fyne.io/fyne/v2/test"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type stubRuns struct{ runs []domain.VerifyRun }

func (s *stubRuns) Watch(context.Context, func(domain.VerifyRun)) error { return nil }
func (s *stubRuns) Runs() []domain.VerifyRun                            { return s.runs }
func (s *stubRuns) Run(id string) (domain.VerifyRun, bool) {
	for _, r := range s.runs {
		if r.ID == id {
			return r, true
		}
	}
	return domain.VerifyRun{}, false
}

func exitCode(n int) *int { return &n }

func failedRun() domain.VerifyRun {
	start := time.Date(2026, 10, 22, 19, 0, 0, 0, time.UTC)
	return domain.VerifyRun{
		ID: "r1", Repo: "https://github.com/thommorais/folio.git", Path: "apps/web", Goal: "make labels green",
		StartedAt: start, FinishedAt: start.Add(9659 * time.Millisecond), Finished: true, Failed: true,
		Checks: []domain.VerifyCheck{
			{Name: "types", State: domain.CheckPass, Command: "pnpm run typecheck", Source: "package.json", ExitCode: exitCode(0), Duration: 1106 * time.Millisecond, Output: "typed fine"},
			{Name: "lint", State: domain.CheckFail, Command: "pnpm run lint", Source: "package.json", ExitCode: exitCode(1), Duration: 576 * time.Millisecond, Output: "src/labels.tsx:12 unused import", Scope: "changed"},
			{Name: "ui", State: domain.CheckNotConfigured},
		},
		Judgments: []domain.RunJudgment{
			{Kind: "failure", Check: "lint", Verdict: "One import in labels.tsx is not used.", Lines: []string{"src/labels.tsx:12 unused import"}},
			{Kind: "ui", Verdict: "labels are green", Evidence: "/tmp/shot.png"},
		},
	}
}

func checksApp(t *testing.T, runs ...domain.VerifyRun) *App {
	t.Helper()
	app, _ := newTestApp(t, stubDirectory{}, nil)
	app.deps.Runs = &stubRuns{runs: runs}
	app.shell = newShell(app)
	app.window.SetContent(app.shell)
	return app
}

func TestShellLinksToChecksWhenRunsAreAvailable(t *testing.T) {
	app := checksApp(t)
	link, ok := find(app.window.Content(), func(l *kit.Link) bool { return l.Text == "Checks" })
	if !ok {
		t.Fatal("no Checks link in the header")
	}
	test.Tap(link)
	if app.route.section != sectionChecks {
		t.Fatalf("route %+v", app.route)
	}
}

func TestChecksListIsEmptyUntilARunArrives(t *testing.T) {
	app := checksApp(t)
	app.navigate(route{section: sectionChecks})
	if text := seen(app); !strings.Contains(text, "No runs yet.") || !strings.Contains(text, `folio-verify --goal "what you built"`) {
		t.Fatalf("seen %q", text)
	}
}

func TestChecksListSummarisesEachRun(t *testing.T) {
	running := domain.VerifyRun{ID: "r2", Goal: "parse a csv", Repo: "/Users/me/code/tool", StartedAt: time.Now(), Checks: []domain.VerifyCheck{{Name: "test", State: domain.CheckRunning}}}
	lost := domain.VerifyRun{ID: "r3", Repo: "/Users/me/code/tool", StartedAt: time.Now(), Lost: true}
	app := checksApp(t, running, failedRun(), lost)
	app.navigate(route{section: sectionChecks})

	text := seen(app)
	for _, want := range []string{"parse a csv", "Running", "code/tool", "1 running", "make labels green", "Failed", "thommorais/folio · apps/web", "1 pass · 1 fail · 1 not configured", "Verify run", "Lost"} {
		if !strings.Contains(text, want) {
			t.Fatalf("list missing %q in %q", want, text)
		}
	}
	row, ok := find(app.window.Content(), func(r *kit.ListRow) bool { return strings.Contains(strings.Join(strs(r), " "), "make labels green") })
	if !ok {
		t.Fatal("no row for the failed run")
	}
	test.Tap(row)
	if app.route.run != "r1" {
		t.Fatalf("route %+v", app.route)
	}
}

func TestRunDetailKeepsMeasuredAndJudgmentApart(t *testing.T) {
	app := checksApp(t, failedRun())
	app.navigate(route{section: sectionChecks, run: "r1"})
	text := seen(app)

	for _, want := range []string{"Failed", "9.7s", "Measured", "pnpm run typecheck", "1.1s · exit 0", "576ms · exit 1 · changed files only", "src/labels.tsx:12 unused import", "not configured", "Judgment", "failure", "One import in labels.tsx is not used.", "labels are green", "/tmp/shot.png"} {
		if !strings.Contains(text, want) {
			t.Fatalf("detail missing %q in %q", want, text)
		}
	}
	if strings.Contains(text, "typed fine") {
		t.Fatal("passing output was shown")
	}
	if strings.Index(text, "Measured") > strings.Index(text, "Judgment") {
		t.Fatal("judgment came before measured")
	}
}

func TestRunDetailWithoutJudgment(t *testing.T) {
	run := failedRun()
	run.Judgments = nil
	app := checksApp(t, run)
	app.navigate(route{section: sectionChecks, run: "r1"})
	if !strings.Contains(seen(app), "No judgment in this run.") {
		t.Fatalf("seen %q", seen(app))
	}
}

func TestUnknownRunOffersAWayBack(t *testing.T) {
	app := checksApp(t)
	app.navigate(route{section: sectionChecks, run: "gone"})
	if !strings.Contains(seen(app), "Back to checks") {
		t.Fatalf("seen %q", seen(app))
	}
}

func TestChecksShowWhyRunsAreNotReceived(t *testing.T) {
	app := checksApp(t)
	app.runsErr = errors.New("another folio desktop is listening at /x/verify.sock")
	app.navigate(route{section: sectionChecks})
	if !strings.Contains(seen(app), "Checks are not being received: another folio desktop is listening at /x/verify.sock") {
		t.Fatalf("seen %q", seen(app))
	}
}

func TestRunChangesRedrawTheOpenRunAndNoticeOnce(t *testing.T) {
	runs := &stubRuns{runs: []domain.VerifyRun{{ID: "r1", Goal: "make labels green", Checks: []domain.VerifyCheck{{Name: "test", State: domain.CheckRunning}}}}}
	app, _ := newTestApp(t, stubDirectory{}, nil)
	app.deps.Runs = runs
	app.shell = newShell(app)
	app.window.SetContent(app.shell)
	app.navigate(route{section: sectionChecks, run: "r1"})
	if !strings.Contains(seen(app), "running") {
		t.Fatalf("seen %q", seen(app))
	}

	done := failedRun()
	runs.runs = []domain.VerifyRun{done}
	app.runChanged(done)
	if text := seen(app); !strings.Contains(text, "src/labels.tsx:12 unused import") || !strings.Contains(text, "Verify failed: make labels green") {
		t.Fatalf("after the run ended %q", text)
	}
	app.shell.HideMessage()
	app.runChanged(done)
	if strings.Contains(seen(app), "Verify failed") {
		t.Fatal("the same run was announced twice")
	}
}

func TestRunNotices(t *testing.T) {
	run := domain.VerifyRun{Goal: "ship it", Finished: true}
	if got := runNotice(run); got != "Verify passed: ship it" {
		t.Fatalf("passed %q", got)
	}
	run.Lost, run.Finished = true, false
	if got := runNotice(run); got != "Verify run ended early: ship it" {
		t.Fatalf("lost %q", got)
	}
}
