package main

import (
	"cmp"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/signal"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"time"

	"github.com/spf13/cobra"
	"golang.org/x/term"

	events "folio/verify-events"
	"folio/verify/plugin"

	"folio/verify/internal/check"
	"folio/verify/internal/detect"
	"folio/verify/internal/folio"
	"folio/verify/internal/guard"
	"folio/verify/internal/live"
	"folio/verify/internal/llm"
	"folio/verify/internal/plan"
	"folio/verify/internal/profile"
	"folio/verify/internal/propose"
	"folio/verify/internal/report"
	"folio/verify/internal/setup"
	"folio/verify/internal/ui"
	"folio/verify/internal/workspace"
)

const (
	exitPassed = 0
	exitFailed = 1
	exitUsage  = 2
)

type usageError struct{ error }

func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr, term.IsTerminal(int(os.Stdout.Fd()))))
}

var newBackend = func(dir string) llm.Backend { return llm.NewClaude(dir) }

var newBrowser = func(toolDir string) ui.Browser { return ui.Playwright{ToolDir: toolDir} }

var cacheDir = os.UserCacheDir

var runFolio folio.Runner = folio.Exec

const folioTimeout = 30 * time.Second

const judgeTimeout = 2 * time.Minute

type pageRun struct {
	screenshot string
	url        string
}

func (p *pageRun) runner(dir string, timeout time.Duration) check.UIRunner {
	return func(ctx context.Context, s plan.Step) report.Check {
		cache, err := cacheDir()
		if err != nil {
			return report.Check{Name: string(s.Check), Status: report.Skipped, Reason: "no cache folder for screenshots: " + err.Error()}
		}
		p.screenshot, p.url = ui.ScreenshotPath(cache, dir, time.Now()), s.URL
		return ui.Run(ctx, ui.Options{
			Repo: dir, DevServer: s.Argv, URL: s.URL, Screenshot: p.screenshot, Timeout: timeout,
			Browser: newBrowser(filepath.Join(cache, "folio-verify", "node")),
		})
	}
}

func (p *pageRun) judge(ctx context.Context, backend llm.Backend, goal string, checks []report.Check) (*report.Judgment, string) {
	if p.screenshot == "" || goal == "" {
		return nil, ""
	}
	for _, c := range checks {
		if c.Name == string(profile.UI) && c.Status != report.Pass && c.Status != report.Fail {
			return nil, ""
		}
	}
	if _, err := os.Stat(p.screenshot); err != nil {
		return nil, ""
	}
	ctx, cancel := context.WithTimeout(ctx, judgeTimeout)
	defer cancel()
	verdict, err := backend.Judge(ctx, llm.JudgeRequest{Goal: goal, URL: p.url, Screenshot: p.screenshot})
	if err != nil {
		return nil, fmt.Sprintf("The UI judgment is not available: %v", err)
	}
	return &report.Judgment{Kind: "ui", Check: string(profile.UI), Verdict: verdict, Evidence: p.screenshot}, ""
}

const excerptTimeout = 2 * time.Minute

func excerpts(ctx context.Context, backend llm.Backend, checks []report.Check) ([]report.Judgment, []string) {
	judgments := make([]*report.Judgment, len(checks))
	notes := make([]string, len(checks))
	var wg sync.WaitGroup
	for i, c := range checks {
		if c.Status != report.Fail {
			continue
		}
		wg.Go(func() {
			ctx, cancel := context.WithTimeout(ctx, excerptTimeout)
			defer cancel()
			ex, err := backend.Excerpt(ctx, llm.ExcerptRequest{Check: c.Name, Command: c.Command, Output: c.Output})
			if err != nil {
				notes[i] = fmt.Sprintf("The failure excerpt for %s is not available: %v", label(c.Package, c.Name), err)
				return
			}
			judgments[i] = &report.Judgment{Kind: "failure", Check: c.Name, Package: c.Package, Verdict: ex.Summary, Lines: ex.Lines}
		})
	}
	wg.Wait()
	var outJudgments []report.Judgment
	var outNotes []string
	for i := range checks {
		if judgments[i] != nil {
			outJudgments = append(outJudgments, *judgments[i])
		}
		if notes[i] != "" {
			outNotes = append(outNotes, notes[i])
		}
	}
	return outJudgments, outNotes
}

