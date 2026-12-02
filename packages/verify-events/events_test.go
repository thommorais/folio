package events

import (
	"bytes"
	"errors"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func TestEncodeWritesOneEventPerLineAndDecodesBack(t *testing.T) {
	at := time.Date(2026, 10, 22, 12, 0, 0, 0, time.UTC)
	code := 1
	sent := []Event{
		{Type: RunStarted, RunID: "r1", At: at, Repo: "https://github.com/acme/app.git", Path: "apps/web", Goal: "make labels green",
			Checks: []Check{{Name: "types", Status: Pending}, {Name: "ui", Status: NotConfigured}}},
		{Type: CheckStarted, RunID: "r1", At: at, Check: &Check{Name: "types", Status: Running, Command: "pnpm run typecheck", Source: "package.json"}},
		{Type: CheckFinished, RunID: "r1", At: at, Check: &Check{Name: "types", Status: Fail, ExitCode: &code, DurationMS: 900, Output: "a\nb"}},
		{Type: Judged, RunID: "r1", At: at, Judgment: &Judgment{Kind: "ui", Verdict: "labels are green"}},
		{Type: RunFinished, RunID: "r1", At: at, Failed: true},
	}
	var wire bytes.Buffer
	enc := NewEncoder(&wire)
	for _, e := range sent {
		if err := enc.Encode(e); err != nil {
			t.Fatal(err)
		}
	}
	if lines := strings.Count(wire.String(), "\n"); lines != len(sent) {
		t.Fatalf("%d lines for %d events:\n%s", lines, len(sent), wire.String())
	}

	dec := NewDecoder(&wire)
	for i, want := range sent {
		got, err := dec.Decode()
		if err != nil {
			t.Fatalf("event %d: %v", i, err)
		}
		if got.Type != want.Type || got.RunID != want.RunID || !got.At.Equal(want.At) {
			t.Fatalf("event %d: %+v", i, got)
		}
	}
	if _, err := dec.Decode(); !errors.Is(err, io.EOF) {
		t.Fatalf("after the last event: %v", err)
	}
}

func TestDecodeKeepsCheckAndRunDetails(t *testing.T) {
	line := `{"type":"check_finished","run_id":"r1","at":"2026-10-22T12:00:00Z","check":{"name":"lint","status":"pass","command":"make lint","source":"Makefile","exit_code":0,"duration_ms":12,"output":"ok","scope":"changed"}}` + "\n"
	got, err := NewDecoder(strings.NewReader(line)).Decode()
	if err != nil {
		t.Fatal(err)
	}
	c := got.Check
	if c == nil || c.Name != "lint" || c.Status != Pass || *c.ExitCode != 0 || c.DurationMS != 12 || c.Scope != "changed" || c.Source != "Makefile" {
		t.Fatalf("check %+v", c)
	}
}

func TestDecodeRejectsAnUnknownType(t *testing.T) {
	_, err := NewDecoder(strings.NewReader(`{"type":"surprise","run_id":"r1"}` + "\n")).Decode()
	if err == nil || !strings.Contains(err.Error(), `unknown event type "surprise"`) {
		t.Fatalf("err %v", err)
	}
}

func TestDecodeReadsLongOutput(t *testing.T) {
	var wire bytes.Buffer
	long := strings.Repeat("x", 200_000)
	if err := NewEncoder(&wire).Encode(Event{Type: CheckFinished, RunID: "r1", Check: &Check{Name: "test", Status: Fail, Output: long}}); err != nil {
		t.Fatal(err)
	}
	got, err := NewDecoder(&wire).Decode()
	if err != nil || got.Check.Output != long {
		t.Fatalf("decode: %v, %d bytes", err, len(got.Check.Output))
	}
}

func TestSocketPathFollowsTheDesktopConfigDir(t *testing.T) {
	t.Setenv("FOLIO_DESKTOP_CONFIG_DIR", "/tmp/folio-desk")
	got, err := SocketPath()
	if err != nil || got != filepath.Join("/tmp/folio-desk", "verify.sock") {
		t.Fatalf("path %q, %v", got, err)
	}
}

func TestConfigDirFollowsTheDesktopConfigDir(t *testing.T) {
	t.Setenv("FOLIO_DESKTOP_CONFIG_DIR", "/tmp/folio-desk")
	got, err := ConfigDir()
	if err != nil || got != "/tmp/folio-desk" {
		t.Fatalf("dir %q, %v", got, err)
	}
}

func TestConfigDirDefaultsToTheUserConfigDir(t *testing.T) {
	t.Setenv("FOLIO_DESKTOP_CONFIG_DIR", "")
	base, err := os.UserConfigDir()
	if err != nil {
		t.Skip(err)
	}
	got, err := ConfigDir()
	if err != nil || got != filepath.Join(base, "folio-desktop") {
		t.Fatalf("dir %q, %v", got, err)
	}
}

func TestAReviewEventRoundTrips(t *testing.T) {
	at := time.Date(2026, 12, 2, 12, 0, 0, 0, time.UTC)
	sent := Event{Type: ReviewChanged, At: at, Review: &Review{
		ID: "rv_1a2b", Repo: "git@github.com:thom/folio.git", Dir: "/src/folio", Goal: "gate the release", Status: "awaiting_human",
	}}
	var wire bytes.Buffer
	if err := NewEncoder(&wire).Encode(sent); err != nil {
		t.Fatal(err)
	}
	got, err := NewDecoder(&wire).Decode()
	if err != nil || got.Type != ReviewChanged || got.Review == nil || *got.Review != *sent.Review {
		t.Fatalf("decode: %+v, %v", got, err)
	}
}
