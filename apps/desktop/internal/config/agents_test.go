package config_test

import (
	"path/filepath"
	"testing"

	"folio/desktop/internal/config"
)

func TestAgentDirsDefaultToHome(t *testing.T) {
	home := t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv(config.EnvClaudeDir, "")

	dirs, err := config.LoadAgentDirs()
	if err != nil {
		t.Fatalf("LoadAgentDirs: %v", err)
	}
	if want := filepath.Join(home, ".folio"); dirs.Folio != want {
		t.Fatalf("Folio = %q, want %q", dirs.Folio, want)
	}
	if want := filepath.Join(home, ".claude"); dirs.Claude != want {
		t.Fatalf("Claude = %q, want %q", dirs.Claude, want)
	}
}

func TestAgentDirsFollowClaudeConfigDir(t *testing.T) {
	t.Setenv("HOME", t.TempDir())
	custom := t.TempDir()
	t.Setenv(config.EnvClaudeDir, custom)

	dirs, err := config.LoadAgentDirs()
	if err != nil {
		t.Fatalf("LoadAgentDirs: %v", err)
	}
	if dirs.Claude != custom {
		t.Fatalf("Claude = %q, want %q", dirs.Claude, custom)
	}
}