const proposeTimeout = 5 * time.Minute

type gap struct {
	check string
	pkg   string
}

func gaps(checks []report.Check) []gap {
	var out []gap
	for _, c := range checks {
		if c.Status == report.NotConfigured && c.Name != string(profile.UI) {
			out = append(out, gap{c.Name, c.Package})
		}
	}
	return out
}

func gapNote(missing []gap, packaged bool) string {
	verb := "checks are"
	if len(missing) == 1 {
		verb = "check is"
	}
	byCheck := map[string][]string{}
	var names []string
	for _, g := range missing {
		if _, ok := byCheck[g.check]; !ok {
			names = append(names, g.check)
		}
		byCheck[g.check] = append(byCheck[g.check], cmp.Or(g.pkg, "."))
	}
	slices.Sort(names)
	parts := make([]string, len(names))
	for i, name := range names {
		parts[i] = name
		if packaged {
			parts[i] += " (" + strings.Join(byCheck[name], ", ") + ")"
		}
	}
	return fmt.Sprintf("%d %s not configured: %s. Run folio-verify with --propose to get proposed commands.", len(missing), verb, strings.Join(parts, ", "))
}

func label(pkg, name string) string {
	if pkg == "" {
		return name
	}
	return pkg + " " + name
}

type unit struct {
	pkg   string
	dir   string
	steps []plan.Step
	pages *pageRun
}

func units(dir string, changed []string, opts plan.Options) ([]unit, error) {
	pkgs := []string{""}
	ws, err := workspace.Load(dir)
	if err != nil {
		return nil, fmt.Errorf("workspace: %w", err)
	}
	if len(ws.Dirs()) > 0 {
		pkgs = append(pkgs, ws.Select(changed)...)
	}
	out := make([]unit, len(pkgs))
	for i, pkg := range pkgs {
		unitDir := filepath.Join(dir, filepath.FromSlash(pkg))
		p, err := profile.Load(unitDir)
		if err != nil {
			if pkg != "" {
				err = fmt.Errorf("%s: %w", pkg, err)
			}
			return nil, err
		}
		o := opts
		o.Changed = within(pkg, changed)
		out[i] = unit{pkg: pkg, dir: unitDir, steps: plan.Build(p, o), pages: &pageRun{}}
	}
	return out, nil
}

func testUnit(dir, file string) (unit, error) {
	abs, err := filepath.Abs(file)
	if err != nil {
		return unit{}, err
	}
	rel, err := filepath.Rel(dir, abs)
	if err != nil || rel == ".." || strings.HasPrefix(rel, ".."+string(filepath.Separator)) {
		return unit{}, fmt.Errorf("--test: %s is outside the repo", file)
	}
	info, err := os.Stat(abs)
	if err != nil {
		return unit{}, fmt.Errorf("--test: no such file: %s", file)
	}
	if info.IsDir() {
		return unit{}, fmt.Errorf("--test: %s is a directory. Give one test file", file)
	}
	rel = filepath.ToSlash(rel)
	ws, err := workspace.Load(dir)
	if err != nil {
		return unit{}, fmt.Errorf("workspace: %w", err)
	}
	pkg := ""
	if len(ws.Dirs()) > 0 {
		pkg = ws.Owner(rel)
	}
	unitDir := filepath.Join(dir, filepath.FromSlash(pkg))
	named := func(err error) error {
		if pkg == "" {
			return err
		}
		return fmt.Errorf("%s: %w", pkg, err)
	}
	p, err := profile.Load(unitDir)
	if err != nil {
		return unit{}, named(err)
	}
	s, err := plan.TestFile(p, unitDir, within(pkg, []string{rel})[0])
	if err != nil {
		return unit{}, named(err)
	}
	return unit{pkg: pkg, dir: unitDir, steps: []plan.Step{s}, pages: &pageRun{}}, nil
}

