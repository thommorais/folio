package main

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"os"
	"path/filepath"
	"strconv"

	"github.com/spf13/cobra"

	"folio/review/internal/llm"
	"folio/review/internal/review"
	"folio/review/internal/snapshot"
	"folio/review/internal/store"
)

var newBackend = func() llm.Backend { return llm.NewClaude() }

var copies = func() (string, error) {
	dir, err := os.UserCacheDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(dir, "folio-review"), nil
}

type workspace struct {
	dir       string
	diff      string
	untracked []string
}

func prepare(ctx context.Context, repo, id string, r review.Review) (workspace, func(), error) {
	live, err := snapshot.Capture(ctx, repo, r.Start.Base, snapshot.DefaultExclude)
	if err != nil {
		return workspace{}, nil, err
	}
	if live.ID() != r.Snapshot {
		return workspace{}, nil, fmt.Errorf("the code changed since snapshot %s (now %s). Start a new review", r.Snapshot, live.ID())
	}
	diff, err := snapshot.Diff(ctx, repo, r.Start.Base, snapshot.DefaultExclude)
	if err != nil {
		return workspace{}, nil, err
	}
	root, err := copies()
	if err != nil {
		return workspace{}, nil, err
	}
	if err := os.MkdirAll(root, 0o700); err != nil {
		return workspace{}, nil, err
	}
	dir, err := os.MkdirTemp(root, id+"-")
	if err != nil {
		return workspace{}, nil, err
	}
	done := func() { os.RemoveAll(dir) }
	if err := snapshot.Copy(ctx, repo, live, dir, snapshot.DefaultExclude); err != nil {
		done()
		return workspace{}, nil, err
	}
	w := workspace{dir: dir, diff: diff}
	for _, f := range live.Untracked {
		w.untracked = append(w.untracked, f.Path)
	}
	return w, done, nil
}

func onlyB(stage, as string) error {
	if as != "b" {
		return fmt.Errorf("%s runs only with --as b in this version. Agent A records its findings with folio-review submit", stage)
	}
	return nil
}

func commit(st *store.Store, key, actor, action string, payload any) error {
	log, err := st.Read()
	if err != nil {
		return err
	}
	if _, ok := log.Find(key); ok {
		return nil
	}
	r, err := review.Fold(log.Events)
	if err != nil {
		return err
	}
	_, err = record(st, r, key, actor, action, payload)
	return err
}

func citations(in []llm.Citation) []review.Citation {
	var out []review.Citation
	for _, c := range in {
		out = append(out, review.Citation{File: c.File, Line: c.Line, Text: c.Text})
	}
	return out
}

func claim(f *review.Finding) llm.Claim {
	return llm.Claim{ID: f.ID, Claim: f.Claim, Trigger: f.Trigger, Impact: f.Impact, File: f.Location.File, Line: f.Location.Line}
}

