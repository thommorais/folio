package setup

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
	"testing/fstest"
)

func TestWriteReplacesThePluginFolder(t *testing.T) {
	dest := filepath.Join(t.TempDir(), "plugin")
	if err := os.MkdirAll(filepath.Join(dest, "old"), 0o755); err != nil {
		t.Fatal(err)
	}
	files := fstest.MapFS{
		".claude-plugin/plugin.json": {Data: []byte(`{"name":"folio-review"}`)},
		"hooks/reminder.sh":          {Data: []byte("#!/bin/sh\n")},
		"plugin.go":                  {Data: []byte("package plugin")},
		"plugin_test.go":             {Data: []byte("package plugin")},
	}

	if err := Write(files, dest); err != nil {
		t.Fatal(err)
	}

	if _, err := os.Stat(filepath.Join(dest, "old")); !os.IsNotExist(err) {
		t.Fatalf("old file kept: %v", err)
	}
	info, err := os.Stat(filepath.Join(dest, "hooks", "reminder.sh"))
	if err != nil || info.Mode().Perm() != 0o755 {
		t.Fatalf("reminder.sh: %v %v", info, err)
	}
	for _, name := range []string{"plugin.go", "plugin_test.go"} {
		if _, err := os.Stat(filepath.Join(dest, name)); !os.IsNotExist(err) {
			t.Fatalf("%s was written", name)
		}
	}
}

func settings(t *testing.T, body string) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "settings.json")
	if body != "" {
		if err := os.WriteFile(path, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	return path
}

func read(t *testing.T, path string) string {
	t.Helper()
	raw, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return string(raw)
}

func TestRegisterAddsThePluginDirAndKeepsTheRest(t *testing.T) {
	path := settings(t, "{\n  \"theme\": \"dark\",\n  \"permissions\": {\"allow\": [\"Bash(ls)\"]}\n}\n")

	changed, err := Register(path, "/p/plugin")
	if err != nil {
		t.Fatal(err)
	}

	got := read(t, path)
	if !changed || !strings.Contains(got, `"CLAUDE_CODE_PLUGIN_DIRS": "/p/plugin"`) || !strings.Contains(got, `"Bash(ls)"`) {
		t.Fatalf("changed %v settings:\n%s", changed, got)
	}
	if strings.Index(got, `"theme"`) > strings.Index(got, `"permissions"`) {
		t.Fatalf("key order changed:\n%s", got)
	}
}

func TestRegisterAppendsToExistingPluginDirs(t *testing.T) {
	path := settings(t, `{"env":{"CLAUDE_CODE_PLUGIN_DIRS":"/other","FOO":"1"}}`)

	if _, err := Register(path, "/p/plugin"); err != nil {
		t.Fatal(err)
	}

	got := read(t, path)
	if !strings.Contains(got, `"CLAUDE_CODE_PLUGIN_DIRS": "/other:/p/plugin"`) || !strings.Contains(got, `"FOO": "1"`) {
		t.Fatalf("settings:\n%s", got)
	}
}

func TestRegisterTwiceChangesNothing(t *testing.T) {
	path := settings(t, `{"env":{"CLAUDE_CODE_PLUGIN_DIRS":"/p/plugin"}}`)
	before := read(t, path)

	changed, err := Register(path, "/p/plugin")

	if err != nil || changed || read(t, path) != before {
		t.Fatalf("changed %v err %v", changed, err)
	}
}

func TestRegisterCreatesMissingSettings(t *testing.T) {
	path := filepath.Join(t.TempDir(), "config", "settings.json")

	if _, err := Register(path, "/p/plugin"); err != nil {
		t.Fatal(err)
	}

	if !strings.Contains(read(t, path), `"CLAUDE_CODE_PLUGIN_DIRS": "/p/plugin"`) {
		t.Fatalf("settings:\n%s", read(t, path))
	}
}

func TestRegisterRefusesSettingsItCannotRead(t *testing.T) {
	for name, body := range map[string]string{"not json": "{ theme: dark", "env not object": `{"env":"x"}`, "dirs not string": `{"env":{"CLAUDE_CODE_PLUGIN_DIRS":1}}`} {
		t.Run(name, func(t *testing.T) {
			path := settings(t, body)

			if _, err := Register(path, "/p/plugin"); err == nil || read(t, path) != body {
				t.Fatalf("err %v settings %q", err, read(t, path))
			}
		})
	}
}

func TestSettingsPathFollowsClaudeConfigDir(t *testing.T) {
	t.Setenv("CLAUDE_CONFIG_DIR", "/cfg")
	if got, _ := SettingsPath(); got != "/cfg/settings.json" {
		t.Fatalf("path %q", got)
	}

	t.Setenv("CLAUDE_CONFIG_DIR", "")
	home, _ := os.UserHomeDir()
	if got, _ := SettingsPath(); got != filepath.Join(home, ".claude", "settings.json") {
		t.Fatalf("path %q", got)
	}
}