func within(pkg string, files []string) []string {
	if pkg == "" {
		return files
	}
	var out []string
	for _, f := range files {
		if rest, ok := strings.CutPrefix(filepath.ToSlash(f), pkg+"/"); ok {
			out = append(out, rest)
		}
	}
	return out
}

type packageObserver struct {
	inner check.Observer
	pkg   string
}

func (o packageObserver) CheckStarted(c report.Check) {
	c.Package = o.pkg
	o.inner.CheckStarted(c)
}

func (o packageObserver) CheckFinished(c report.Check) {
	c.Package = o.pkg
	o.inner.CheckFinished(c)
}

func proposals(ctx context.Context, backend llm.Backend, dir string, wanted, stacks []string, write bool) ([]report.Judgment, []string) {
	ctx, cancel := context.WithTimeout(ctx, proposeTimeout)
	defer cancel()
	raw, err := backend.Propose(ctx, llm.ProposeRequest{Checks: wanted, Stacks: stacks})
	if err != nil {
		return nil, []string{fmt.Sprintf("Proposals are not available: %v", err)}
	}
	kept, notes := propose.Ground(dir, wanted, raw)
	var judgments []report.Judgment
	for _, p := range kept {
		judgments = append(judgments, propose.Judgment(p))
	}
	if !write || len(kept) == 0 {
		return judgments, notes
	}
	written, skipped, err := propose.Write(dir, kept)
	notes = append(notes, skipped...)
	if err != nil {
		return judgments, append(notes, err.Error())
	}
	switch len(written) {
	case 0:
	case 1:
		notes = append(notes, fmt.Sprintf("Wrote the proposal for %s to %s. Run folio-verify again to run it.", written[0], profile.OverrideFile))
	default:
		notes = append(notes, fmt.Sprintf("Wrote the proposals for %s to %s. Run folio-verify again to run them.", strings.Join(written, ", "), profile.OverrideFile))
	}
	return judgments, notes
}

var stdin io.Reader = os.Stdin

func hookCommand(stdout io.Writer) *cobra.Command {
	cmd := &cobra.Command{Use: "hook", Short: "Claude Code hooks of the folio-verify plugin", Args: cobra.NoArgs}
	cmd.AddCommand(&cobra.Command{
		Use:   "pre-tool-use",
		Short: "Deny a Bash call that runs a check, and name the folio-verify command to run",
		Long: `Read a Claude Code PreToolUse event on stdin. When the event is a Bash call
that runs a lint, type, test or security check, print a deny decision that names
the folio-verify command to run. Print nothing for every other event, and when
FOLIO_VERIFY_INNER is 1.`,
		Args: cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			if os.Getenv("FOLIO_VERIFY_INNER") == "1" {
				return nil
			}
			var event struct {
				ToolName  string `json:"tool_name"`
				ToolInput struct {
					Command string `json:"command"`
				} `json:"tool_input"`
			}
			if err := json.NewDecoder(cmd.InOrStdin()).Decode(&event); err != nil || event.ToolName != "Bash" {
				return nil
			}
			reason, refused := guard.Check(event.ToolInput.Command)
			if !refused {
				return nil
			}
			type output struct {
				HookEventName            string `json:"hookEventName"`
				PermissionDecision       string `json:"permissionDecision"`
				PermissionDecisionReason string `json:"permissionDecisionReason"`
			}
			enc := json.NewEncoder(stdout)
			enc.SetEscapeHTML(false)
			return enc.Encode(struct {
				HookSpecificOutput output `json:"hookSpecificOutput"`
			}{output{"PreToolUse", "deny", reason}})
		},
	})
	return cmd
}

