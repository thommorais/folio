package plugin

import (
	"bytes"
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func reminder(t *testing.T, env ...string) string {
	t.Helper()
	cmd := exec.Command("sh", filepath.Join("hooks", "reminder.sh"))
	cmd.Env = append(os.Environ(), env...)
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil {
		t.Fatalf("reminder: %v: %s", err, stderr.String())
	}
	return string(out)
}

func TestReminderGivesTheRules(t *testing.T) {
	out := reminder(t, "FOLIO_VERIFY_INNER=")

	for _, want := range []string{
		"Do not run lint, type, test or security commands yourself",
		"before you tell the user that a change is complete",
		"Do not change the results",
		"not_configured",
		"load the folio-verify skill",
	} {
		if !strings.Contains(out, want) {
			t.Errorf("reminder does not say %q:\n%s", want, out)
		}
	}
	if words := len(strings.Fields(out)); words > 70 {
		t.Errorf("want at most 70 words, got %d", words)
	}
}

func TestReminderStaysQuietInsideAVerifyRun(t *testing.T) {
	if out := reminder(t, "FOLIO_VERIFY_INNER=1"); out != "" {
		t.Fatalf("want no output, got %q", out)
	}
}

func TestSessionStartRunsTheReminder(t *testing.T) {
	var hooks struct {
		Hooks map[string][]struct {
			Hooks []struct {
				Type    string `json:"type"`
				Command string `json:"command"`
			} `json:"hooks"`
		} `json:"hooks"`
	}
	read(t, filepath.Join("hooks", "hooks.json"), &hooks)

	start := hooks.Hooks["SessionStart"]
	if len(start) != 1 || len(start[0].Hooks) != 1 {
		t.Fatalf("want one SessionStart hook, got %+v", start)
	}
	h := start[0].Hooks[0]
	if h.Type != "command" || !strings.Contains(h.Command, "${CLAUDE_PLUGIN_ROOT}/hooks/reminder.sh") {
		t.Fatalf("hook %+v", h)
	}
}

func TestManifestAndSkillShareTheName(t *testing.T) {
	var manifest struct {
		Name    string `json:"name"`
		Version string `json:"version"`
	}
	read(t, filepath.Join(".claude-plugin", "plugin.json"), &manifest)
	skill, err := os.ReadFile(filepath.Join("skills", manifest.Name, "SKILL.md"))
	if err != nil {
		t.Fatal(err)
	}

	if manifest.Name != "folio-verify" || manifest.Version == "" {
		t.Fatalf("manifest %+v", manifest)
	}
	if !strings.HasPrefix(string(skill), "---\nname: folio-verify\n") {
		t.Fatalf("SKILL.md frontmatter does not name folio-verify")
	}
}

func read(t *testing.T, path string, v any) {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, v); err != nil {
		t.Fatalf("%s: %v", path, err)
	}
}
