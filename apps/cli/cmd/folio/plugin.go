package main

import (
	"fmt"

	"github.com/spf13/cobra"

	"folio/cli/internal/config"
	"folio/cli/internal/setup"
	"folio/cli/plugin"
)

func pluginCommand() *cobra.Command {
	cmd := &cobra.Command{Use: "plugin", Short: "Manage the folio Claude Code plugin", Args: cobra.NoArgs}
	cmd.AddCommand(&cobra.Command{
		Use:   "install",
		Short: "Write the Claude Code plugin and load it in every new session",
		Long: `Write the Claude Code plugin that ships with this binary to the folio config
folder, and add that folder to CLAUDE_CODE_PLUGIN_DIRS in the env block of the
Claude Code settings ($CLAUDE_CONFIG_DIR/settings.json, else
~/.claude/settings.json). The plugin holds a short folio-cli skill that tells
the agent to run folio skills get. Run it again after you update folio.`,
		Args: cobra.NoArgs,
		RunE: func(cmd *cobra.Command, _ []string) error {
			out := cmd.OutOrStdout()
			dest, err := config.PluginDir()
			if err != nil {
				return err
			}
			if err := setup.Write(plugin.Files, dest); err != nil {
				return err
			}
			fmt.Fprintf(out, "Wrote the folio plugin to %s.\n", dest)
			path, err := setup.SettingsPath()
			if err != nil {
				return err
			}
			changed, err := setup.Register(path, dest)
			if err != nil {
				return err
			}
			if changed {
				fmt.Fprintf(out, "Added it to CLAUDE_CODE_PLUGIN_DIRS in %s. New Claude Code sessions load it.\n", path)
			} else {
				fmt.Fprintf(out, "CLAUDE_CODE_PLUGIN_DIRS in %s already names it.\n", path)
			}
			return nil
		},
	})
	return cmd
}
