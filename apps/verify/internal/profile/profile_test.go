package profile

import (
	"crypto/sha256"
	"encoding/hex"
	"os"
	"path/filepath"
	"slices"
	"testing"
)

func repo(t *testing.T, files map[string]string) string {
	t.Helper()
	dir := t.TempDir()
	for name, content := range files {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(content), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

func entry(t *testing.T, p Profile, check Check) Entry {
	t.Helper()
	e, ok := p.Entry(check)
	if !ok {
		t.Fatalf("no %s entry in %+v", check, p.Entries)
	}
	return e
}

func sum(content string) string {
	h := sha256.Sum256([]byte(content))
	return hex.EncodeToString(h[:])
}

func TestScriptsRunThroughTheDeclaredPackageManager(t *testing.T) {
	pkg := `{"packageManager":"pnpm@9.1.0","scripts":{"lint":"biome lint .","typecheck":"tsc -b","test":"vitest run","build":"vite build"}}`
	p := Discover(repo(t, map[string]string{"package.json": pkg, "pnpm-lock.yaml": ""}))

	for check, want := range map[Check][]string{
		Lint:  {"pnpm", "run", "lint"},
		Types: {"pnpm", "run", "typecheck"},
		Test:  {"pnpm", "run", "test"},
	} {
		e := entry(t, p, check)
		if !slices.Equal(e.Argv, want) || e.Source != "package.json" || e.Hash != sum(pkg) {
			t.Fatalf("%s entry %+v", check, e)
		}
	}
	if len(p.Entries) != 3 {
		t.Fatalf("entries %+v", p.Entries)
	}
}

func TestPackageManagerComesFromTheLockfile(t *testing.T) {
	cases := map[string][]string{
		"yarn.lock":         {"yarn", "run", "test"},
		"bun.lock":          {"bun", "run", "test"},
		"package-lock.json": {"npm", "run", "test"},
		"":                  {"npm", "run", "test"},
	}
	for lock, want := range cases {
		files := map[string]string{"package.json": `{"scripts":{"test":"x"}}`}
		if lock != "" {
			files[lock] = ""
		}
		if got := entry(t, Discover(repo(t, files)), Test).Argv; !slices.Equal(got, want) {
			t.Fatalf("lock %q: argv %v, want %v", lock, got, want)
		}
	}
}

func TestTypeScriptNamesFollowTheFixedList(t *testing.T) {
	for _, name := range []string{"typecheck", "type-check", "types", "check-types", "tsc"} {
		p := Discover(repo(t, map[string]string{"package.json": `{"scripts":{"` + name + `":"tsc"}}`}))
		if got := entry(t, p, Types).Argv; got[len(got)-1] != name {
			t.Fatalf("script %q gave %v", name, got)
		}
	}
	p := Discover(repo(t, map[string]string{"package.json": `{"scripts":{"check":"tsc && eslint"}}`}))
	if len(p.Entries) != 0 {
		t.Fatalf("a composite script mapped to %+v", p.Entries)
	}
}

func TestMakefileAndJustfileTargets(t *testing.T) {
	makefile := ".PHONY: test lint\nGO ?= go\nX := y\n\ntest:\n\t$(GO) test ./...\n\nlint: deps\n\tgolangci-lint run\n\ncheck:\n\tgofmt -l .\n"
	p := Discover(repo(t, map[string]string{"go.mod": "module x", "Makefile": makefile}))
	if got := entry(t, p, Test); !slices.Equal(got.Argv, []string{"make", "test"}) || got.Source != "Makefile" || got.Hash != sum(makefile) {
		t.Fatalf("test %+v", got)
	}
	if got := entry(t, p, Lint).Argv; !slices.Equal(got, []string{"make", "lint"}) {
		t.Fatalf("lint %v", got)
	}
	if _, ok := p.Entry(Types); ok {
		t.Fatal("go.mod alone produced a types entry")
	}

	justfile := "set shell := [\"bash\", \"-c\"]\n\n# run tests\ntest *args:\n    go test ./... {{args}}\n\n@typecheck:\n    tsc\n"
	p = Discover(repo(t, map[string]string{"justfile": justfile}))
	if got := entry(t, p, Test).Argv; !slices.Equal(got, []string{"just", "test"}) {
		t.Fatalf("just test %v", got)
	}
	if got := entry(t, p, Types).Argv; !slices.Equal(got, []string{"just", "typecheck"}) {
		t.Fatalf("just typecheck %v", got)
	}
}

func TestScriptsWinOverTargetsAndTargetsOverConfigs(t *testing.T) {
	p := Discover(repo(t, map[string]string{
		"package.json":  `{"scripts":{"lint":"eslint ."}}`,
		"Makefile":      "lint:\n\tx\ntest:\n\tx\n",
		"biome.json":    "{}",
		"tsconfig.json": "{}",
	}))
	if e := entry(t, p, Lint); e.Source != "package.json" {
		t.Fatalf("lint from %s", e.Source)
	}
	if e := entry(t, p, Test); e.Source != "Makefile" {
		t.Fatalf("test from %s", e.Source)
	}
	if e := entry(t, p, Types); e.Source != "tsconfig.json" {
		t.Fatalf("types from %s", e.Source)
	}
}

func TestToolConfigsImplyTheirOwnCommand(t *testing.T) {
	cases := []struct {
		files  map[string]string
		check  Check
		argv   []string
		source string
		paths  bool
	}{
		{map[string]string{"package.json": "{}", "pnpm-lock.yaml": "", "biome.jsonc": "{}"}, Lint, []string{"pnpm", "exec", "biome", "lint", "."}, "biome.jsonc", true},
		{map[string]string{"package.json": "{}", "eslint.config.mjs": ""}, Lint, []string{"npm", "exec", "--no", "--", "eslint", "."}, "eslint.config.mjs", true},
		{map[string]string{"package.json": "{}", ".eslintrc.json": "{}"}, Lint, []string{"npm", "exec", "--no", "--", "eslint", "."}, ".eslintrc.json", true},
		{map[string]string{"go.mod": "module x", ".golangci.yml": ""}, Lint, []string{"golangci-lint", "run", "./..."}, ".golangci.yml", false},
		{map[string]string{"package.json": "{}", "yarn.lock": "", "tsconfig.json": "{}"}, Types, []string{"yarn", "run", "tsc", "--noEmit", "-p", "tsconfig.json"}, "tsconfig.json", false},
		{map[string]string{"package.json": "{}", "bun.lock": "", "vitest.config.ts": ""}, Test, []string{"bun", "run", "vitest", "run"}, "vitest.config.ts", false},
		{map[string]string{"package.json": "{}", "jest.config.js": ""}, Test, []string{"npm", "exec", "--no", "--", "jest"}, "jest.config.js", false},
	}
	for _, tc := range cases {
		e := entry(t, Discover(repo(t, tc.files)), tc.check)
		if !slices.Equal(e.Argv, tc.argv) || e.Source != tc.source || e.Paths != tc.paths {
			t.Fatalf("%v: entry %+v", tc.files, e)
		}
	}
}

func TestJSConfigsNeedAPackageJSON(t *testing.T) {
	p := Discover(repo(t, map[string]string{"tsconfig.json": "{}", "biome.json": "{}"}))
	if len(p.Entries) != 0 {
		t.Fatalf("entries without package.json: %+v", p.Entries)
	}
}

func TestStaleWhenASourceChanges(t *testing.T) {
	dir := repo(t, map[string]string{"Makefile": "test:\n\tx\n"})
	p := Discover(dir)
	if p.Stale(dir) {
		t.Fatal("fresh profile is stale")
	}
	if err := os.WriteFile(filepath.Join(dir, "Makefile"), []byte("test:\n\ty\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if !p.Stale(dir) {
		t.Fatal("changed Makefile did not make the profile stale")
	}
}

func TestPackageManagerIsFoundAtTheWorkspaceRoot(t *testing.T) {
	root := repo(t, map[string]string{
		"package.json":          `{"packageManager":"pnpm@9.0.0"}`,
		"apps/web/package.json": `{"scripts":{"test":"vitest"}}`,
	})
	if err := os.Mkdir(filepath.Join(root, ".git"), 0o755); err != nil {
		t.Fatal(err)
	}
	got := entry(t, Discover(filepath.Join(root, "apps/web")), Test).Argv
	if !slices.Equal(got, []string{"pnpm", "run", "test"}) {
		t.Fatalf("argv %v", got)
	}
}

func TestPackageManagerSearchStopsAtTheGitRoot(t *testing.T) {
	outer := repo(t, map[string]string{"pnpm-lock.yaml": "", "repo/package.json": `{"scripts":{"test":"x"}}`})
	if err := os.Mkdir(filepath.Join(outer, "repo", ".git"), 0o755); err != nil {
		t.Fatal(err)
	}
	got := entry(t, Discover(filepath.Join(outer, "repo")), Test).Argv
	if !slices.Equal(got, []string{"npm", "run", "test"}) {
		t.Fatalf("argv %v, a lockfile outside the repo was used", got)
	}
}

func TestATestScriptThatRunsVitestOrJestTakesOneFile(t *testing.T) {
	for _, c := range []struct {
		pkg, lock string
		want      []string
	}{
		{`{"scripts":{"test":"vitest"}}`, "pnpm-lock.yaml", []string{"pnpm", "run", "test"}},
		{`{"scripts":{"test":"jest --ci"}}`, "package-lock.json", []string{"npm", "run", "test", "--"}},
		{`{"scripts":{"test":"make test"}}`, "pnpm-lock.yaml", nil},
	} {
		p := Discover(repo(t, map[string]string{"package.json": c.pkg, c.lock: ""}))

		if e := entry(t, p, Test); !slices.Equal(e.FileArgv, c.want) {
			t.Fatalf("%s: file argv %q, want %q", c.pkg, e.FileArgv, c.want)
		}
	}
}

func TestATestToolConfigTakesOneFile(t *testing.T) {
	p := Discover(repo(t, map[string]string{"package.json": `{}`, "pnpm-lock.yaml": "", "vitest.config.ts": ""}))

	if e := entry(t, p, Test); !slices.Equal(e.FileArgv, []string{"pnpm", "exec", "vitest", "run"}) {
		t.Fatalf("file argv %q", e.FileArgv)
	}
}

func TestAnOverrideTakesOneFileOnlyWithPaths(t *testing.T) {
	for override, want := range map[string][]string{
		"checks:\n  test:\n    run: [bun, test]\n    paths: true\n": {"bun", "test"},
		"checks:\n  test:\n    run: [bun, test]\n":                  nil,
	} {
		p, err := Load(repo(t, map[string]string{"package.json": `{"scripts":{"test":"vitest"}}`, OverrideFile: override}))
		if err != nil {
			t.Fatal(err)
		}

		if e := entry(t, p, Test); !slices.Equal(e.FileArgv, want) {
			t.Fatalf("%q: file argv %q, want %q", override, e.FileArgv, want)
		}
	}
}
