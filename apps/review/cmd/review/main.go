package main

import (
	"bytes"
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"text/tabwriter"

	"github.com/spf13/cobra"
	"golang.org/x/term"

	"folio/review/internal/review"
	"folio/review/internal/snapshot"
	"folio/review/internal/store"
)

const (
	exitAccepted = 0
	exitOpen     = 1
	exitError    = 2
)

const localNote = "Decisions are stored in a local file in this version. An agent with shell access can write to the review file."

type exitCode int

func (c exitCode) Error() string { return "exit " + strconv.Itoa(int(c)) }

var validID = regexp.MustCompile(`^rv_[a-z0-9]+$`)

var newID = func() string {
	b := make([]byte, 6)
	rand.Read(b)
	return "rv_" + hex.EncodeToString(b)
}

var runVerify = func(ctx context.Context, dir string, goal string) ([]byte, int, error) {
	args := []string{"--format", "json", "--no-model"}
	if goal != "" {
		args = append(args, "--goal", goal)
	}
	cmd := exec.CommandContext(ctx, "folio-verify", args...)
	cmd.Dir = dir
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	err := cmd.Run()
	if exit, ok := errors.AsType[*exec.ExitError](err); ok {
		if exit.ExitCode() == 2 {
			return nil, 2, fmt.Errorf("folio-verify could not run: %s", strings.TrimSpace(stderr.String()))
		}
		return stdout.Bytes(), exit.ExitCode(), nil
	}
	if err != nil {
		return nil, -1, fmt.Errorf("folio-verify did not start: %w", err)
	}
	return stdout.Bytes(), 0, nil
}

func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr, term.IsTerminal(int(os.Stdin.Fd())) && term.IsTerminal(int(os.Stdout.Fd()))))
}

func run(args []string, stdout, stderr io.Writer, tty bool) int {
	var repo string
	root := &cobra.Command{
		Use:           "folio-review",
		Short:         "Review a change with two agents and a human decision",
		SilenceUsage:  true,
		SilenceErrors: true,
	}
	root.PersistentFlags().StringVar(&repo, "repo", ".", "repository to review")
	root.PersistentFlags().MarkHidden("repo")
	root.SetArgs(args)
	root.SetOut(stdout)
	root.SetErr(stderr)
	root.SetIn(stdin)
	root.AddCommand(startCommand(&repo), submitCommand(&repo), statusCommand(&repo), findingsCommand(&repo), commentsCommand(&repo),
		decideCommand(&repo, tty), discoverCommand(&repo), validateCommand(&repo), hookCommand(stdout), pluginCommand(stdout))

	err := root.Execute()
	if code, ok := errors.AsType[exitCode](err); ok {
		return int(code)
	}
	if err != nil {
		fmt.Fprintln(stderr, "folio-review:", err)
		return exitError
	}
	return exitAccepted
}

type location struct {
	repo string
	dir  string
}

func locate(ctx context.Context, repo string) (location, error) {
	cmd := exec.CommandContext(ctx, "git", "rev-parse", "--path-format=absolute", "--git-common-dir")
	cmd.Dir = repo
	out, err := cmd.Output()
	if err != nil {
		return location{}, fmt.Errorf("%s is not a git repository", repo)
	}
	return location{repo: repo, dir: filepath.Join(strings.TrimSpace(string(out)), "folio-review")}, nil
}

func (l location) store(id string) (*store.Store, error) {
	if !validID.MatchString(id) {
		return nil, fmt.Errorf("%q is not a review id", id)
	}
	return store.Open(filepath.Join(l.dir, id+".ndjson")), nil
}

func load(ctx context.Context, repo, id string) (*store.Store, store.Log, review.Review, error) {
	loc, err := locate(ctx, repo)
	if err != nil {
		return nil, store.Log{}, review.Review{}, err
	}
	st, err := loc.store(id)
	if err != nil {
		return nil, store.Log{}, review.Review{}, err
	}
	log, err := st.Read()
	if err != nil {
		return nil, store.Log{}, review.Review{}, err
	}
	if len(log.Events) == 0 {
		return nil, store.Log{}, review.Review{}, fmt.Errorf("review %s does not exist in this repository", id)
	}
	r, err := review.Fold(log.Events)
	return st, log, r, err
}

