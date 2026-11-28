package domain

import "time"

type CheckState string

const (
	CheckPending       CheckState = "pending"
	CheckRunning       CheckState = "running"
	CheckPass          CheckState = "pass"
	CheckFail          CheckState = "fail"
	CheckNotConfigured CheckState = "not_configured"
	CheckSkipped       CheckState = "skipped"
	CheckUnfinished    CheckState = "unfinished"
)

type VerifyCheck struct {
	Name     string
	Package  string
	State    CheckState
	Command  string
	Source   string
	ExitCode *int
	Duration time.Duration
	Output   string
	Scope    string
	Reason   string
}

type RunJudgment struct {
	Kind     string
	Check    string
	Package  string
	Verdict  string
	Lines    []string
	Evidence string
}

type VerifyRun struct {
	ID         string
	Repo       string
	Path       string
	Goal       string
	StartedAt  time.Time
	FinishedAt time.Time
	Checks     []VerifyCheck
	Judgments  []RunJudgment
	Finished   bool
	Failed     bool
	Lost       bool
}

type RunUpdateKind string

const (
	RunStarted    RunUpdateKind = "run_started"
	CheckStarted  RunUpdateKind = "check_started"
	CheckFinished RunUpdateKind = "check_finished"
	Judged        RunUpdateKind = "judgment"
	RunFinished   RunUpdateKind = "run_finished"
	RunLost       RunUpdateKind = "run_lost"
)

type RunUpdate struct {
	Kind     RunUpdateKind
	RunID    string
	At       time.Time
	Repo     string
	Path     string
	Goal     string
	Checks   []VerifyCheck
	Check    *VerifyCheck
	Judgment *RunJudgment
	Failed   bool
}

func (r VerifyRun) Running() bool { return !r.Finished && !r.Lost }

func (r *VerifyRun) Apply(u RunUpdate) {
	switch u.Kind {
	case RunStarted:
		r.ID, r.Repo, r.Path, r.Goal, r.StartedAt = u.RunID, u.Repo, u.Path, u.Goal, u.At
		r.Checks = append([]VerifyCheck(nil), u.Checks...)
	case CheckStarted, CheckFinished:
		if u.Check != nil {
			r.setCheck(*u.Check)
		}
	case Judged:
		if u.Judgment != nil {
			r.Judgments = append(r.Judgments, *u.Judgment)
		}
	case RunFinished:
		r.Finished, r.Failed, r.FinishedAt = true, u.Failed, u.At
	case RunLost:
		r.Lost, r.FinishedAt = true, u.At
		for i := range r.Checks {
			if r.Checks[i].State == CheckPending || r.Checks[i].State == CheckRunning {
				r.Checks[i].State = CheckUnfinished
			}
		}
	}
}

func (r *VerifyRun) setCheck(c VerifyCheck) {
	for i := range r.Checks {
		if r.Checks[i].Name == c.Name && r.Checks[i].Package == c.Package {
			r.Checks[i] = c
			return
		}
	}
	r.Checks = append(r.Checks, c)
}