func pluginCommand(stdout io.Writer) *cobra.Command {
	cmd := &cobra.Command{Use: "plugin", Short: "Manage the folio-verify Claude Code plugin", Args: cobra.NoArgs}
	cmd.AddCommand(&cobra.Command{
		Use:   "install",
		Short: "Write the Claude Code plugin and load it in every new session",
		Long: `Write the Claude Code plugin that ships with this binary to the user config
folder, and add that folder to CLAUDE_CODE_PLUGIN_DIRS in the env block of the
Claude Code settings ($CLAUDE_CONFIG_DIR/settings.json, else
~/.claude/settings.json). Run it again after you update folio-verify.`,
		Args: cobra.NoArgs,
		RunE: func(*cobra.Command, []string) error {
			config, err := os.UserConfigDir()
			if err != nil {
				return err
			}
			dest := filepath.Join(config, "folio-verify", "plugin")
			if err := setup.Write(plugin.Files, dest); err != nil {
				return err
			}
			fmt.Fprintf(stdout, "Wrote the folio-verify plugin to %s.\n", dest)
			path, err := setup.SettingsPath()
			if err != nil {
				return err
			}
			changed, err := setup.Register(path, dest)
			if err != nil {
				return err
			}
			if changed {
				fmt.Fprintf(stdout, "Added it to CLAUDE_CODE_PLUGIN_DIRS in %s. New Claude Code sessions load it.\n", path)
			} else {
				fmt.Fprintf(stdout, "CLAUDE_CODE_PLUGIN_DIRS in %s already names it.\n", path)
			}
			return nil
		},
	})
	return cmd
}

func connect(off bool) (*live.Session, report.Desktop) {
	if off {
		return live.Off(), report.Desktop{Reason: "--no-desktop"}
	}
	path, err := events.SocketPath()
	if err != nil {
		return live.Off(), report.Desktop{Reason: err.Error()}
	}
	session := live.Dial(path)
	if !session.Connected() {
		return session, report.Desktop{Reason: "no desktop listening at " + path}
	}
	return session, report.Desktop{}
}

