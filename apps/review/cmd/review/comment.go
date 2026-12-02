package main

import (
	"context"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"

	"github.com/spf13/cobra"

	"folio/review/internal/comments"
	"folio/review/internal/review"
	"folio/review/internal/snapshot"
)

var editFile = func(path string) error {
	editor := os.Getenv("VISUAL")
	if editor == "" {
		editor = os.Getenv("EDITOR")
	}
	if editor == "" {
		editor = "vi"
	}
	cmd := exec.Command("sh", "-c", editor+` "$1"`, "sh", path)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	return cmd.Run()
}

func writeComments(ctx context.Context, repo string, r review.Review, live snapshot.Snapshot) ([]review.Comment, error) {
	diff, err := snapshot.Diff(ctx, repo, r.Start.Base, snapshot.DefaultExclude)
	if err != nil {
		return nil, err
	}
	top := gitLine(ctx, repo, "rev-parse", "--show-toplevel")
	var untracked []comments.NewFile
	for _, f := range live.Untracked {
		data, err := os.ReadFile(filepath.Join(top, f.Path))
		if err != nil {
			return nil, err
		}
		untracked = append(untracked, comments.NewFile{Path: f.Path, Content: string(data)})
	}

	tmp, err := os.CreateTemp("", "folio-review-*.diff")
	if err != nil {
		return nil, err
	}
	defer os.Remove(tmp.Name())
	if _, err := tmp.WriteString(comments.Render(diff, untracked)); err != nil {
		tmp.Close()
		return nil, err
	}
	if err := tmp.Close(); err != nil {
		return nil, err
	}
	if err := editFile(tmp.Name()); err != nil {
		return nil, fmt.Errorf("the editor failed: %w", err)
	}
	edited, err := os.ReadFile(tmp.Name())
	if err != nil {
		return nil, err
	}
	return comments.Parse(string(edited))
}

func countComments(n int) string {
	if n == 1 {
		return "1 line comment"
	}
	return fmt.Sprintf("%d line comments", n)
}

type commentsReport struct {
	Reason   string           `json:"reason,omitempty"`
	Comments []review.Comment `json:"comments"`
}

func commentsCommand(repo *string) *cobra.Command {
	var format string
	cmd := &cobra.Command{
		Use:   "comments <review>",
		Short: "Show the line comments the human sent with a reject, all at once",
		Long: `Show the reason and every line comment the human sent with a reject.
Read them all before you change the code, then start a new review.`,
		Args: cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			_, _, r, err := load(cmd.Context(), *repo, args[0])
			if err != nil {
				return err
			}
			report := commentsReport{Comments: []review.Comment{}}
			if r.Decision != nil && r.Decision.Outcome == review.Reject {
				report.Reason = r.Decision.Reason
				report.Comments = append(report.Comments, r.Decision.Comments...)
			}
			return print(cmd.OutOrStdout(), format, report, func(w io.Writer) {
				if len(report.Comments) == 0 {
					fmt.Fprintf(w, "no line comments on %s\n", args[0])
					return
				}
				if report.Reason != "" {
					fmt.Fprintf(w, "%s\n\n", report.Reason)
				}
				for i, c := range report.Comments {
					if i > 0 {
						fmt.Fprintln(w)
					}
					where, mark := fmt.Sprintf("%s:%d", c.File, c.Line), "+"
					if c.Side == "old" {
						where, mark = where+" (removed line)", "-"
					}
					fmt.Fprintln(w, where)
					if c.Code != "" {
						fmt.Fprintf(w, "  %s %s\n", mark, c.Code)
					}
					for _, line := range strings.Split(c.Text, "\n") {
						fmt.Fprintln(w, "  "+line)
					}
				}
			})
		},
	}
	cmd.Flags().StringVar(&format, "format", "text", "text or json")
	return cmd
}
