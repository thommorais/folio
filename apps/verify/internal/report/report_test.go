package report

import (
	"encoding/json"
	"strings"
	"testing"
)

func code(n int) *int { return &n }

func sample() Report {
	return Report{
		Repo: "https://github.com/acme/app.git",
		Goal: "make labels green",
		Measured: Measured{Checks: []Check{
			{Name: "types", Status: Pass, Command: "pnpm run typecheck", Source: "package.json", ExitCode: code(0), DurationMS: 1200, Scope: "all"},
			{Name: "lint", Status: Fail, Command: "pnpm exec biome lint src/a.tsx", Source: "biome.json", ExitCode: code(1), DurationMS: 300, Output: "src/a.tsx:3 unused import", Scope: "changed"},
			{Name: "ui", Status: NotConfigured},
		}},
	}
}

func TestJSONKeepsMeasuredAndJudgmentApart(t *testing.T) {
	raw, err := sample().JSON()
	if err != nil {
		t.Fatal(err)
	}
	var decoded map[string]any
	if err := json.Unmarshal(raw, &decoded); err != nil {
		t.Fatal(err)
	}
	if _, ok := decoded["measured"].(map[string]any)["checks"]; !ok {
		t.Fatalf("no measured.checks in %s", raw)
	}
	if judgment, ok := decoded["judgment"].([]any); !ok || len(judgment) != 0 {
		t.Fatalf("judgment %v, want an empty list", decoded["judgment"])
	}
	ui := decoded["measured"].(map[string]any)["checks"].([]any)[2].(map[string]any)
	if ui["exit_code"] != nil || ui["status"] != "not_configured" {
		t.Fatalf("ui %v", ui)
	}
}

func TestFailedWhenAnyCheckFails(t *testing.T) {
	r := sample()
	if !r.Failed() {
		t.Fatal("a failing lint did not fail the report")
	}
	r.Measured.Checks[1].Status = Pass
	if r.Failed() {
		t.Fatal("not_configured failed the report")
	}
}

func TestTextShowsEachCheckAndFailingOutput(t *testing.T) {
	text := sample().Text()
	for _, want := range []string{
		"make labels green",
		"pass  types  pnpm run typecheck  (package.json)  1.2s",
		"fail  lint   pnpm exec biome lint src/a.tsx  (biome.json)  300ms  changed files only",
		"      src/a.tsx:3 unused import",
		"--    ui     not configured",
	} {
		if !strings.Contains(text, want) {
			t.Fatalf("text missing %q:\n%s", want, text)
		}
	}
}

func TestTextSaysWhetherTheDesktopReceivedTheRun(t *testing.T) {
	r := sample()
	if strings.Contains(r.Text(), "desktop") {
		t.Fatal("a report without desktop status mentioned the desktop")
	}
	r.Desktop = &Desktop{Connected: true}
	if !strings.Contains(r.Text(), "\ndesktop: streamed to the folio desktop app\n") {
		t.Fatalf("connected text:\n%s", r.Text())
	}
	r.Desktop = &Desktop{Reason: "no desktop listening at /x/verify.sock"}
	if !strings.Contains(r.Text(), "\ndesktop: not connected, no desktop listening at /x/verify.sock\n") {
		t.Fatalf("disconnected text:\n%s", r.Text())
	}
}

func TestTextShowsTheEvidenceOfAJudgment(t *testing.T) {
	r := Report{Repo: "app", Judgment: []Judgment{{Kind: "proposal", Check: "lint", Verdict: "The repo uses eslint.", Lines: []string{"checks:"}, Evidence: "package.json:3"}}}

	text := r.Text()

	for _, want := range []string{"judgment (proposal, lint): The repo uses eslint.", "      checks:", "      evidence: package.json:3"} {
		if !strings.Contains(text, want) {
			t.Fatalf("missing %q:\n%s", want, text)
		}
	}
}
