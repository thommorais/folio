package ui

import (
	"context"
	"fmt"
	"strings"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

const sectionChecks = "checks"

func runsPage(a *App) fyne.CanvasObject {
	body := kit.Column(24, pageTitle("Checks", "Runs of folio-verify on this machine, live while they run."))
	if a.runsErr != nil {
		body.Add(actionHint("Checks are not being received: " + a.runsErr.Error()))
		return body
	}
	runs := a.deps.Runs.Runs()
	if len(runs) == 0 {
		body.Add(kit.NewEmptyState("No runs yet.", `folio-verify --goal "what you built"`))
		return body
	}
	rows := make([]fyne.CanvasObject, len(runs))
	for i, run := range runs {
		id := run.ID
		rows[i] = kit.NewListRow(runSummaryRow(run), func() { a.navigate(route{section: sectionChecks, run: id}) })
	}
	body.Add(kit.NewBorderedList(rows...))
	return body
}

func runSummaryRow(run domain.VerifyRun) fyne.CanvasObject {
	return kit.Column(4,
		kit.LeadingRow(16, kit.NewTruncatedText(runTitle(run), kit.TextBody), runBadge(run)),
		kit.MetaLine(dimmer(runWhere(run)), dimmer(kit.RelativeTime(run.StartedAt, time.Now())), dimmer(checkCounts(run))),
	)
}

func runPage(a *App, r route) fyne.CanvasObject {
	back := kit.NewButton("← Checks", func() { a.navigate(route{section: sectionChecks}) })
	back.Variant, back.Sizing = kit.ButtonOutline, kit.ButtonSmall
	body := kit.Column(24, kit.Row(0, back))
	run, ok := a.deps.Runs.Run(r.run)
	if !ok {
		body.Add(gone("This run", "Back to checks", func() { a.navigate(route{section: sectionChecks}) }))
		return body
	}
	meta := []string{runWhere(run), run.StartedAt.Local().Format(dateTimeLayout)}
	if !run.FinishedAt.IsZero() {
		meta = append(meta, runDuration(run.FinishedAt.Sub(run.StartedAt)))
	}
	body.Add(kit.Column(12, kit.NewWrappedText(runTitle(run), kit.TextHeading), kit.Row(12, container.NewCenter(runBadge(run)), container.NewCenter(dimmer(strings.Join(meta, " · "))))))

	rows := make([]fyne.CanvasObject, len(run.Checks))
	for i, c := range run.Checks {
		rows[i] = kit.Inset(kit.Symmetric(12, kit.SpaceMedium), checkDetail(c))
	}
	body.Add(kit.Column(8, sectionHeading("Measured"), kit.NewBorderedList(rows...)))

	judged := []fyne.CanvasObject{sectionHeading("Judgment")}
	if len(run.Judgments) == 0 {
		judged = append(judged, dimmer("No judgment in this run."))
	}
	for _, j := range run.Judgments {
		heading := []fyne.CanvasObject{container.NewCenter(kit.NewBadge(j.Kind, kit.BadgeMuted))}
		if j.Check != "" {
			heading = append(heading, container.NewCenter(kit.NewText(j.Check, kit.TextBody)))
		}
		parts := []fyne.CanvasObject{kit.Row(8, heading...), kit.NewWrappedText(j.Verdict, kit.TextBody)}
		if len(j.Lines) > 0 {
			parts = append(parts, kit.NewCodeBlock(strings.Join(j.Lines, "\n")))
		}
		if j.Evidence != "" {
			parts = append(parts, dimmer(j.Evidence))
		}
		judged = append(judged, kit.NewBox(kit.Column(8, parts...), kit.Symmetric(12, kit.SpaceMedium)))
	}
	body.Add(kit.Column(8, judged...))
	return body
}

func checkDetail(c domain.VerifyCheck) fyne.CanvasObject {
	var facts []string
	if c.Duration > 0 {
		facts = append(facts, runDuration(c.Duration))
	}
	if c.ExitCode != nil {
		facts = append(facts, fmt.Sprintf("exit %d", *c.ExitCode))
	}
	if c.Scope == "changed" {
		facts = append(facts, "changed files only")
	}
	heading := kit.Row(8, container.NewCenter(checkBadge(c.State)), container.NewCenter(kit.NewText(c.Name, kit.TextBody)))
	parts := []fyne.CanvasObject{kit.LeadingRow(16, heading, container.NewCenter(dimmer(strings.Join(facts, " · "))))}
	if c.Command != "" {
		command := kit.NewText(c.Command, kit.TextMono)
		parts = append(parts, kit.MetaLine(command, dimmer(c.Source)))
	}
	if c.Reason != "" {
		parts = append(parts, actionHint(c.Reason))
	}
	if (c.State == domain.CheckFail || c.State == domain.CheckUnfinished) && strings.TrimSpace(c.Output) != "" {
		parts = append(parts, kit.NewCodeBlock(c.Output))
	}
	return kit.Column(8, parts...)
}

func runDuration(d time.Duration) string {
	if d < time.Second {
		return fmt.Sprintf("%dms", d.Milliseconds())
	}
	return fmt.Sprintf("%.1fs", d.Seconds())
}

func runTitle(run domain.VerifyRun) string {
	if run.Goal != "" {
		return run.Goal
	}
	return "Verify run"
}

func runWhere(run domain.VerifyRun) string {
	repo := strings.TrimSuffix(run.Repo, ".git")
	if i := strings.LastIndexAny(repo, ":/"); i >= 0 {
		if j := strings.LastIndexAny(repo[:i], ":/"); j >= 0 {
			repo = repo[j+1:]
		}
	}
	if run.Path != "" {
		return repo + " · " + run.Path
	}
	return repo
}

func runBadge(run domain.VerifyRun) fyne.CanvasObject {
	switch {
	case run.Lost:
		return kit.NewBadge("Lost", kit.BadgeMuted)
	case run.Running():
		return kit.NewBadge("Running", kit.BadgeActive)
	case run.Failed:
		return kit.NewBadge("Failed", kit.BadgeDestructive)
	}
	return kit.NewBadge("Passed", kit.BadgeNeutral)
}

func checkBadge(state domain.CheckState) fyne.CanvasObject {
	switch state {
	case domain.CheckPass:
		return kit.NewBadge("pass", kit.BadgeNeutral)
	case domain.CheckFail:
		return kit.NewBadge("fail", kit.BadgeDestructive)
	case domain.CheckRunning:
		return kit.NewBadge("running", kit.BadgeActive)
	}
	return kit.NewBadge(strings.ReplaceAll(string(state), "_", " "), kit.BadgeMuted)
}

func checkCounts(run domain.VerifyRun) string {
	order := []domain.CheckState{domain.CheckPass, domain.CheckFail, domain.CheckRunning, domain.CheckPending, domain.CheckUnfinished, domain.CheckSkipped, domain.CheckNotConfigured}
	counts := map[domain.CheckState]int{}
	for _, c := range run.Checks {
		counts[c.State]++
	}
	var parts []string
	for _, state := range order {
		if n := counts[state]; n > 0 {
			parts = append(parts, fmt.Sprintf("%d %s", n, strings.ReplaceAll(string(state), "_", " ")))
		}
	}
	return strings.Join(parts, " · ")
}

func runNotice(run domain.VerifyRun) string {
	switch {
	case run.Lost:
		return "Verify run ended early: " + runTitle(run)
	case run.Failed:
		return "Verify failed: " + runTitle(run)
	}
	return "Verify passed: " + runTitle(run)
}

func (a *App) watchRuns(ctx context.Context) <-chan struct{} {
	done := make(chan struct{})
	if a.deps.Runs == nil {
		close(done)
		return done
	}
	go func() {
		defer close(done)
		err := a.deps.Runs.Watch(ctx, func(run domain.VerifyRun) {
			fyne.Do(func() { a.runChanged(run) })
		})
		if err != nil {
			fyne.Do(func() {
				a.runsErr = err
				if a.route.section == sectionChecks && !a.refresh() {
					a.scheduleRefresh()
				}
			})
		}
	}()
	return done
}

func (a *App) runChanged(run domain.VerifyRun) {
	if a.shell != nil && a.route.section == sectionChecks && (a.route.run == "" || a.route.run == run.ID) && !a.refresh() {
		a.scheduleRefresh()
	}
	if run.Running() || a.notifiedRuns[run.ID] {
		return
	}
	if a.notifiedRuns == nil {
		a.notifiedRuns = map[string]bool{}
	}
	a.notifiedRuns[run.ID] = true
	a.notify(runNotice(run))
}
