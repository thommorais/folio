package report

import (
	"encoding/json"
	"fmt"
	"strings"
	"time"

	events "folio/verify-events"
)

type Status = events.Status

const (
	Pass          = events.Pass
	Fail          = events.Fail
	NotConfigured = events.NotConfigured
	Skipped       = events.Skipped
)

type Check = events.Check

type Judgment = events.Judgment

type Measured struct {
	Checks []Check `json:"checks"`
}

type Desktop struct {
	Connected bool   `json:"connected"`
	Reason    string `json:"reason,omitempty"`
}

type Report struct {
	Repo         string     `json:"repo"`
	Path         string     `json:"path,omitempty"`
	Goal         string     `json:"goal"`
	Stacks       []string   `json:"stacks"`
	ChangedFiles []string   `json:"changed_files"`
	Measured     Measured   `json:"measured"`
	Judgment     []Judgment `json:"judgment"`
	Desktop      *Desktop   `json:"desktop,omitempty"`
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

type skip struct {
	Check  string `json:"check"`
	Reason string `json:"reason,omitempty"`
}

type compact struct {
	Failed        bool       `json:"failed"`
	Passed        []string   `json:"passed,omitempty"`
	Failures      []Check    `json:"failures,omitempty"`
	NotConfigured []string   `json:"not_configured,omitempty"`
	Skipped       []skip     `json:"skipped,omitempty"`
	Judgment      []Judgment `json:"judgment,omitempty"`
	Notes         []string   `json:"notes,omitempty"`
}

func (r Report) Compact() ([]byte, error) {
	c := compact{Failed: r.Failed(), Judgment: r.Judgment, Notes: r.Notes}
	for _, check := range r.Measured.Checks {
		label := check.Name
		if check.Package != "" {
			label = check.Package + ":" + check.Name
		}
		switch check.Status {
		case Pass:
			c.Passed = append(c.Passed, label)
		case Fail:
			c.Failures = append(c.Failures, check)
		case NotConfigured:
			c.NotConfigured = append(c.NotConfigured, label)
		default:
			c.Skipped = append(c.Skipped, skip{label, check.Reason})
		}
	}
	return json.Marshal(c)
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
	packaged := false
	for _, c := range r.Measured.Checks {
		packaged = packaged || c.Package != ""
	}
	group := "\x00"
	for _, c := range r.Measured.Checks {
		if packaged && c.Package != group {
			group = c.Package
			if group == "" {
				b.WriteString(".\n")
			} else {
				fmt.Fprintf(&b, "\n%s\n", group)
			}
		}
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
			fmt.Fprintf(&b, "%s  (%s)  %s", c.Command, c.Source, Duration(c.DurationMS))
			switch c.Scope {
			case "changed":
				b.WriteString("  changed files only")
			case "file":
				b.WriteString("  one test file")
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
		label := j.Kind
		if j.Check != "" {
			label += ", " + strings.TrimSpace(j.Package+" "+j.Check)
		}
		fmt.Fprintf(&b, "\njudgment (%s): %s\n", label, j.Verdict)
		for _, line := range j.Lines {
			fmt.Fprintf(&b, "      %s\n", line)
		}
		if j.Evidence != "" {
			fmt.Fprintf(&b, "      evidence: %s\n", j.Evidence)
		}
	}
	for _, note := range r.Notes {
		fmt.Fprintf(&b, "\nnote: %s\n", note)
	}
	if r.Desktop != nil {
		if r.Desktop.Connected {
			b.WriteString("\ndesktop: streamed to the folio desktop app\n")
		} else {
			fmt.Fprintf(&b, "\ndesktop: not connected, %s\n", r.Desktop.Reason)
		}
	}
	return b.String()
}

func Duration(ms int64) string {
	d := time.Duration(ms) * time.Millisecond
	if d < time.Second {
		return fmt.Sprintf("%dms", ms)
	}
	return fmt.Sprintf("%.1fs", d.Seconds())
}