func record(st *store.Store, r review.Review, key, actor, action string, payload any) (store.Event, error) {
	data, err := json.Marshal(payload)
	if err != nil {
		return store.Event{}, err
	}
	e := store.Event{Seq: r.Revision + 1, Key: key, Actor: actor, Action: action, ExpectedRevision: r.Revision, Payload: data}
	if err := r.Check(e); err != nil {
		return store.Event{}, err
	}
	return st.Append(e)
}

type verifyReport struct {
	Passed   []string `json:"passed"`
	Failures []struct {
		Name    string `json:"name"`
		Package string `json:"package"`
	} `json:"failures"`
	NotConfigured []string `json:"not_configured"`
	Skipped       []struct {
		Name    string `json:"name"`
		Package string `json:"package"`
	} `json:"skipped"`
}

func label(pkg, name string) string {
	if pkg == "" {
		return name
	}
	return pkg + ":" + name
}

func (v verifyReport) verified(snap string) review.VerifiedPayload {
	p := review.VerifiedPayload{Snapshot: snap, Checks: map[string]string{}}
	for _, name := range v.Passed {
		p.Checks[name] = "pass"
		p.Required = append(p.Required, name)
	}
	for _, f := range v.Failures {
		name := label(f.Package, f.Name)
		p.Checks[name] = "fail"
		p.Required = append(p.Required, name)
	}
	for _, name := range v.NotConfigured {
		p.Checks[name] = "not_configured"
	}
	for _, s := range v.Skipped {
		p.Checks[label(s.Package, s.Name)] = "skipped"
	}
	slices.Sort(p.Required)
	return p
}

func startCommand(repo *string) *cobra.Command {
	var base, goal, ticket, plan string
	cmd := &cobra.Command{
		Use:   "start",
		Short: "Capture a snapshot, verify it with folio-verify, and open a review",
		Args:  cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			ctx := cmd.Context()
			loc, err := locate(ctx, *repo)
			if err != nil {
				return err
			}
			before, err := snapshot.Capture(ctx, *repo, base, snapshot.DefaultExclude)
			if err != nil {
				return err
			}
			out, _, err := runVerify(ctx, *repo, goal)
			if err != nil {
				return err
			}
			after, err := snapshot.Capture(ctx, *repo, base, snapshot.DefaultExclude)
			if err != nil {
				return err
			}
			if after.ID() != before.ID() {
				return fmt.Errorf("the code changed while folio-verify ran (%s became %s). Start the review again", before.ID(), after.ID())
			}
			var report verifyReport
			if err := json.Unmarshal(out, &report); err != nil {
				return fmt.Errorf("the folio-verify report is not valid JSON: %w", err)
			}

			id, snap := newID(), before.ID()
			reportPath := filepath.Join(loc.dir, id, "verify-"+snap+".json")
			if err := os.MkdirAll(filepath.Dir(reportPath), 0o700); err != nil {
				return err
			}
			if err := os.WriteFile(reportPath, out, 0o600); err != nil {
				return err
			}
			st, err := loc.store(id)
			if err != nil {
				return err
			}
			r, _ := review.Fold(nil)
			steps := []struct {
				key, action string
				payload     any
			}{
				{"start", review.Started, review.StartedPayload{Snapshot: snap, Base: before.Base, Head: before.Head, Excluded: before.Excluded, Goal: goal, Ticket: ticket, Plan: plan}},
				{"verify:" + snap, review.Verified, report.verified(snap)},
				{"evidence:" + snap, review.Evidenced, review.Evidence{ID: "ev_verify_" + snap, Snapshot: snap, Kind: "verify_run", Ref: reportPath}},
			}
			for _, s := range steps {
				if _, err := record(st, r, s.key, review.Tool, s.action, s.payload); err != nil {
					return err
				}
				log, err := st.Read()
				if err != nil {
					return err
				}
				if r, err = review.Fold(log.Events); err != nil {
					return err
				}
			}
			announce(ctx, *repo, id)
			status, _ := r.Status(snap)
			fmt.Fprintf(cmd.OutOrStdout(), "%s\nsnapshot: %s\nstatus: %s\n", id, snap, status)
			return nil
		},
	}
	cmd.Flags().StringVar(&base, "base", "", "commit the change starts from")
	cmd.Flags().StringVar(&goal, "goal", "", "one line: what the change does")
	cmd.Flags().StringVar(&ticket, "ticket", "", "folio ticket the review belongs to")
	cmd.Flags().StringVar(&plan, "plan", "", "folio plan the review belongs to")
	cmd.MarkFlagRequired("base")
	cmd.MarkFlagsMutuallyExclusive("ticket", "plan")
	return cmd
}

