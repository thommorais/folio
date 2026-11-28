package main

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"testing"
)

func TestPluginInstallWritesThePluginAndRegistersIt(t *testing.T) {
	home, config := t.TempDir(), t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv("XDG_CONFIG_HOME", filepath.Join(home, ".config"))
	t.Setenv("CLAUDE_CONFIG_DIR", config)

	for range 2 {
		var stdout, stderr bytes.Buffer
		if code := run([]string{"plugin", "install"}, &stdout, &stderr, false); code != 0 {
			t.Fatalf("code %d stderr %q", code, stderr.String())
		}
	}

	userConfig, _ := os.UserConfigDir()
	dest := filepath.Join(userConfig, "folio-review", "plugin")
	for _, name := range []string{".claude-plugin/plugin.json", "hooks/hooks.json", "hooks/reminder.sh", "hooks/guard.sh", "skills/folio-review/SKILL.md"} {
		if _, err := os.Stat(filepath.Join(dest, name)); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
	}
	raw, _ := os.ReadFile(filepath.Join(config, "settings.json"))
	var settings struct {
		Env map[string]string `json:"env"`
	}
	if err := json.Unmarshal(raw, &settings); err != nil || settings.Env["CLAUDE_CODE_PLUGIN_DIRS"] != dest {
		t.Fatalf("settings %s: %v", raw, err)
	}
}
