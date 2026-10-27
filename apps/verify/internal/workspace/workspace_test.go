package workspace

import (
	"os"
	"path/filepath"
	"slices"
	"testing"
)

func tree(t *testing.T, files map[string]string) string {
	t.Helper()
	dir := t.TempDir()
	for name, body := range files {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

func monorepo(t *testing.T) string {
	return tree(t, map[string]string{
		"package.json":                  `{"name":"root"}`,
		"pnpm-workspace.yaml":           "packages:\n  - 'apps/*'\n  - 'packages/*'\n  - '!packages/ignored'\n",
		"packages/domain/package.json":  `{"name":"@x/domain"}`,
		"packages/ui/package.json":      `{"name":"@x/ui","dependencies":{"@x/domain":"workspace:*","react":"^19"}}`,
		"packages/core/package.json":    `{"name":"@x/core"}`,
		"packages/core/go.mod":          "module x/core\n",
		"packages/ignored/package.json": `{"name":"@x/ignored"}`,
		"apps/web/package.json":         `{"name":"@x/web","devDependencies":{"@x/ui":"workspace:^"}}`,
		"apps/base/package.json":        `{"name":"@x/base"}`,
		"apps/base/go.mod":              "module x/base\n\nrequire x/core v0.0.0\n\nreplace x/core => ../../packages/core\n",
		"apps/docs/README.md":           "no manifest",
		"tools/script/Makefile":         "test:\n\t@true\n",
	})
}

func TestMembersComeFromPnpmWorkspaceGlobs(t *testing.T) {
	ws, err := Load(monorepo(t))
	if err != nil {
		t.Fatal(err)
	}

	want := []string{"apps/base", "apps/web", "packages/core", "packages/domain", "packages/ui"}
	if !slices.Equal(ws.Dirs(), want) {
		t.Fatalf("dirs %q", ws.Dirs())
	}
}

func TestMembersComeFromPackageJsonWorkspaces(t *testing.T) {
	for name, root := range map[string]string{
		"array":  `{"workspaces":["libs/*"]}`,
		"object": `{"workspaces":{"packages":["libs/*"]}}`,
	} {
		t.Run(name, func(t *testing.T) {
			dir := tree(t, map[string]string{"package.json": root, "libs/a/package.json": `{"name":"a"}`})

			ws, err := Load(dir)
			if err != nil {
				t.Fatal(err)
			}
			if !slices.Equal(ws.Dirs(), []string{"libs/a"}) {
				t.Fatalf("dirs %q", ws.Dirs())
			}
		})
	}
}

func TestARepoWithoutWorkspacesHasNoMembers(t *testing.T) {
	ws, err := Load(tree(t, map[string]string{"package.json": `{"name":"solo"}`}))
	if err != nil {
		t.Fatal(err)
	}

	if len(ws.Dirs()) != 0 {
		t.Fatalf("dirs %q", ws.Dirs())
	}
}

func TestSelectTakesTouchedMembersAndTheirDependents(t *testing.T) {
	ws, _ := Load(monorepo(t))

	got := ws.Select([]string{"packages/domain/src/x.ts", "README.md"})

	if !slices.Equal(got, []string{"apps/web", "packages/domain", "packages/ui"}) {
		t.Fatalf("selected %q", got)
	}
}

func TestSelectFollowsLocalGoReplaces(t *testing.T) {
	ws, _ := Load(monorepo(t))

	got := ws.Select([]string{"packages/core/store.go"})

	if !slices.Equal(got, []string{"apps/base", "packages/core"}) {
		t.Fatalf("selected %q", got)
	}
}

func TestSelectTakesTheNearestManifestOutsideTheWorkspace(t *testing.T) {
	ws, _ := Load(monorepo(t))

	got := ws.Select([]string{"tools/script/run.sh", "apps/docs/README.md"})

	if !slices.Equal(got, []string{"tools/script"}) {
		t.Fatalf("selected %q", got)
	}
}

func TestSelectIgnoresFilesAtTheRoot(t *testing.T) {
	ws, _ := Load(monorepo(t))

	if got := ws.Select([]string{"package.json", ".verify.yaml"}); len(got) != 0 {
		t.Fatalf("selected %q", got)
	}
}