func submitCommand(repo *string) *cobra.Command {
	var as, file, key string
	var expected int
	cmd := &cobra.Command{
		Use:   "submit <review>",
		Short: "Record a finding, an assessment, a disposition or a sign-off from an agent",
		Args:  cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			actor := map[string]string{"a": review.AgentA, "b": review.AgentB}[as]
			if actor == "" {
				return errors.New("--as must be a or b")
			}
			var data []byte
			var err error
			if file == "-" {
				data, err = io.ReadAll(cmd.InOrStdin())
			} else {
				data, err = os.ReadFile(file)
			}
			if err != nil {
				return err
			}
			var in struct {
				Action  string          `json:"action"`
				Payload json.RawMessage `json:"payload"`
			}
			if err := json.Unmarshal(data, &in); err != nil {
				return fmt.Errorf("the submission is not valid JSON: %w", err)
			}
			if in.Action == review.Decided {
				return errors.New("an agent cannot record a decision. The human runs folio-review decide")
			}
			if key == "" {
				sum := sha256.Sum256(append([]byte(actor+"\x00"+in.Action+"\x00"), in.Payload...))
				key = "submit:" + hex.EncodeToString(sum[:8])
			}
			st, log, r, err := load(cmd.Context(), *repo, args[0])
			if err != nil {
				return err
			}
			e, ok := log.Find(key)
			if !ok {
				if expected != r.Revision {
					return &store.StaleError{Expected: expected, Current: r.Revision}
				}
				if e, err = record(st, r, key, actor, in.Action, in.Payload); err != nil {
					return err
				}
				announce(cmd.Context(), *repo, args[0])
			}
			fmt.Fprintf(cmd.OutOrStdout(), "%d\nrevision: %d\n", e.Seq, e.Seq)
			return nil
		},
	}
	cmd.Flags().StringVar(&as, "as", "", "the agent that submits: a or b")
	cmd.Flags().StringVar(&file, "file", "", `JSON file with {"action": ..., "payload": ...}; - reads stdin`)
	cmd.Flags().IntVar(&expected, "expected-revision", -1, "the revision you read; the submission is refused if the review moved on")
	cmd.Flags().StringVar(&key, "key", "", "idempotency key; defaults to a hash of the submission")
	cmd.MarkFlagRequired("as")
	cmd.MarkFlagRequired("file")
	cmd.MarkFlagRequired("expected-revision")
	return cmd
}

type statusReport struct {
	ID            string   `json:"id"`
	Status        string   `json:"status"`
	Revision      int      `json:"revision"`
	Snapshot      string   `json:"snapshot"`
	Live          string   `json:"live_snapshot"`
	Reasons       []string `json:"reasons,omitempty"`
	NotConfigured []string `json:"not_configured,omitempty"`
	Excluded      []string `json:"excluded,omitempty"`
	Notes         []string `json:"notes"`
}

