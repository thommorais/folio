package report

import (
	"encoding/json"
	"fmt"
	"strings"
	"time"
)

type Status string

const (
	Pass          Status = "pass"
	Fail          Status = "fail"
	NotConfigured Status = "not_configured"
	Skipped       Status = "skipped"
)

type Check struct {
	Name       string `json:"name"`
	Status     Status `json:"status"`
	Command    string `json:"command,omitempty"`
	Source     string `json:"source,omitempty"`
	ExitCode   *int   `json:"exit_code"`
	DurationMS int64  `json:"duration_ms"`
	Output     string `json:"output"`
	Scope      string `json:"scope,omitempty"`
	Reason     string `json:"reason,omitempty"`
}

type Measured struct {
	Checks []Check `json:"checks"`
}

type Judgment struct {
	Kind     string `json:"kind"`
	Verdict  string `json:"verdict"`
	Evidence string `json:"evidence,omitempty"`
}

type Report struct {
	Repo         string     `json:"repo"`
	Path         string     `json:"path,omitempty"`
	Goal         string     `json:"goal"`
	Stacks       []string   `json:"stacks"`
	ChangedFiles []string   `json:"changed_files"`
	Measured     Measured   `json:"measured"`
	Judgment     []Judgment `json:"judgment"`
	Notes        []string   `json:"notes,omitempty"`
}

func (r Report) JSON() ([]byte, error) {
	if r.Judgment == nil {
		r.Judgment = []Judgment{}
	}
	if r.Stacks == nil {
		r.Stacks = []string{}
	}
	if r.ChangedFiles == nil {
		r.ChangedFiles = []string{}
	}
	return json.MarshalIndent(r, "", "  ")
}

func (r Report) Failed() bool {
	for _, c := range r.Measured.Checks {
		if c.Status == Fail {
			return true
		}
	}
	return false
}

func (r Report) Text() string {
	var b strings.Builder
	if r.Goal != "" {
		fmt.Fprintf(&b, "Verify: %s\n", r.Goal)
	}
	if r.Path != "" {
		fmt.Fprintf(&b, "%s  %s\n\n", r.Repo, r.Path)
	} else {
		fmt.Fprintf(&b, "%s\n\n", r.Repo)
	}
	width := 0
	for _, c := range r.Measured.Checks {
		width = max(width, len(c.Name))
	}
	for _, c := range r.Measured.Checks {
		label := "--"
		if c.Status == Pass || c.Status == Fail {
			label = string(c.Status)
		}
		fmt.Fprintf(&b, "%-4s  %-*s  ", label, width, c.Name)
		switch c.Status {
		case NotConfigured:
			b.WriteString("not configured")
		case Skipped:
			fmt.Fprintf(&b, "skipped: %s", c.Reason)
		default:
			fmt.Fprintf(&b, "%s  (%s)  %s", c.Command, c.Source, duration(c.DurationMS))
			if c.Scope == "changed" {
				b.WriteString("  changed files only")
			}
		}
		b.WriteString("\n")
		if c.Status == Fail && c.Output != "" {
			for _, line := range strings.Split(c.Output, "\n") {
				fmt.Fprintf(&b, "      %s\n", line)
			}
		}
	}
	for _, j := range r.Judgment {
		fmt.Fprintf(&b, "\njudgment (%s): %s\n", j.Kind, j.Verdict)
	}
	for _, note := range r.Notes {
		fmt.Fprintf(&b, "\nnote: %s\n", note)
	}
	return b.String()
}

func duration(ms int64) string {
	d := time.Duration(ms) * time.Millisecond
	if d < time.Second {
		return fmt.Sprintf("%dms", ms)
	}
	return fmt.Sprintf("%.1fs", d.Seconds())
}
