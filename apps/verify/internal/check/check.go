package check

import (
	"context"
	"sync"
	"time"

	"folio/verify/internal/plan"
	"folio/verify/internal/profile"
	"folio/verify/internal/report"
	"folio/verify/internal/runner"
)

func Run(ctx context.Context, dir string, steps []plan.Step, timeout time.Duration) []report.Check {
	out := make([]report.Check, len(steps))
	var tests []int
	var wg sync.WaitGroup
	for i, s := range steps {
		switch {
		case s.Status != plan.Pending:
			out[i] = settled(s)
		case s.Check == profile.Test:
			tests = append(tests, i)
		default:
			wg.Go(func() { out[i] = run(ctx, dir, s, timeout) })
		}
	}
	wg.Wait()
	for _, i := range tests {
		out[i] = run(ctx, dir, steps[i], timeout)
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

func run(ctx context.Context, dir string, s plan.Step, timeout time.Duration) report.Check {
	r := runner.Run(ctx, runner.Command{Argv: s.Argv, Dir: dir, Timeout: timeout})
	status := report.Pass
	if r.ExitCode != 0 {
		status = report.Fail
	}
	scope := "all"
	if s.ChangedOnly {
		scope = "changed"
	}
	code := r.ExitCode
	return report.Check{
		Name: string(s.Check), Status: status, Command: r.Command, Source: s.Source,
		ExitCode: &code, DurationMS: r.Duration.Milliseconds(), Output: r.Output, Scope: scope, Reason: s.Reason,
	}
}
