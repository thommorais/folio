package main

import (
	"context"
	"encoding/json"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"folio/review/internal/llm"
)

type backend struct {
	t         *testing.T
	discover  []llm.DiscoverRequest
	validate  []llm.ValidateRequest
	seen      string
	findings  []llm.Finding
	verdicts  []llm.Verdict
	afterCopy func(dir string)
}

func (b *backend) Discover(_ context.Context, req llm.DiscoverRequest) ([]llm.Finding, llm.Run, error) {
	b.discover = append(b.discover, req)
	b.seen = tree(b.t, req.Dir)
	if b.afterCopy != nil {
		b.afterCopy(req.Dir)
	}
	return b.findings, llm.Run{Model: "fake", Prompt: "sha256:p", Schema: "1"}, nil
}

func (b *backend) Validate(_ context.Context, req llm.ValidateRequest) ([]llm.Verdict, llm.Run, error) {
	b.validate = append(b.validate, req)
	return b.verdicts, llm.Run{Model: "fake", Prompt: "sha256:v", Schema: "1"}, nil
}

func tree(t *testing.T, dir string) string {
	t.Helper()
	var all strings.Builder
	filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		data, _ := os.ReadFile(path)
		all.WriteString(path + "\n" + string(data) + "\n")
		return nil
	})
	return all.String()
}

func (f *fixture) agentB() *backend {
	f.t.Helper()
	b := &backend{t: f.t, findings: []llm.Finding{{Category: "correctness", Severity: "high", Claim: "A has no test", Trigger: "go test", Impact: "a regression is not caught",
		Location: llm.Location{File: "a.go", Symbol: "A", Line: 3}, Citations: []llm.Citation{{File: "a.go", Line: 3, Text: "func A() {}"}}}}}
	oldBackend, oldCopies := newBackend, copies
	newBackend = func() llm.Backend { return b }
	root := f.t.TempDir()
	copies = func() (string, error) { return root, nil }
	f.t.Cleanup(func() { newBackend, copies = oldBackend, oldCopies })
	return b
}

const secretClaim = `{"action":"finding_submitted","payload":{"id":"f1","snapshot":"%s","category":"correctness","severity":"high","claim":"ZEBRA-CLAIM","trigger":"ZEBRA-TRIGGER","impact":"ZEBRA-IMPACT","location":{"file":"a.go","line":3}}}`

func (f *fixture) submitA(id string) {
	f.t.Helper()
	_, s := f.status(id)
	body := strings.Replace(secretClaim, "%s", s.Snapshot, 1)
	if code, out, errOut := f.run("submit", id, "--as", "a", "--file", f.file("f.json", body), "--expected-revision", "3"); code != 0 {
		f.t.Fatalf("submit exit %d: %s%s", code, out, errOut)
	}
}

func TestDiscoverGivesBNoTextFromTheFindingsOfA(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	id := f.start()
	f.submitA(id)

	code, out, errOut := f.run("discover", id, "--as", "b")

	if code != 0 || len(b.discover) != 1 {
		t.Fatalf("exit %d calls %d out %q err %q", code, len(b.discover), out, errOut)
	}
	sent, _ := json.Marshal(b.discover[0])
	for _, secret := range []string{"ZEBRA-CLAIM", "ZEBRA-TRIGGER", "ZEBRA-IMPACT"} {
		if strings.Contains(string(sent), secret) || strings.Contains(b.seen, secret) {
			t.Fatalf("agent B saw %s", secret)
		}
	}
	req := b.discover[0]
	if !strings.Contains(req.Diff, "+func A() {}") || !strings.Contains(req.Verification, `"failed":true`) || req.Snapshot == "" {
		t.Fatalf("request %+v", req)
	}
	if !strings.Contains(b.seen, "func A() {}") || strings.Contains(b.seen, "/.git/") {
		t.Fatalf("the copy holds:\n%s", b.seen)
	}
}

func TestDiscoverStoresTheFindingsOfBAndTheRun(t *testing.T) {
	f := setup(t, report, 1, nil)
	f.agentB()
	id := f.start()
	f.sent = nil

	f.run("discover", id, "--as", "b")

	if got := f.lastReview(); got.ID != id || got.Status != "incomplete" {
		t.Fatalf("sent %+v", got)
	}
	code, out, _ := f.run("findings", id, "--format", "json")
	var rows []findingRow
	json.Unmarshal([]byte(out), &rows)
	if code != 0 || len(rows) != 1 || rows[0].Author != "agent_b" || rows[0].Claim != "A has no test" || rows[0].State != "open" {
		t.Fatalf("exit %d findings %s", code, out)
	}
	events := f.events(id)
	if !strings.Contains(events, `"action":"discovery_completed"`) || !strings.Contains(events, `"model":"fake"`) || !strings.Contains(events, `"text":"func A() {}"`) {
		t.Fatalf("events %s", events)
	}
}

