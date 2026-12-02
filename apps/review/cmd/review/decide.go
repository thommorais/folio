package main

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/user"
	"regexp"
	"strings"

	"github.com/spf13/cobra"

	"folio/review/internal/review"
	"folio/review/internal/snapshot"
)

var stdin io.Reader = os.Stdin

func decideCommand(repo *string, tty bool) *cobra.Command {
	var outcome, reason string
	cmd := &cobra.Command{
		Use:   "decide <review>",
		Short: "Record the human decision on a review. Needs a terminal",
		Long: `Record the human decision on the current snapshot of a review.
decide refuses to run without a terminal on stdin and stdout, and when
FOLIO_REVIEW_INNER is 1. It shows what the review still needs, then asks
you to type the outcome to confirm.`,
		Args: cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			if os.Getenv("FOLIO_REVIEW_INNER") == "1" {
				return errors.New("decide does not run when FOLIO_REVIEW_INNER is 1. Only the human decides")
			}
			if !tty {
				return errors.New("decide needs a terminal on stdin and stdout. Run it yourself, not through an agent")
			}
			ctx := cmd.Context()
			st, _, r, err := load(ctx, *repo, args[0])
			if err != nil {
				return err
			}
			live, err := snapshot.Capture(ctx, *repo, r.Start.Base, snapshot.DefaultExclude)
			if err != nil {
				return err
			}
			if live.ID() != r.Snapshot {
				return fmt.Errorf("the code changed since snapshot %s (now %s). Start a new review", r.Snapshot, live.ID())
			}
			by := os.Getenv("USER")
			if u, err := user.Current(); err == nil {
				by = u.Username
			}
			payload := review.DecisionPayload{Snapshot: r.Snapshot, Outcome: review.Outcome(outcome), Reason: reason, By: by}

			out := cmd.OutOrStdout()
			status, reasons := r.Status(live.ID())
			fmt.Fprintf(out, "%s  %s  revision %d\nsnapshot: %s\n", args[0], status, r.Revision, r.Snapshot)
			for _, line := range reasons {
				fmt.Fprintln(out, "- "+line)
			}
			fmt.Fprintf(out, "Type %s to record this decision: ", outcome)
			answer, _ := bufio.NewReader(cmd.InOrStdin()).ReadString('\n')
			if strings.TrimSpace(answer) != outcome {
				return errors.New("the confirmation did not match, so nothing was recorded")
			}

			if _, err := record(st, r, "decide:"+r.Snapshot+":"+outcome, review.Human, review.Decided, payload); err != nil {
				return err
			}
			announce(ctx, *repo, args[0])
			_, _, r, err = load(ctx, *repo, args[0])
			if err != nil {
				return err
			}
			status, reasons = r.Status(live.ID())
			fmt.Fprintf(out, "\nrecorded: %s\n", status)
			for _, line := range reasons {
				fmt.Fprintln(out, "- "+line)
			}
			return nil
		},
	}
	cmd.Flags().StringVar(&outcome, "outcome", "", "accept, reject or cancel")
	cmd.Flags().StringVar(&reason, "reason", "", "why; needed for an override, a rejection and a cancel")
	cmd.MarkFlagRequired("outcome")
	return cmd
}

var decideCall = regexp.MustCompile("(^|[\\s/;&|(`])folio-review\\b[^;&|\\n]*?\\bdecide\\b")

func hookCommand(stdout io.Writer) *cobra.Command {
	cmd := &cobra.Command{Use: "hook", Short: "Claude Code hooks of the folio-review plugin", Args: cobra.NoArgs}
	cmd.AddCommand(&cobra.Command{
		Use:   "pre-tool-use",
		Short: "Deny a Bash call that runs folio-review decide",
		Args:  cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			var event struct {
				ToolName  string `json:"tool_name"`
				ToolInput struct {
					Command string `json:"command"`
				} `json:"tool_input"`
			}
			if err := json.NewDecoder(cmd.InOrStdin()).Decode(&event); err != nil || event.ToolName != "Bash" {
				return nil
			}
			unquoted := strings.NewReplacer(`"`, "", "'", "").Replace(event.ToolInput.Command)
			if !decideCall.MatchString(unquoted) {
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
			}{output{"PreToolUse", "deny", "Only the human runs folio-review decide. Tell the user the review is ready for their decision and give them the command."}})
		},
	})
	return cmd
}
