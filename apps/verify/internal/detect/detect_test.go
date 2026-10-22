package detect

import (
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"testing"
)

func write(t *testing.T, dir, name, content string) {
	t.Helper()
	path := filepath.Join(dir, name)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(content), 0o644); err != nil {
		t.Fatal(err)
	}
}

func gitRun(t *testing.T, dir string, args ...string) {
	t.Helper()
	cmd := exec.Command("git", args...)
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GIT_AUTHOR_NAME=t", "GIT_AUTHOR_EMAIL=t@t", "GIT_COMMITTER_NAME=t", "GIT_COMMITTER_EMAIL=t@t", "GIT_CONFIG_GLOBAL=/dev/null")
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("git %v: %v\n%s", args, err, out)
	}
}

func TestStacksComeFromMarkerFiles(t *testing.T) {
	cases := []struct {
		files map[string]string
		want  []Stack
	}{
		{map[string]string{"go.mod": "module x"}, []Stack{Go}},
		{map[string]string{"package.json": `{"name":"x"}`}, []Stack{Node}},
		{map[string]string{"package.json": `{"devDependencies":{"typescript":"5"}}`, "tsconfig.json": "{}"}, []Stack{Node, TypeScript}},
		{map[string]string{"package.json": `{"dependencies":{"react":"19"}}`, "tsconfig.json": "{}"}, []Stack{Node, TypeScript, React}},
		{map[string]string{"Gemfile": "gem 'rails'", "bin/rails": "#!/usr/bin/env ruby"}, []Stack{Ruby, Rails}},
		{map[string]string{"Gemfile": "gem 'rack'"}, []Stack{Ruby}},
		{map[string]string{"README.md": "hi"}, nil},
	}
	for _, tc := range cases {
		dir := t.TempDir()
		for name, content := range tc.files {
			write(t, dir, name, content)
		}
		if got := Stacks(dir); !slices.Equal(got, tc.want) {
			t.Fatalf("files %v: stacks %v, want %v", tc.files, got, tc.want)
		}
	}
}

func TestChangedFilesIncludeEditsAndNewFilesUnderTheRepoPath(t *testing.T) {
	root := t.TempDir()
	gitRun(t, root, "init", "-q")
	write(t, root, "app/main.go", "package main")
	write(t, root, "app/keep.go", "package main")
	write(t, root, "other/x.go", "package x")
	gitRun(t, root, "add", ".")
	gitRun(t, root, "commit", "-qm", "init")

	write(t, root, "app/main.go", "package main // edited")
	write(t, root, "app/new.go", "package main")
	write(t, root, "other/x.go", "package x // edited")

	changed, err := ChangedFiles(filepath.Join(root, "app"))
	if err != nil {
		t.Fatal(err)
	}
	slices.Sort(changed)
	if !slices.Equal(changed, []string{"main.go", "new.go"}) {
		t.Fatalf("changed %v", changed)
	}
}

func TestChangedFilesOutsideGitIsAnError(t *testing.T) {
	if _, err := ChangedFiles(t.TempDir()); err == nil {
		t.Fatal("expected an error outside a git repository")
	}
}

func TestRepoKeyPrefersTheOriginRemote(t *testing.T) {
	root := t.TempDir()
	gitRun(t, root, "init", "-q")
	if got := RepoKey(root); got != root {
		t.Fatalf("without a remote got %q, want the path", got)
	}
	gitRun(t, root, "remote", "add", "origin", "https://github.com/acme/app.git")
	if got := RepoKey(root); got != "https://github.com/acme/app.git" {
		t.Fatalf("key %q", got)
	}
}

func TestRepoPathIsRelativeToTheGitRoot(t *testing.T) {
	root := t.TempDir()
	gitRun(t, root, "init", "-q")
	write(t, root, "apps/web/package.json", "{}")
	if got := RepoPath(filepath.Join(root, "apps", "web")); got != "apps/web" {
		t.Fatalf("path %q", got)
	}
	if got := RepoPath(root); got != "" {
		t.Fatalf("root path %q", got)
	}
}
