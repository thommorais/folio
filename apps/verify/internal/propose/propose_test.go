package propose

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"folio/verify/internal/llm"
	"folio/verify/internal/profile"
)

func repo(t *testing.T, files map[string]string) string {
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

const pkg = "{\n  \"devDependencies\": {\n    \"eslint\": \"^9.0.0\"\n  }\n}\n"

func lint(evidence ...llm.Evidence) llm.Proposal {
	return llm.Proposal{Check: "lint", Run: []string{"pnpm", "exec", "eslint", "."}, Paths: true, Reason: "The repo uses eslint.", Evidence: evidence}
}

func TestGroundKeepsProposalsWhoseEvidenceIsInTheRepo(t *testing.T) {
	dir := repo(t, map[string]string{"package.json": pkg})

	kept, notes := Ground(dir, []string{"lint"}, []llm.Proposal{lint(llm.Evidence{File: "package.json", Line: 3, Text: `"eslint": "^9.0.0"`})})

	if len(kept) != 1 || len(notes) != 0 {
		t.Fatalf("kept %+v notes %q", kept, notes)
	}
}

func TestGroundDropsEvidenceThatDoesNotMatchTheFile(t *testing.T) {
	dir := repo(t, map[string]string{"package.json": pkg})
	cases := map[string]llm.Evidence{
		"wrong line":     {File: "package.json", Line: 2, Text: `"eslint": "^9.0.0"`},
		"past the end":   {File: "package.json", Line: 40, Text: `"eslint"`},
		"no such file":   {File: "eslint.config.js", Line: 1, Text: "export default"},
		"outside repo":   {File: "../package.json", Line: 3, Text: `"eslint"`},
		"absolute path":  {File: filepath.Join(dir, "package.json"), Line: 3, Text: `"eslint"`},
		"empty text":     {File: "package.json", Line: 3, Text: "  "},
		"line zero":      {File: "package.json", Line: 0, Text: `"eslint"`},
		"text rewritten": {File: "package.json", Line: 3, Text: `eslint version 9`},
	}
	for name, ev := range cases {
		t.Run(name, func(t *testing.T) {
			kept, notes := Ground(dir, []string{"lint"}, []llm.Proposal{lint(ev)})

			if len(kept) != 0 || len(notes) != 1 || !strings.Contains(notes[0], "lint") {
				t.Fatalf("kept %+v notes %q", kept, notes)
			}
		})
	}
}

func TestGroundKeepsOnlyTheGroundedEvidence(t *testing.T) {
	dir := repo(t, map[string]string{"package.json": pkg})

	kept, _ := Ground(dir, []string{"lint"}, []llm.Proposal{lint(
		llm.Evidence{File: "package.json", Line: 3, Text: `"eslint": "^9.0.0"`},
		llm.Evidence{File: "nope.json", Line: 1, Text: "x"},
	)})

	if len(kept) != 1 || len(kept[0].Evidence) != 1 || kept[0].Evidence[0].File != "package.json" {
		t.Fatalf("kept %+v", kept)
	}
}

func TestGroundDropsProposalsForChecksNotAskedOrWithoutACommand(t *testing.T) {
	dir := repo(t, map[string]string{"package.json": pkg})
	ev := llm.Evidence{File: "package.json", Line: 3, Text: `"eslint"`}
	asShell := lint(ev)
	asShell.Run = []string{"sh", "-c", "eslint ."}
	empty := lint(ev)
	empty.Run = nil
	other := lint(ev)
	other.Check = "test"

	kept, notes := Ground(dir, []string{"lint"}, []llm.Proposal{asShell, empty, other})

	if len(kept) != 0 || len(notes) != 3 {
		t.Fatalf("kept %+v notes %q", kept, notes)
	}
}

func TestJudgmentCarriesTheSnippetAndTheEvidence(t *testing.T) {
	p := lint(llm.Evidence{File: "package.json", Line: 3, Text: `"eslint": "^9.0.0"`}, llm.Evidence{File: ".github/workflows/ci.yml", Line: 12, Text: "pnpm lint"})

	j := Judgment(p)

	if j.Kind != "proposal" || j.Check != "lint" || j.Verdict != "The repo uses eslint." {
		t.Fatalf("judgment %+v", j)
	}
	want := []string{"checks:", "  lint:", "    run: [pnpm, exec, eslint, .]", "    paths: true"}
	if !slices.Equal(j.Lines, want) {
		t.Fatalf("lines %q", j.Lines)
	}
	if j.Evidence != "package.json:3, .github/workflows/ci.yml:12" {
		t.Fatalf("evidence %q", j.Evidence)
	}
}

func TestWriteCreatesVerifyYamlThatLoads(t *testing.T) {
	dir := repo(t, map[string]string{"package.json": pkg})

	written, notes, err := Write(dir, []llm.Proposal{lint(llm.Evidence{File: "package.json", Line: 3, Text: `"eslint"`})})
	if err != nil {
		t.Fatal(err)
	}

	if !slices.Equal(written, []string{"lint"}) || len(notes) != 0 {
		t.Fatalf("written %q notes %q", written, notes)
	}
	p, err := profile.Load(dir)
	if err != nil {
		t.Fatal(err)
	}
	e, ok := p.Entry(profile.Lint)
	if !ok || !slices.Equal(e.Argv, []string{"pnpm", "exec", "eslint", "."}) || !e.Paths || e.Source != profile.OverrideFile {
		t.Fatalf("entry %+v", e)
	}
}

func TestWriteKeepsWhatVerifyYamlAlreadyHolds(t *testing.T) {
	existing := "# team config\nchecks:\n  lint:\n    run: make lint # ours\nui:\n  dev_server: pnpm dev\n  url: http://localhost:5173\n"
	dir := repo(t, map[string]string{"package.json": pkg, ".verify.yaml": existing})
	types := llm.Proposal{Check: "types", Run: []string{"pnpm", "exec", "tsc", "--noEmit"}, Reason: "r", Evidence: []llm.Evidence{{File: "package.json", Line: 1, Text: "{"}}}

	written, notes, err := Write(dir, []llm.Proposal{lint(llm.Evidence{File: "package.json", Line: 3, Text: `"eslint"`}), types})
	if err != nil {
		t.Fatal(err)
	}

	if !slices.Equal(written, []string{"types"}) || len(notes) != 1 || !strings.Contains(notes[0], "lint") {
		t.Fatalf("written %q notes %q", written, notes)
	}
	raw, _ := os.ReadFile(filepath.Join(dir, ".verify.yaml"))
	for _, want := range []string{"# team config", "run: make lint # ours", "dev_server: pnpm dev", "types:"} {
		if !strings.Contains(string(raw), want) {
			t.Fatalf(".verify.yaml lost %q:\n%s", want, raw)
		}
	}
	p, err := profile.Load(dir)
	if err != nil {
		t.Fatal(err)
	}
	if e, _ := p.Entry(profile.Lint); !slices.Equal(e.Argv, []string{"sh", "-c", "make lint"}) {
		t.Fatalf("lint changed: %+v", e)
	}
}

func TestWriteLeavesAnInvalidVerifyYamlAlone(t *testing.T) {
	broken := "checks: [not, a, map]\n"
	dir := repo(t, map[string]string{"package.json": pkg, ".verify.yaml": broken})

	_, _, err := Write(dir, []llm.Proposal{lint(llm.Evidence{File: "package.json", Line: 3, Text: `"eslint"`})})

	raw, _ := os.ReadFile(filepath.Join(dir, ".verify.yaml"))
	if err == nil || string(raw) != broken {
		t.Fatalf("err %v file %q", err, raw)
	}
}
