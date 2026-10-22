package plan

import (
	"fmt"
	"path/filepath"
	"slices"
	"strings"

	"folio/verify/internal/profile"
)

type Status string

const (
	Pending       Status = "pending"
	NotConfigured Status = "not_configured"
	Skipped       Status = "skipped"
)

type Step struct {
	Check       profile.Check
	Status      Status
	Argv        []string
	Source      string
	Reason      string
	ChangedOnly bool
}

type Options struct {
	Scope       []profile.Check
	Skip        []profile.Check
	ChangedOnly bool
	Changed     []string
}

var pathExtensions = []string{".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx", ".mts", ".cts"}

func Build(p profile.Profile, o Options) []Step {
	checks := o.Scope
	if len(checks) == 0 {
		checks = profile.Checks
	}
	var steps []Step
	for _, check := range checks {
		steps = append(steps, stepFor(p, o, check))
	}
	return steps
}

func stepFor(p profile.Profile, o Options, check profile.Check) Step {
	if slices.Contains(o.Skip, check) {
		return Step{Check: check, Status: Skipped, Reason: "--skip"}
	}
	if check == profile.UI && p.UI != nil {
		return Step{Check: check, Status: Skipped, Source: p.UI.Source, Reason: "the UI check is not built yet; .verify.yaml declares its dev server"}
	}
	entry, ok := p.Entry(check)
	if !ok {
		return Step{Check: check, Status: NotConfigured}
	}
	if entry.Skip {
		return Step{Check: check, Status: Skipped, Source: entry.Source, Reason: entry.Source}
	}
	s := Step{Check: check, Status: Pending, Argv: entry.Argv, Source: entry.Source}
	if !o.ChangedOnly {
		return s
	}
	if !entry.Paths {
		s.Reason = "the command does not take file paths, so it ran on the whole repo"
		return s
	}
	var files []string
	for _, f := range o.Changed {
		if slices.Contains(pathExtensions, filepath.Ext(f)) {
			files = append(files, f)
		}
	}
	if len(files) == 0 {
		return Step{Check: check, Status: Skipped, Source: entry.Source, Reason: "no changed files this check covers"}
	}
	argv := slices.Clone(entry.Argv)
	if argv[len(argv)-1] == "." {
		argv = argv[:len(argv)-1]
	}
	s.Argv = append(argv, files...)
	s.ChangedOnly = true
	return s
}

func ParseChecks(list string) ([]profile.Check, error) {
	var out []profile.Check
	for _, part := range strings.Split(list, ",") {
		name := profile.Check(strings.TrimSpace(part))
		if name == "" {
			continue
		}
		if !slices.Contains(profile.Checks, name) {
			names := make([]string, len(profile.Checks))
			for i, c := range profile.Checks {
				names[i] = string(c)
			}
			return nil, fmt.Errorf("unknown check %q; use %s", name, strings.Join(names, ", "))
		}
		out = append(out, name)
	}
	return out, nil
}
