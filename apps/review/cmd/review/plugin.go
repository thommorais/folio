package main

import (
	"fmt"
	"io"
	"os"
	"path/filepath"

	"github.com/spf13/cobra"

	installer "folio/review/internal/setup"
	"folio/review/plugin"
)

func pluginCommand(stdout io.Writer) *cobra.Command {
	cmd := &cobra.Command{Use: "plugin", Short: "Manage the folio-review Claude Code plugin", Args: cobra.NoArgs}
	cmd.AddCommand(&cobra.Command{
		Use:   "install",
		Short: "Write the Claude Code plugin and load it in every new session",
		Long: `Write the Claude Code plugin that ships with this binary to the user config
folder, and add that folder to CLAUDE_CODE_PLUGIN_DIRS in the env block of the
Claude Code settings ($CLAUDE_CONFIG_DIR/settings.json, else
~/.claude/settings.json). Run it again after you update folio-review.`,
		Args: cobra.NoArgs,
		RunE: func(*cobra.Command, []string) error {
			config, err := os.UserConfigDir()
			if err != nil {
				return err
			}
			dest := filepath.Join(config, "folio-review", "plugin")
			if err := installer.Write(plugin.Files, dest); err != nil {
				return err
			}
			fmt.Fprintf(stdout, "Wrote the folio-review plugin to %s.\n", dest)
			path, err := installer.SettingsPath()
			if err != nil {
				return err
			}
			changed, err := installer.Register(path, dest)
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
