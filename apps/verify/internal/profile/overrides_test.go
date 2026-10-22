package profile

import (
	"slices"
	"strings"
	"testing"
)

func TestOverridesReplaceDiscoveredEntries(t *testing.T) {
	file := "checks:\n  lint:\n    run: make check && echo done\n  types:\n    run: [pnpm, exec, tsc, --noEmit]\n"
	p, err := Load(repo(t, map[string]string{
		"Makefile":     "lint:\n\tx\n",
		"package.json": `{"scripts":{"typecheck":"tsc"}}`,
		".verify.yaml": file,
	}))
	if err != nil {
		t.Fatal(err)
	}
	lint := entry(t, p, Lint)
	if !slices.Equal(lint.Argv, []string{"sh", "-c", "make check && echo done"}) || lint.Source != ".verify.yaml" || lint.Hash != sum(file) || lint.Paths {
		t.Fatalf("lint %+v", lint)
	}
	if got := entry(t, p, Types).Argv; !slices.Equal(got, []string{"pnpm", "exec", "tsc", "--noEmit"}) {
		t.Fatalf("types %v", got)
	}
}

func TestOverridesAddSkipAndTakePaths(t *testing.T) {
	p, err := Load(repo(t, map[string]string{
		"Makefile":     "test:\n\tx\n",
		".verify.yaml": "checks:\n  test:\n    skip: true\n  security:\n    run: pnpm audit --prod\n  lint:\n    run: [pnpm, exec, eslint, .]\n    paths: true\n",
	}))
	if err != nil {
		t.Fatal(err)
	}
	if e := entry(t, p, Test); !e.Skip || e.Source != ".verify.yaml" {
		t.Fatalf("test %+v", e)
	}
	if e := entry(t, p, Security); !slices.Equal(e.Argv, []string{"sh", "-c", "pnpm audit --prod"}) {
		t.Fatalf("security %+v", e)
	}
	if e := entry(t, p, Lint); !e.Paths {
		t.Fatalf("lint %+v", e)
	}
}

func TestOverridesHoldTheUIDevServer(t *testing.T) {
	p, err := Load(repo(t, map[string]string{".verify.yaml": "ui:\n  dev_server: pnpm dev\n  url: http://localhost:5173\n"}))
	if err != nil {
		t.Fatal(err)
	}
	if p.UI == nil || !slices.Equal(p.UI.DevServer, []string{"sh", "-c", "pnpm dev"}) || p.UI.URL != "http://localhost:5173" || p.UI.Source != ".verify.yaml" {
		t.Fatalf("ui %+v", p.UI)
	}
	if _, ok := p.Entry(UI); ok {
		t.Fatal("the dev server became a check entry")
	}
}

func TestNoOverrideFileIsDiscoveryAlone(t *testing.T) {
	dir := repo(t, map[string]string{"Makefile": "test:\n\tx\n"})
	p, err := Load(dir)
	if err != nil || !slices.EqualFunc(p.Entries, Discover(dir).Entries, func(a, b Entry) bool { return a.Source == b.Source && slices.Equal(a.Argv, b.Argv) }) || p.UI != nil {
		t.Fatalf("profile %+v, %v", p, err)
	}
}

func TestInvalidOverridesAreRejected(t *testing.T) {
	cases := map[string]string{
		"checks:\n  lint:\n    command: make lint\n":             "field command not found",
		"checks:\n  format:\n    run: prettier .\n":              `unknown check "format"`,
		"checks:\n  ui:\n    run: pnpm dev\n":                    "configure the UI check under ui:, not checks:",
		"checks:\n  lint:\n    run: make lint\n    skip: true\n": "lint: use run or skip, not both",
		"checks:\n  lint:\n    paths: true\n":                    "lint: needs run or skip",
		"checks:\n  lint:\n    run: eslint .\n    paths: true\n": "lint: paths needs run as a list",
		"ui:\n  dev_server: pnpm dev\n":                          "ui: needs dev_server and url",
		"checks:\n  lint:\n    run: [\n":                         ".verify.yaml",
		"checks:\n  lint:\n    run: []\n":                        "lint: needs run or skip",
		"surprise: true\n":                                       "field surprise not found",
	}
	for file, want := range cases {
		_, err := Load(repo(t, map[string]string{".verify.yaml": file}))
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Fatalf("file %q: err %v, want %q", file, err, want)
		}
	}
}
