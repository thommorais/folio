package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"os/signal"
	"path/filepath"
	"time"

	"github.com/spf13/cobra"
	"golang.org/x/term"

	events "folio/verify-events"

	"folio/verify/internal/check"
	"folio/verify/internal/detect"
	"folio/verify/internal/live"
	"folio/verify/internal/plan"
	"folio/verify/internal/profile"
	"folio/verify/internal/report"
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
		timeout     time.Duration
		format      string
		failed      bool
		noDesktop   bool
	)
	root := &cobra.Command{
		Use:   "folio-verify",
		Short: "Verify a change with the repo's own tooling",
		Long: `Verify a change with the repo's own tooling and report measured results.

Checks come only from what the repo declares: package.json scripts, Makefile
and justfile targets, and tool configs. A check the repo does not configure is
reported as not_configured.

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
			if format != "json" && format != "text" {
				return usageError{errors.New("--format must be json or text")}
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

			repoProfile, err := profile.Load(dir)
			if err != nil {
				return usageError{err}
			}
			steps := plan.Build(repoProfile, plan.Options{Scope: scoped, Skip: skipped, ChangedOnly: changedOnly, Changed: changed})
			session, desktop := connect(noDesktop)
			session.Start(r, check.Initial(steps))
			ctx, stop := signal.NotifyContext(cmd.Context(), os.Interrupt)
			defer stop()
			r.Measured.Checks = check.Run(ctx, dir, steps, timeout, session)
			failed = r.Failed()
			session.Finish(failed)
			if desktop.Reason == "" && !session.Connected() {
				desktop.Reason = "the desktop stopped receiving during the run"
			}
			desktop.Connected = session.Connected()
			r.Desktop = &desktop

			if format == "text" {
				_, err = io.WriteString(stdout, r.Text())
				return err
			}
			raw, err := r.JSON()
			if err != nil {
				return err
			}
			_, err = fmt.Fprintf(stdout, "%s\n", raw)
			return err
		},
	}
	root.SetArgs(args)
	root.SetOut(stdout)
	root.SetErr(stderr)
	flags := root.Flags()
	flags.StringVar(&repo, "repo", ".", "path to the repo")
	flags.StringVar(&goal, "goal", "", "short description of what was built")
	flags.StringVar(&scope, "scope", "", "comma list of checks to run: types, lint, test, ui, security")
	flags.StringVar(&skip, "skip", "", "comma list of checks to leave out")
	flags.BoolVar(&changedOnly, "changed-only", false, "limit checks to changed files where the repo's tool takes file paths")
	flags.DurationVar(&timeout, "timeout", 10*time.Minute, "timeout for each check")
	flags.StringVar(&format, "format", "", "json or text (default text on a terminal, json otherwise)")
	flags.BoolVar(&noDesktop, "no-desktop", false, "do not stream progress to the folio desktop app")

	if err := root.ExecuteContext(context.Background()); err != nil {
		fmt.Fprintf(stderr, "folio-verify: %v\n", err)
		return exitUsage
	}
	if failed {
		return exitFailed
	}
	return exitPassed
}
