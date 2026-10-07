package main

import (
	"fmt"
	"os"
	"text/tabwriter"

	"github.com/spf13/cobra"

	"folio/cli/internal/client"
)

func handoffsCommand() *cobra.Command {
	var filter client.JournalFilter
	var all bool

	cmd := &cobra.Command{
		Use:   "handoffs",
		Short: "List a project's handoffs, newest first",
		Long: `Lists the handoffs written by folio stop. The TICKET column is the
argument folio resume takes. Handoffs of done or cancelled tickets are
retired and hidden; --all lists them too.`,
		Example: `  folio handoffs -p geral
  folio handoffs --ticket $ID`,
		Args: cobra.NoArgs,
		RunE: func(_ *cobra.Command, _ []string) error {
			project, err := resolveProject()
			if err != nil {
				return err
			}
			folio, err := api()
			if err != nil {
				return err
			}

			filter.Live = !all
			entries, err := folio.ListHandoffs(project, filter)
			if err != nil {
				return err
			}
			noteIfPaged(len(entries), filter.Limit)
			return renderHandoffs(entries)
		},
	}

	cmd.PersistentFlags().StringVarP(&flagProject, "project", "p", "", "project id or slug")
	cmd.Flags().StringVar(&filter.TicketID, "ticket", "", "handoffs of this ticket")
	cmd.Flags().BoolVar(&all, "all", false, "include handoffs of done or cancelled tickets")
	cmd.Flags().IntVar(&filter.Limit, "limit", 0, "maximum rows")
	cmd.Flags().IntVar(&filter.Offset, "offset", 0, "rows to skip")

	return cmd
}

func renderHandoffs(entries []client.JournalEntry) error {
	if flagJSON {
		return encode(entries)
	}
	if len(entries) == 0 {
		fmt.Println("no handoffs")
		return nil
	}

	out := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', 0)
	fmt.Fprintln(out, "TICKET\tDATE\tBRANCH\tNOTE")
	for _, entry := range entries {
		date := entry.CreatedAt
		if len(date) >= 10 {
			date = date[:10]
		}
		fmt.Fprintf(out, "%s\t%s\t%s\t%s\n", entry.TicketID, date, entry.Branch, firstLine(entry.Body))
	}
	return out.Flush()
}
