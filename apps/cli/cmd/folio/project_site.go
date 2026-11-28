package main

import (
	"fmt"

	"github.com/spf13/cobra"
)

func projectSiteCommand() *cobra.Command {
	cmd := &cobra.Command{
		Use:     "site",
		Short:   "Register the hostnames whose feedback goes to the project",
		Aliases: []string{"sites"},
	}

	list := &cobra.Command{
		Use:   "list",
		Short: "List the hostnames of the project",
		Args:  cobra.NoArgs,
		RunE: func(_ *cobra.Command, _ []string) error {
			ref, err := projectRef(nil)
			if err != nil {
				return err
			}
			folio, err := api()
			if err != nil {
				return err
			}
			sites, err := folio.ListSites(ref)
			if err != nil {
				return err
			}
			if flagJSON {
				return encode(sites)
			}
			if len(sites) == 0 {
				fmt.Println("no sites")
				return nil
			}
			for _, site := range sites {
				fmt.Println(site.Host)
			}
			return nil
		},
	}

	add := &cobra.Command{
		Use:   "add <host>",
		Short: "Send the feedback of a hostname to the project. Needs the owner role",
		Args:  cobra.ExactArgs(1),
		RunE: func(_ *cobra.Command, args []string) error {
			ref, err := projectRef(nil)
			if err != nil {
				return err
			}
			folio, err := api()
			if err != nil {
				return err
			}
			site, err := folio.AddSite(ref, args[0])
			if err != nil {
				return err
			}
			if flagJSON {
				return encode(site)
			}
			fmt.Println(site.ID)
			fmt.Printf("host: %s\n", site.Host)
			return nil
		},
	}

	remove := &cobra.Command{
		Use:   "remove <host>",
		Short: "Stop sending the feedback of a hostname to the project. Needs the owner role",
		Args:  cobra.ExactArgs(1),
		RunE: func(_ *cobra.Command, args []string) error {
			ref, err := projectRef(nil)
			if err != nil {
				return err
			}
			folio, err := api()
			if err != nil {
				return err
			}
			return folio.RemoveSite(ref, args[0])
		},
	}

	cmd.PersistentFlags().StringVarP(&flagProject, "project", "p", "", "project id or slug")
	cmd.AddCommand(list, add, remove)

	return cmd
}