func TestDiscoverRunsOncePerSnapshot(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	id := f.start()
	f.run("discover", id, "--as", "b")

	code, _, errOut := f.run("discover", id, "--as", "b")

	if code != 2 || !strings.Contains(errOut, "already") || len(b.discover) != 1 {
		t.Fatalf("exit %d stderr %q calls %d", code, errOut, len(b.discover))
	}
}

func TestDiscoverOnStaleCodeDoesNotCallTheModel(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	id := f.start()
	write(t, f.dir, "a.go", "package a\n\nfunc Later() {}\n")

	code, _, errOut := f.run("discover", id, "--as", "b")

	if code != 2 || !strings.Contains(errOut, "changed") || len(b.discover) != 0 {
		t.Fatalf("exit %d stderr %q calls %d", code, errOut, len(b.discover))
	}
}

func TestDiscoverAndValidateRunOnlyAsB(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	id := f.start()

	for _, cmd := range []string{"discover", "validate"} {
		if code, _, errOut := f.run(cmd, id, "--as", "a"); code != 2 || !strings.Contains(errOut, "--as b") {
			t.Fatalf("%s: exit %d stderr %q", cmd, code, errOut)
		}
	}
	if len(b.discover)+len(b.validate) != 0 {
		t.Fatal("the model was called")
	}
}

func TestValidateIsRefusedUntilTheFindingsOfBAreStored(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	id := f.start()
	f.submitA(id)
	before := f.events(id)

	code, _, errOut := f.run("validate", id, "--as", "b")

	if code != 2 || !strings.Contains(errOut, "discover") || len(b.validate) != 0 || f.events(id) != before {
		t.Fatalf("exit %d stderr %q calls %d", code, errOut, len(b.validate))
	}
}

func TestValidateRecordsTheStanceOfBOnEachFindingOfA(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	b.verdicts = []llm.Verdict{{Finding: "f1", Stance: "disputed", Rationale: "A has a guard", Citations: []llm.Citation{{File: "a.go", Line: 3, Text: "func A() {}"}}}}
	id := f.start()
	f.submitA(id)
	f.run("discover", id, "--as", "b")
	f.sent = nil

	code, out, errOut := f.run("validate", id, "--as", "b")

	if code != 0 || len(b.validate) != 1 {
		t.Fatalf("exit %d out %q err %q", code, out, errOut)
	}
	if got := f.lastReview(); got.ID != id || got.Status != "incomplete" {
		t.Fatalf("sent %+v", got)
	}
	req := b.validate[0]
	if len(req.Findings) != 1 || req.Findings[0].Claim != "ZEBRA-CLAIM" || len(req.Own) != 1 || req.Own[0].Claim != "A has no test" {
		t.Fatalf("request %+v", req)
	}
	_, list, _ := f.run("findings", id, "--state", "disputed", "--format", "json")
	if !strings.Contains(list, `"id":"f1"`) || !strings.Contains(list, `"agent_b":"disputed"`) {
		t.Fatalf("findings %s", list)
	}
	if _, s := f.status(id); s.Status != "incomplete" || !contains(s.Reasons, "finding f1 is disputed") {
		t.Fatalf("status %+v", s)
	}
}

func TestValidateWithNothingToAssessDoesNotCallTheModel(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	id := f.start()
	f.run("discover", id, "--as", "b")

	code, out, _ := f.run("validate", id, "--as", "b")

	if code != 0 || !strings.Contains(out, "no findings of agent_a") || len(b.validate) != 0 {
		t.Fatalf("exit %d out %q calls %d", code, out, len(b.validate))
	}
}

func TestTheCopyIsRemovedAfterTheRun(t *testing.T) {
	f := setup(t, report, 1, nil)
	b := f.agentB()
	var dir string
	b.afterCopy = func(d string) { dir = d }
	id := f.start()

	f.run("discover", id, "--as", "b")

	if _, err := os.Stat(dir); dir == "" || !os.IsNotExist(err) {
		t.Fatalf("copy %q still exists: %v", dir, err)
	}
}
