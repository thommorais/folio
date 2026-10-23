package skills_test

import (
	"os"
	"path/filepath"
	"testing"
	"testing/fstest"

	"folio/desktop/internal/adapters/skills"
)

var source = fstest.MapFS{
	"folio-verify/SKILL.md": {Data: []byte("embedded")},
}

func setup(t *testing.T) (folio, agent string) {
	root := t.TempDir()
	folio = filepath.Join(root, ".folio")
	agent = filepath.Join(root, ".claude")
	if err := os.Mkdir(agent, 0o755); err != nil {
		t.Fatal(err)
	}
	return folio, agent
}

func TestInstallWritesSkillAndLinksAgent(t *testing.T) {
	folio, agent := setup(t)

	if err := skills.Install(source, folio, agent); err != nil {
		t.Fatalf("Install: %v", err)
	}

	data, err := os.ReadFile(filepath.Join(folio, "skills", "folio-verify", "SKILL.md"))
	if err != nil || string(data) != "embedded" {
		t.Fatalf("SKILL.md = %q, %v", data, err)
	}
	target, err := os.Readlink(filepath.Join(agent, "skills", "folio-verify"))
	if err != nil {
		t.Fatalf("Readlink: %v", err)
	}
	if want := filepath.Join(folio, "skills", "folio-verify"); target != want {
		t.Fatalf("link -> %q, want %q", target, want)
	}
	data, err = os.ReadFile(filepath.Join(agent, "skills", "folio-verify", "SKILL.md"))
	if err != nil || string(data) != "embedded" {
		t.Fatalf("SKILL.md through link = %q, %v", data, err)
	}
}

func TestInstallKeepsExistingSkillFile(t *testing.T) {
	folio, agent := setup(t)
	path := filepath.Join(folio, "skills", "folio-verify", "SKILL.md")
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte("edited"), 0o644); err != nil {
		t.Fatal(err)
	}

	if err := skills.Install(source, folio, agent); err != nil {
		t.Fatalf("Install: %v", err)
	}

	if data, _ := os.ReadFile(path); string(data) != "edited" {
		t.Fatalf("SKILL.md = %q, want the existing file kept", data)
	}
}

func TestInstallKeepsExistingAgentEntry(t *testing.T) {
	folio, agent := setup(t)
	own := filepath.Join(agent, "skills", "folio-verify")
	if err := os.MkdirAll(own, 0o755); err != nil {
		t.Fatal(err)
	}

	if err := skills.Install(source, folio, agent); err != nil {
		t.Fatalf("Install: %v", err)
	}

	info, err := os.Lstat(own)
	if err != nil || info.Mode()&os.ModeSymlink != 0 || !info.IsDir() {
		t.Fatalf("agent entry replaced: %v, %v", info, err)
	}
}

func TestInstallSkipsMissingAgentDir(t *testing.T) {
	folio, agent := setup(t)
	if err := os.Remove(agent); err != nil {
		t.Fatal(err)
	}

	if err := skills.Install(source, folio, agent); err != nil {
		t.Fatalf("Install: %v", err)
	}

	if _, err := os.Stat(filepath.Join(folio, "skills", "folio-verify", "SKILL.md")); err != nil {
		t.Fatalf("SKILL.md not written: %v", err)
	}
	if _, err := os.Lstat(agent); !os.IsNotExist(err) {
		t.Fatalf("agent dir created: %v", err)
	}
}

func TestInstallIsRepeatable(t *testing.T) {
	folio, agent := setup(t)

	for range 2 {
		if err := skills.Install(source, folio, agent); err != nil {
			t.Fatalf("Install: %v", err)
		}
	}
}