func run(args []string, stdout, stderr io.Writer, tty bool) int {
	var (
		repo        string
		goal        string
		scope       string
		skip        string
		changedOnly bool
		testFile    string
		timeout     time.Duration
		format      string
		full        bool
		failed      bool
		noDesktop   bool
		noModel     bool
		interpret   bool
		judgeUI     bool
		proposeOn   bool
		writeOn     bool
		target      folio.Target
	)
	root := &cobra.Command{
		Use:   "folio-verify",
		Short: "Verify a change with the repo's own tooling",
		Long: `Verify a change with the repo's own tooling and report measured results.

Checks come only from what the repo declares: package.json scripts, Makefile
and justfile targets, and tool configs. A check the repo does not configure is
reported as not_configured.

Model calls are disabled by default. --interpret adds failure explanations,
--judge-ui adds a visual judgment when --goal is set, and --propose asks for
commands for checks that are not configured. None changes the measured verdict.

At the root of a pnpm or npm workspace, folio-verify also checks each
workspace package that holds a changed file, and each package that depends
on one of them through package.json or a local go.mod replace. Each package
uses its own scripts, configs and .verify.yaml, and its checks carry its
path in package.

A .verify.yaml in the repo overrides what is discovered. A string command runs
through sh -c; a list runs as given. paths: true lets --changed-only pass the
changed files to a list command. skip: true turns a check off.

  checks:
    lint:
      run: make check
    types:
      run: [pnpm, exec, tsc, --noEmit]
    test:
      skip: true
  ui:
    dev_server: pnpm dev
    url: http://localhost:5173

The ui block turns on the UI check. If nothing answers at url, folio-verify
starts dev_server, waits for url, and opens it in Chrome through Playwright:
the repo's own Playwright, or playwright-core installed once into the user
cache. The check fails when url does not answer, answers 4xx or 5xx, or the
page throws an uncaught error. With --judge-ui and --goal, the installed Claude
Code reads the screenshot and writes what it sees in judgment.

--propose asks the installed Claude Code to read the repo with read-only tools
and propose a command for each check that is not configured. Each proposal
cites the files and lines it is based on, and goes in judgment with a
.verify.yaml snippet. Nothing runs or is written until you confirm it.
--write-proposals also adds the proposals to .verify.yaml, and keeps every
check the file already configures.

--test <file> runs only the test check, on one test file, in the workspace
package that holds the file. A _test.go file runs go test on its Go package.
Other files go to the test command of the package when it takes a file: a
vitest or jest script or config, or a .verify.yaml test check with paths: true.

--ticket or --plan writes a summary of the run as a work log on that folio
record, through the installed folio CLI and its login. --folio-project picks
the project; without it the folio CLI uses its own selection. A folio failure
becomes a note and never changes the exit code.

The JSON report is compact: the passed, not configured and skipped checks by
name, and every field only for a failed check. --full gives the full report.

Exit codes: 0 no check failed, 1 a check failed, 2 verify could not run.`,
		SilenceUsage:  true,
		SilenceErrors: true,
		Args:          cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			if format == "" {
				format = "json"
				if tty {
					format = "text"
				}
			}
			if target.Ticket != "" && target.Plan != "" {
				return usageError{errors.New("--ticket and --plan: give one of them, not both")}
			}
			if target.Project != "" && !target.Set() {
				return usageError{errors.New("--folio-project needs --ticket or --plan")}
			}
			proposeOn = proposeOn || writeOn
			if proposeOn && noModel {
				return usageError{errors.New("--propose and --write-proposals need the model, so they do not work with --no-model")}
			}
			if noModel && (interpret || judgeUI) {
				return usageError{errors.New("--interpret and --judge-ui do not work with --no-model")}
			}
			if format != "json" && format != "text" {
				return usageError{errors.New("--format must be json or text")}
			}
			if testFile != "" {
				switch {
				case scope != "":
					return usageError{errors.New("--test runs only the test check. Do not use it with --scope")}
				case skip != "":
					return usageError{errors.New("--test and --skip: --test runs only the test check, so do not give --skip")}
				case changedOnly:
					return usageError{errors.New("--test and --changed-only: give one of them, not both")}
				}
			}
			scoped, err := plan.ParseChecks(scope)
			if err != nil {
				return usageError{err}
			}
			skipped, err := plan.ParseChecks(skip)
			if err != nil {
				return usageError{err}
			}
			dir, err := filepath.Abs(repo)
			if err != nil {
				return usageError{err}
			}
			if info, err := os.Stat(dir); err != nil || !info.IsDir() {
				return usageError{fmt.Errorf("no such directory: %s", dir)}
			}

			r := report.Report{Repo: detect.RepoKey(dir), Path: detect.RepoPath(dir), Goal: goal}
			for _, s := range detect.Stacks(dir) {
				r.Stacks = append(r.Stacks, string(s))
			}
			changed, err := detect.ChangedFiles(dir)
			if err != nil {
				if changedOnly {
					return usageError{fmt.Errorf("--changed-only needs a git repository: %w", err)}
				}
				r.Notes = append(r.Notes, err.Error())
			}
			r.ChangedFiles = changed

			var all []unit
			if testFile != "" {
				u, err := testUnit(dir, testFile)
				if err != nil {
					return usageError{err}
				}
				all = []unit{u}
			} else {
				all, err = units(dir, changed, plan.Options{Scope: scoped, Skip: skipped, ChangedOnly: changedOnly})
				if err != nil {
					return usageError{err}
				}
			}
			var initial []report.Check
			for _, u := range all {
				for _, c := range check.Initial(u.steps) {
					c.Package = u.pkg
					initial = append(initial, c)
				}
			}
			session, desktop := connect(noDesktop)
			session.Start(r, initial)
			ctx, stop := signal.NotifyContext(cmd.Context(), os.Interrupt)
			defer stop()
			for _, u := range all {
				for _, c := range check.Run(ctx, u.dir, u.steps, timeout, packageObserver{session, u.pkg}, u.pages.runner(u.dir, timeout)) {
					c.Package = u.pkg
					r.Measured.Checks = append(r.Measured.Checks, c)
				}
			}
			failed = r.Failed()
			judged := func(js []report.Judgment, notes []string) {
				for _, j := range js {
					session.Judged(j)
				}
				r.Judgment = append(r.Judgment, js...)
				r.Notes = append(r.Notes, notes...)
			}
			if failed && interpret {
				judged(excerpts(ctx, newBackend(dir), r.Measured.Checks))
			}
			if judgeUI {
				for _, u := range all {
					var own []report.Check
					for _, c := range r.Measured.Checks {
						if c.Package == u.pkg {
							own = append(own, c)
						}
					}
					j, note := u.pages.judge(ctx, newBackend(u.dir), goal, own)
					if j != nil {
						j.Package = u.pkg
						judged([]report.Judgment{*j}, nil)
					}
					if note != "" {
						r.Notes = append(r.Notes, note)
					}
				}
			}
			if missing := gaps(r.Measured.Checks); len(missing) > 0 {
				if proposeOn {
					for _, u := range all {
						var wanted []string
						for _, g := range missing {
							if g.pkg == u.pkg {
								wanted = append(wanted, g.check)
							}
						}
						if len(wanted) == 0 {
							continue
						}
						var stacks []string
						for _, st := range detect.Stacks(u.dir) {
							stacks = append(stacks, string(st))
						}
						js, notes := proposals(ctx, newBackend(u.dir), u.dir, wanted, stacks, writeOn)
						for i := range js {
							js[i].Package = u.pkg
						}
						for i := range notes {
							if u.pkg != "" {
								notes[i] = u.pkg + ": " + notes[i]
							}
						}
						judged(js, notes)
					}
				} else {
					r.Notes = append(r.Notes, gapNote(missing, len(all) > 1))
				}
			}
			session.Finish(failed)
			if desktop.Reason == "" && !session.Connected() {
				desktop.Reason = "the desktop stopped receiving during the run"
			}
			desktop.Connected = session.Connected()
			r.Desktop = &desktop
			if target.Set() {
				logCtx, cancel := context.WithTimeout(context.Background(), folioTimeout)
				r.Notes = append(r.Notes, folio.Log(logCtx, target, folio.Body(r), runFolio))
				cancel()
			}

			if format == "text" {
				_, err = io.WriteString(stdout, r.Text())
				return err
			}
			compose := r.Compact
			if full {
				compose = r.JSON
			}
			raw, err := compose()
			if err != nil {
				return err
			}
			_, err = fmt.Fprintf(stdout, "%s\n", raw)
			return err
		},
	}
	root.CompletionOptions.DisableDefaultCmd = true
	root.AddCommand(pluginCommand(stdout), hookCommand(stdout))
	root.SetIn(stdin)
	root.SetArgs(args)
	root.SetOut(stdout)
	root.SetErr(stderr)
	flags := root.Flags()
	flags.StringVar(&repo, "repo", ".", "path to the repo")
	flags.StringVar(&goal, "goal", "", "short description of what was built")
	flags.StringVar(&scope, "scope", "", "comma list of checks to run: types, lint, test, ui, security")
	flags.StringVar(&skip, "skip", "", "comma list of checks to leave out")
	flags.BoolVar(&changedOnly, "changed-only", false, "limit checks to changed files where the repo's tool takes file paths")
	flags.StringVar(&testFile, "test", "", "run only the test check, on this one test file")
	flags.DurationVar(&timeout, "timeout", 10*time.Minute, "timeout for each check")
	flags.StringVar(&format, "format", "", "json or text (default text on a terminal, json otherwise)")
	flags.BoolVar(&full, "full", false, "with --format json, give every field of every check, not only the failures")
	flags.BoolVar(&noDesktop, "no-desktop", false, "do not stream progress to the folio desktop app")
	flags.BoolVar(&noModel, "no-model", false, "reject options that request model calls")
	flags.BoolVar(&interpret, "interpret", false, "ask the model to explain failed checks")
	flags.BoolVar(&judgeUI, "judge-ui", false, "ask the model to judge the UI screenshot against --goal")
	flags.BoolVar(&proposeOn, "propose", false, "ask the model to read the repo and propose commands for checks that are not configured")
	flags.StringVar(&target.Ticket, "ticket", "", "write the run log to this folio ticket")
	flags.StringVar(&target.Plan, "plan", "", "write the run log to this folio plan")
	flags.StringVar(&target.Project, "folio-project", "", "folio project for --ticket or --plan (default: the folio CLI's selection)")
	flags.BoolVar(&writeOn, "write-proposals", false, "like --propose, and also write the proposals to .verify.yaml")

	if err := root.ExecuteContext(context.Background()); err != nil {
		fmt.Fprintf(stderr, "folio-verify: %v\n", err)
		return exitUsage
	}
	if failed {
		return exitFailed
	}
	return exitPassed
}
