package plan

import (
	"slices"
	"testing"

	"folio/verify/internal/profile"
)

var repoProfile = profile.Profile{Entries: []profile.Entry{
	{Check: profile.Types, Argv: []string{"pnpm", "run", "typecheck"}, Source: "package.json"},
	{Check: profile.Lint, Argv: []string{"pnpm", "exec", "biome", "lint", "."}, Source: "biome.json", Paths: true},
	{Check: profile.Test, Argv: []string{"make", "test"}, Source: "Makefile"},
}}

func step(t *testing.T, steps []Step, check profile.Check) Step {
	t.Helper()
	for _, s := range steps {
		if s.Check == check {
			return s
		}
	}
	t.Fatalf("no %s step in %+v", check, steps)
	return Step{}
}

func TestEveryCheckIsListedWithoutAScope(t *testing.T) {
	steps := Build(repoProfile, Options{})
	var got []profile.Check
	for _, s := range steps {
		got = append(got, s.Check)
	}
	if !slices.Equal(got, profile.Checks) {
		t.Fatalf("checks %v", got)
	}
	if s := step(t, steps, profile.Types); s.Status != Pending || !slices.Equal(s.Argv, []string{"pnpm", "run", "typecheck"}) {
		t.Fatalf("types %+v", s)
	}
	for _, check := range []profile.Check{profile.UI, profile.Security} {
		if s := step(t, steps, check); s.Status != NotConfigured {
			t.Fatalf("%s %+v", check, s)
		}
	}
}

func TestScopeAndSkip(t *testing.T) {
	steps := Build(repoProfile, Options{Scope: []profile.Check{profile.Types, profile.Lint}, Skip: []profile.Check{profile.Lint}})
	if len(steps) != 2 {
		t.Fatalf("steps %+v", steps)
	}
	if s := step(t, steps, profile.Lint); s.Status != Skipped || s.Reason != "--skip" {
		t.Fatalf("lint %+v", s)
	}
	if s := step(t, steps, profile.Types); s.Status != Pending {
		t.Fatalf("types %+v", s)
	}
}

func TestChangedOnlyPassesFilesToToolsThatTakePaths(t *testing.T) {
	steps := Build(repoProfile, Options{ChangedOnly: true, Changed: []string{"src/a.tsx", "README.md", "src/b.ts"}})

	lint := step(t, steps, profile.Lint)
	if !slices.Equal(lint.Argv, []string{"pnpm", "exec", "biome", "lint", "src/a.tsx", "src/b.ts"}) || !lint.ChangedOnly {
		t.Fatalf("lint %+v", lint)
	}
	types := step(t, steps, profile.Types)
	if types.ChangedOnly || types.Reason != "the command does not take file paths, so it ran on the whole repo" {
		t.Fatalf("types %+v", types)
	}
}

func TestChangedOnlySkipsAToolWithNothingToCheck(t *testing.T) {
	steps := Build(repoProfile, Options{ChangedOnly: true, Changed: []string{"README.md"}})
	if s := step(t, steps, profile.Lint); s.Status != Skipped || s.Reason != "no changed files this check covers" {
		t.Fatalf("lint %+v", s)
	}
}

func TestParseChecks(t *testing.T) {
	got, err := ParseChecks("types, lint,test")
	if err != nil || !slices.Equal(got, []profile.Check{profile.Types, profile.Lint, profile.Test}) {
		t.Fatalf("parsed %v, %v", got, err)
	}
	if _, err := ParseChecks("types,format"); err == nil || err.Error() != `unknown check "format"; use types, lint, test, ui, security` {
		t.Fatalf("err %v", err)
	}
	if got, err := ParseChecks(""); err != nil || got != nil {
		t.Fatalf("empty gave %v, %v", got, err)
	}
}

func TestOverrideSkipAndDeclaredUI(t *testing.T) {
	p := profile.Profile{
		Entries: []profile.Entry{{Check: profile.Test, Source: ".verify.yaml", Skip: true}},
		UI:      &profile.UIServer{DevServer: []string{"sh", "-c", "pnpm dev"}, URL: "http://localhost:5173", Source: ".verify.yaml"},
	}
	steps := Build(p, Options{Scope: []profile.Check{profile.Test, profile.UI}})
	if s := step(t, steps, profile.Test); s.Status != Skipped || s.Reason != ".verify.yaml" || s.Source != ".verify.yaml" {
		t.Fatalf("test %+v", s)
	}
	if s := step(t, steps, profile.UI); s.Status != Pending || s.URL != "http://localhost:5173" || !slices.Equal(s.Argv, []string{"sh", "-c", "pnpm dev"}) || s.Source != ".verify.yaml" {
		t.Fatalf("ui %+v", s)
	}
}

func TestChangedFilesAreAppendedWhenTheCommandHasNoDotPath(t *testing.T) {
	p := profile.Profile{Entries: []profile.Entry{{Check: profile.Lint, Argv: []string{"pnpm", "exec", "eslint"}, Source: ".verify.yaml", Paths: true}}}
	s := step(t, Build(p, Options{ChangedOnly: true, Changed: []string{"src/a.ts"}}), profile.Lint)
	if !slices.Equal(s.Argv, []string{"pnpm", "exec", "eslint", "src/a.ts"}) {
		t.Fatalf("argv %v", s.Argv)
	}
}
