package main

import (
	"fmt"
	"strings"

	"github.com/spf13/cobra"

	"folio/cli/guide"
)

func skillsCommand() *cobra.Command {
	cmd := &cobra.Command{Use: "skills", Short: "Read the agent guide that ships with this binary", Args: cobra.NoArgs}

	var reference string
	get := &cobra.Command{
		Use:   "get",
		Short: "Print the agent guide, or one reference of it",
		Long: `Print the agent guide for this version of folio. The guide covers what
--help does not say. --reference prints one topic only: ` + strings.Join(guide.References(), ", ") + `.`,
		Example: `  folio skills get
  folio skills get --reference adrs`,
		Args: cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			text, err := guide.Get(reference)
			if err != nil {
				return err
			}
			_, err = fmt.Fprint(cmd.OutOrStdout(), text)
			return err
		},
	}
	get.Flags().StringVar(&reference, "reference", "", "one topic: "+strings.Join(guide.References(), ", "))
	cmd.AddCommand(get)
	return cmd
}
