package check

import (
	"context"
	"sync"
	"time"

	events "folio/verify-events"

	"folio/verify/internal/plan"
	"folio/verify/internal/profile"
	"folio/verify/internal/report"
	"folio/verify/internal/runner"
)

type Observer interface {
	CheckStarted(report.Check)
	CheckFinished(report.Check)
}

type UIRunner func(ctx context.Context, s plan.Step) report.Check

func Run(ctx context.Context, dir string, steps []plan.Step, timeout time.Duration, observe Observer, ui UIRunner) []report.Check {
	out := make([]report.Check, len(steps))
	var tests, pages []int
	var wg sync.WaitGroup
	for i, s := range steps {
		switch {
		case s.Status != plan.Pending:
			out[i] = settled(s)
		case s.Check == profile.Test:
			tests = append(tests, i)
		case s.Check == profile.UI:
			pages = append(pages, i)
		default:
			wg.Go(func() { out[i] = run(ctx, dir, s, timeout, observe) })
		}
	}
	wg.Wait()
	for _, i := range tests {
		out[i] = run(ctx, dir, steps[i], timeout, observe)
	}
	for _, i := range pages {
		out[i] = page(ctx, steps[i], observe, ui)
	}
	return out
}

func page(ctx context.Context, s plan.Step, observe Observer, ui UIRunner) report.Check {
	if ui == nil {
		return report.Check{Name: string(s.Check), Status: report.Skipped, Source: s.Source, Reason: "the UI check is not available in this run"}
	}
	if observe != nil {
		observe.CheckStarted(report.Check{Name: string(s.Check), Command: runner.Display(s.Argv), Source: s.Source, Scope: "all"})
	}
	result := ui(ctx, s)
	result.Source = s.Source
	result.Scope = "all"
	if observe != nil {
		observe.CheckFinished(result)
	}
	return result
}

func Initial(steps []plan.Step) []report.Check {
	out := make([]report.Check, len(steps))
	for i, s := range steps {
		if s.Status == plan.Pending {
			out[i] = report.Check{Name: string(s.Check), Status: events.Pending, Command: runner.Display(s.Argv), Source: s.Source}
		} else {
			out[i] = settled(s)
		}
	}
	return out
}

func settled(s plan.Step) report.Check {
	status := report.Skipped
	if s.Status == plan.NotConfigured {
		status = report.NotConfigured
	}
	return report.Check{Name: string(s.Check), Status: status, Source: s.Source, Reason: s.Reason}
}

func run(ctx context.Context, dir string, s plan.Step, timeout time.Duration, observe Observer) report.Check {
	scope := "all"
	switch {
	case s.ChangedOnly:
		scope = "changed"
	case s.File != "":
		scope = "file"
	}
	if observe != nil {
		observe.CheckStarted(report.Check{Name: string(s.Check), Command: runner.Display(s.Argv), Source: s.Source, Scope: scope})
	}
	r := runner.Run(ctx, runner.Command{Argv: s.Argv, Dir: dir, Timeout: timeout})
	status := report.Pass
	if r.ExitCode != 0 {
		status = report.Fail
	}
	code := r.ExitCode
	result := report.Check{
		Name: string(s.Check), Status: status, Command: r.Command, Source: s.Source,
		ExitCode: &code, DurationMS: r.Duration.Milliseconds(), Output: r.Output, Scope: scope, Reason: s.Reason,
	}
	if observe != nil {
		observe.CheckFinished(result)
	}
	return result
}
