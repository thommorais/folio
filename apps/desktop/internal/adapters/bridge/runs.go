package bridge

import (
	"context"
	"sync"
	"time"

	"github.com/wailsapp/wails/v3/pkg/application"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

const RunChanged = "runs:changed"

func init() {
	application.RegisterEvent[Run](RunChanged)
}

type Check struct {
	Name       string `json:"name"`
	Package    string `json:"package"`
	State      string `json:"state"`
	Command    string `json:"command"`
	Source     string `json:"source"`
	ExitCode   *int   `json:"exitCode"`
	DurationMS int64  `json:"durationMs"`
	Output     string `json:"output"`
	Scope      string `json:"scope"`
	Reason     string `json:"reason"`
}

type Judgment struct {
	Kind     string   `json:"kind"`
	Check    string   `json:"check"`
	Package  string   `json:"package"`
	Verdict  string   `json:"verdict"`
	Lines    []string `json:"lines"`
	Evidence string   `json:"evidence"`
}

type Run struct {
	ID         string     `json:"id"`
	Repo       string     `json:"repo"`
	Path       string     `json:"path"`
	Goal       string     `json:"goal"`
	StartedAt  time.Time  `json:"startedAt"`
	FinishedAt *time.Time `json:"finishedAt"`
	Checks     []Check    `json:"checks"`
	Judgments  []Judgment `json:"judgments"`
	Finished   bool       `json:"finished"`
	Failed     bool       `json:"failed"`
	Lost       bool       `json:"lost"`
}

type Runs struct {
	runs ports.RunsUseCase
	emit func(Run)
	mu   sync.Mutex
	err  error
}

func NewRuns(runs ports.RunsUseCase, unavailable error, emit func(Run)) *Runs {
	return &Runs{runs: runs, emit: emit, err: unavailable}
}

func (r *Runs) ServiceStartup(ctx context.Context, _ application.ServiceOptions) error {
	go r.watch(ctx)
	return nil
}

func (r *Runs) watch(ctx context.Context) {
	if r.runs == nil {
		return
	}
	err := r.runs.Watch(ctx, func(run domain.VerifyRun) { r.emit(view(run)) })
	if err != nil {
		r.mu.Lock()
		r.err = err
		r.mu.Unlock()
	}
}

func (r *Runs) List() ([]Run, error) {
	r.mu.Lock()
	err := r.err
	r.mu.Unlock()
	if err != nil {
		return nil, err
	}
	runs := r.runs.Runs()
	out := make([]Run, len(runs))
	for i, run := range runs {
		out[i] = view(run)
	}
	return out, nil
}

func view(run domain.VerifyRun) Run {
	out := Run{
		ID: run.ID, Repo: run.Repo, Path: run.Path, Goal: run.Goal, StartedAt: run.StartedAt,
		Checks: make([]Check, len(run.Checks)), Judgments: make([]Judgment, len(run.Judgments)),
		Finished: run.Finished, Failed: run.Failed, Lost: run.Lost,
	}
	if !run.FinishedAt.IsZero() {
		finished := run.FinishedAt
		out.FinishedAt = &finished
	}
	for i, c := range run.Checks {
		out.Checks[i] = Check{
			Name: c.Name, Package: c.Package, State: string(c.State), Command: c.Command, Source: c.Source, ExitCode: c.ExitCode,
			DurationMS: c.Duration.Milliseconds(), Output: c.Output, Scope: c.Scope, Reason: c.Reason,
		}
	}
	for i, j := range run.Judgments {
		lines := j.Lines
		if lines == nil {
			lines = []string{}
		}
		out.Judgments[i] = Judgment{Kind: j.Kind, Check: j.Check, Package: j.Package, Verdict: j.Verdict, Lines: lines, Evidence: j.Evidence}
	}
	return out
}