func discoverCommand(repo *string) *cobra.Command {
	var as string
	cmd := &cobra.Command{
		Use:   "discover <review>",
		Short: "Run Agent B on a copy of the snapshot. B does not see the findings of A",
		Args:  cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			if err := onlyB("discover", as); err != nil {
				return err
			}
			ctx := cmd.Context()
			st, _, r, err := load(ctx, *repo, args[0])
			if err != nil {
				return err
			}
			if r.Discoveries[review.AgentB].Snapshot == r.Snapshot {
				return fmt.Errorf("%s already ran discover on %s", review.AgentB, r.Snapshot)
			}
			w, done, err := prepare(ctx, *repo, args[0], r)
			if err != nil {
				return err
			}
			defer done()
			var verification string
			for _, ev := range r.Evidence {
				if ev.Kind == "verify_run" && ev.Snapshot == r.Snapshot {
					data, err := os.ReadFile(ev.Ref)
					if err != nil {
						return fmt.Errorf("the folio-verify report of %s: %w", r.Snapshot, err)
					}
					verification = string(data)
				}
			}

			found, run, err := newBackend().Discover(ctx, llm.DiscoverRequest{Dir: w.dir, Goal: r.Start.Goal, Snapshot: r.Snapshot, Base: r.Start.Base,
				Head: r.Start.Head, Diff: w.diff, Verification: verification, Untracked: w.untracked, Excluded: r.Start.Excluded})
			if err != nil {
				return err
			}
			for _, f := range found {
				sum := sha256.Sum256([]byte(f.Claim + "\x00" + f.Location.File + "\x00" + strconv.Itoa(f.Location.Line)))
				id := "b_" + hex.EncodeToString(sum[:4])
				payload := review.Finding{ID: id, Snapshot: r.Snapshot, Category: f.Category, Severity: f.Severity, Claim: f.Claim, Trigger: f.Trigger, Impact: f.Impact,
					Location: review.Location{File: f.Location.File, Symbol: f.Location.Symbol, Line: f.Location.Line}, Citations: citations(f.Citations)}
				if err := commit(st, "discover:"+r.Snapshot+":"+id, review.AgentB, review.Submitted, payload); err != nil {
					return err
				}
			}
			if _, _, r, err = load(ctx, *repo, args[0]); err != nil {
				return err
			}
			ids := []string{}
			for _, f := range r.Findings {
				if f.Author == review.AgentB && f.Snapshot == r.Snapshot {
					ids = append(ids, f.ID)
				}
			}
			payload := review.DiscoveryPayload{Snapshot: r.Snapshot, Findings: ids, Run: review.Run(run)}
			if err := commit(st, "discovered:"+r.Snapshot, review.AgentB, review.Discovered, payload); err != nil {
				return err
			}
			announce(ctx, *repo, args[0])
			out := cmd.OutOrStdout()
			fmt.Fprintf(out, "%s found %d findings on %s\n", review.AgentB, len(ids), r.Snapshot)
			for _, id := range ids {
				f := r.Finding(id)
				fmt.Fprintf(out, "- %s  %s  %s:%d  %s\n", f.ID, f.Severity, f.Location.File, f.Location.Line, f.Claim)
			}
			return nil
		},
	}
	cmd.Flags().StringVar(&as, "as", "", "the agent that runs: b")
	cmd.MarkFlagRequired("as")
	return cmd
}

func validateCommand(repo *string) *cobra.Command {
	var as string
	cmd := &cobra.Command{
		Use:   "validate <review>",
		Short: "Show the findings of A to Agent B and record its stance on each. Needs discover first",
		Args:  cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			if err := onlyB("validate", as); err != nil {
				return err
			}
			ctx := cmd.Context()
			st, _, r, err := load(ctx, *repo, args[0])
			if err != nil {
				return err
			}
			if r.Discoveries[review.AgentB].Snapshot != r.Snapshot {
				return fmt.Errorf("%s has not run discover on %s. Run folio-review discover %s --as b first", review.AgentB, r.Snapshot, args[0])
			}
			var pending, own []llm.Claim
			for _, f := range r.Findings {
				switch {
				case f.Author == review.AgentB:
					own = append(own, claim(f))
				case f.Author == review.AgentA && f.Disposition == review.Open && f.Stances[review.AgentB] == "":
					pending = append(pending, claim(f))
				}
			}
			out := cmd.OutOrStdout()
			if len(pending) == 0 {
				fmt.Fprintf(out, "no findings of %s to assess on %s\n", review.AgentA, r.Snapshot)
				return nil
			}
			w, done, err := prepare(ctx, *repo, args[0], r)
			if err != nil {
				return err
			}
			defer done()

			verdicts, run, err := newBackend().Validate(ctx, llm.ValidateRequest{Dir: w.dir, Goal: r.Start.Goal, Snapshot: r.Snapshot, Diff: w.diff, Findings: pending, Own: own})
			if err != nil {
				return err
			}
			rr := review.Run(run)
			given := map[string]bool{}
			for _, v := range verdicts {
				payload := review.Assessment{Finding: v.Finding, Snapshot: r.Snapshot, Stance: review.Stance(v.Stance), Rationale: v.Rationale, Citations: citations(v.Citations), Run: &rr}
				if err := commit(st, "validate:"+r.Snapshot+":"+v.Finding, review.AgentB, review.Assessed, payload); err != nil {
					return err
				}
				given[v.Finding] = true
				fmt.Fprintf(out, "- %s  %s  %s\n", v.Finding, v.Stance, v.Rationale)
			}
			if len(verdicts) > 0 {
				announce(ctx, *repo, args[0])
			}
			for _, c := range pending {
				if !given[c.ID] {
					fmt.Fprintf(out, "- %s  no verdict from %s\n", c.ID, review.AgentB)
				}
			}
			return nil
		},
	}
	cmd.Flags().StringVar(&as, "as", "", "the agent that runs: b")
	cmd.MarkFlagRequired("as")
	return cmd
}
