package folio

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"os/exec"
	"strings"

	"folio/verify/internal/report"
)

type Target struct {
	Ticket  string
	Plan    string
	Project string
}

func (t Target) Set() bool { return t.Ticket != "" || t.Plan != "" }

func (t Target) name() string {
	if t.Ticket != "" {
		return "ticket " + t.Ticket
	}
	return "plan " + t.Plan
}

type Runner func(ctx context.Context, argv []string, stdin string) (stdout, stderr string, code int, err error)

func Log(ctx context.Context, t Target, body string, run Runner) string {
	argv := []string{"folio", "worklog", "write", "-"}
	if t.Ticket != "" {
		argv = append(argv, "--ticket", t.Ticket)
	} else {
		argv = append(argv, "--plan", t.Plan)
	}
	if t.Project != "" {
		argv = append(argv, "--project", t.Project)
	}
	stdout, stderr, code, err := run(ctx, argv, body)
	stderr = strings.TrimSpace(stderr)
	switch {
	case errors.Is(err, exec.ErrNotFound):
		return "folio is not installed, so the run log was not written."
	case err == nil && code == 0:
		id, _, _ := strings.Cut(strings.TrimSpace(stdout), "\n")
		return fmt.Sprintf("Wrote the run log to %s as work log %s.", t.name(), id)
	case code == 2:
		return "folio needs a login, so the run log was not written. Run folio login."
	case code == 3:
		return fmt.Sprintf("folio did not find %s, so the run log was not written.", t.name())
	case code == 4:
		return "folio refused the run log as invalid. This is a folio-verify bug: " + stderr
	}
	reason := stderr
	if reason == "" && err != nil {
		reason = err.Error()
	}
	return "folio is not available, so the run log was not written: " + reason
}

func Exec(ctx context.Context, argv []string, stdin string) (string, string, int, error) {
	cmd := exec.CommandContext(ctx, argv[0], argv[1:]...)
	cmd.Stdin = strings.NewReader(stdin)
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	err := cmd.Run()
	var exit *exec.ExitError
	if errors.As(err, &exit) {
		return stdout.String(), stderr.String(), exit.ExitCode(), nil
	}
	if err != nil {
		return stdout.String(), stderr.String(), -1, err
	}
	return stdout.String(), stderr.String(), 0, nil
}

func Body(r report.Report) string {
	var b strings.Builder
	failed := 0
	for _, c := range r.Measured.Checks {
		if c.Status == report.Fail {
			failed++
		}
	}
	switch failed {
	case 0:
		b.WriteString("## folio-verify: no check failed\n\n")
	case 1:
		b.WriteString("## folio-verify: 1 check failed\n\n")
	default:
		fmt.Fprintf(&b, "## folio-verify: %d checks failed\n\n", failed)
	}
	if r.Goal != "" {
		fmt.Fprintf(&b, "- Goal: %s\n", r.Goal)
	}
	if r.Path != "" {
		fmt.Fprintf(&b, "- Repo: `%s` `%s`\n", r.Repo, r.Path)
	} else {
		fmt.Fprintf(&b, "- Repo: `%s`\n", r.Repo)
	}
	for _, c := range r.Measured.Checks {
		name := "`" + c.Name + "`"
		if c.Package != "" {
			name += " in `" + c.Package + "`"
		}
		switch c.Status {
		case report.NotConfigured:
			fmt.Fprintf(&b, "- not configured %s\n", name)
		case report.Skipped:
			fmt.Fprintf(&b, "- skipped %s: %s\n", name, c.Reason)
		default:
			facts := []string{}
			if c.ExitCode != nil && *c.ExitCode != 0 {
				facts = append(facts, fmt.Sprintf("exit %d", *c.ExitCode))
			}
			facts = append(facts, report.Duration(c.DurationMS))
			fmt.Fprintf(&b, "- %s %s: `%s` (%s), %s\n", c.Status, name, c.Command, c.Source, strings.Join(facts, ", "))
		}
	}
	if len(r.Judgment) > 0 {
		b.WriteString("\n## Judgment\n\n")
		for _, j := range r.Judgment {
			label := j.Kind
			if j.Check != "" {
				label += ", " + j.Check
			}
			if j.Package != "" {
				label += " in " + j.Package
			}
			fmt.Fprintf(&b, "- %s: %s", label, j.Verdict)
			if j.Evidence != "" {
				fmt.Fprintf(&b, " Evidence: `%s`", j.Evidence)
			}
			b.WriteString("\n")
		}
	}
	return b.String()
}