func statusCommand(repo *string) *cobra.Command {
	var format string
	cmd := &cobra.Command{
		Use:   "status <review>",
		Short: "Show the review status and what it still needs. Exits 0 only when accepted",
		Args:  cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			ctx := cmd.Context()
			_, log, r, err := load(ctx, *repo, args[0])
			if err != nil {
				return err
			}
			live, err := snapshot.Capture(ctx, *repo, r.Start.Base, snapshot.DefaultExclude)
			if err != nil {
				return err
			}
			status, reasons := r.Status(live.ID())
			rep := statusReport{ID: args[0], Status: string(status), Revision: r.Revision, Snapshot: r.Snapshot, Live: live.ID(),
				Reasons: reasons, Excluded: r.Start.Excluded, Notes: []string{localNote}}
			if r.Verification != nil {
				for name, state := range r.Verification.Checks {
					if state == "not_configured" {
						rep.NotConfigured = append(rep.NotConfigured, name)
					}
				}
				slices.Sort(rep.NotConfigured)
			}
			if log.Truncated {
				rep.Notes = append(rep.Notes, "The last line of the review file was cut off and is ignored.")
			}
			if err := print(cmd.OutOrStdout(), format, rep, func(w io.Writer) {
				fmt.Fprintf(w, "%s  %s  revision %d\nsnapshot: %s\n", rep.ID, rep.Status, rep.Revision, rep.Snapshot)
				if rep.Live != rep.Snapshot {
					fmt.Fprintf(w, "live snapshot: %s\n", rep.Live)
				}
				for _, r := range rep.Reasons {
					fmt.Fprintln(w, "- "+r)
				}
				if len(rep.NotConfigured) > 0 {
					fmt.Fprintln(w, "not configured: "+strings.Join(rep.NotConfigured, ", "))
				}
				if len(rep.Excluded) > 0 {
					fmt.Fprintln(w, "excluded: "+strings.Join(rep.Excluded, ", "))
				}
				for _, n := range rep.Notes {
					fmt.Fprintln(w, "note: "+n)
				}
			}); err != nil {
				return err
			}
			if status == review.AcceptedConsensus || status == review.AcceptedOverride {
				return nil
			}
			return exitCode(exitOpen)
		},
	}
	cmd.Flags().StringVar(&format, "format", "text", "text or json")
	return cmd
}

type findingRow struct {
	ID       string            `json:"id"`
	State    string            `json:"state"`
	Severity string            `json:"severity"`
	Category string            `json:"category"`
	Location string            `json:"location"`
	Claim    string            `json:"claim"`
	Author   string            `json:"author"`
	Stances  map[string]string `json:"stances"`
}

func findingsCommand(repo *string) *cobra.Command {
	var format string
	var states []string
	cmd := &cobra.Command{
		Use:   "findings <review>",
		Short: "List the findings of a review",
		Args:  cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			_, _, r, err := load(cmd.Context(), *repo, args[0])
			if err != nil {
				return err
			}
			rows := []findingRow{}
			for _, f := range r.Findings {
				state := f.State()
				if len(states) > 0 && !slices.Contains(states, state) {
					continue
				}
				loc := f.Location.File
				if f.Location.Line > 0 {
					loc += ":" + strconv.Itoa(f.Location.Line)
				}
				stances := map[string]string{}
				for a, s := range f.Stances {
					stances[a] = string(s)
				}
				rows = append(rows, findingRow{ID: f.ID, State: state, Severity: f.Severity, Category: f.Category, Location: loc, Claim: f.Claim, Author: f.Author, Stances: stances})
			}
			return print(cmd.OutOrStdout(), format, rows, func(w io.Writer) {
				if len(rows) == 0 {
					fmt.Fprintln(w, "no findings")
					return
				}
				tw := tabwriter.NewWriter(w, 0, 0, 2, ' ', 0)
				fmt.Fprintln(tw, "ID\tSTATE\tSEVERITY\tLOCATION\tCLAIM")
				for _, row := range rows {
					fmt.Fprintf(tw, "%s\t%s\t%s\t%s\t%s\n", row.ID, row.State, row.Severity, row.Location, row.Claim)
				}
				tw.Flush()
			})
		},
	}
	cmd.Flags().StringVar(&format, "format", "text", "text or json")
	cmd.Flags().StringSliceVar(&states, "state", nil, "only these states: open, disputed, fixed, dismissed, accepted_risk, obsolete")
	return cmd
}

func print(w io.Writer, format string, v any, text func(io.Writer)) error {
	switch format {
	case "json":
		enc := json.NewEncoder(w)
		enc.SetEscapeHTML(false)
		return enc.Encode(v)
	case "text":
		text(w)
		return nil
	}
	return fmt.Errorf("--format must be text or json, not %q", format)
}
