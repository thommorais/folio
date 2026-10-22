package runner

import (
	"context"
	"strings"
	"testing"
	"time"
)

func TestRunCapturesExitCodeAndOutput(t *testing.T) {
	r := Run(context.Background(), Command{Argv: []string{"sh", "-c", "echo out; echo err >&2; exit 3"}, Dir: t.TempDir(), Timeout: 5 * time.Second})

	if r.ExitCode != 3 {
		t.Fatalf("exit code %d", r.ExitCode)
	}
	if !strings.Contains(r.Output, "out") || !strings.Contains(r.Output, "err") {
		t.Fatalf("output %q", r.Output)
	}
	if r.Command != `sh -c "echo out; echo err >&2; exit 3"` {
		t.Fatalf("command %q", r.Command)
	}
	if r.Duration <= 0 {
		t.Fatalf("duration %v", r.Duration)
	}
}

func TestRunPassesWithZeroExit(t *testing.T) {
	r := Run(context.Background(), Command{Argv: []string{"true"}, Dir: t.TempDir(), Timeout: 5 * time.Second})
	if r.ExitCode != 0 || r.TimedOut {
		t.Fatalf("result %+v", r)
	}
}

func TestRunReportsAMissingToolAs127(t *testing.T) {
	r := Run(context.Background(), Command{Argv: []string{"folio-verify-no-such-tool"}, Dir: t.TempDir(), Timeout: 5 * time.Second})
	if r.ExitCode != 127 || !strings.Contains(r.Output, "folio-verify-no-such-tool") {
		t.Fatalf("result %+v", r)
	}
}

func TestRunKillsTheWholeProcessGroupOnTimeout(t *testing.T) {
	start := time.Now()
	r := Run(context.Background(), Command{Argv: []string{"sh", "-c", "sleep 30 & sleep 30; wait"}, Dir: t.TempDir(), Timeout: 200 * time.Millisecond})

	if !r.TimedOut || r.ExitCode != 124 {
		t.Fatalf("result %+v", r)
	}
	if elapsed := time.Since(start); elapsed > 5*time.Second {
		t.Fatalf("timeout took %v, a child kept the pipes open", elapsed)
	}
	if !strings.Contains(r.Output, "timed out after 200ms") {
		t.Fatalf("output %q", r.Output)
	}
}

func TestTrimKeepsTheTail(t *testing.T) {
	var lines []string
	for i := range 300 {
		lines = append(lines, strings.Repeat("x", 10)+" line "+string(rune('a'+i%26)))
	}
	lines = append(lines, "final error")
	out := trim(strings.Join(lines, "\n"), 50, 1<<20)

	if !strings.HasPrefix(out, "… 251 lines omitted\n") || !strings.HasSuffix(out, "final error") {
		t.Fatalf("trimmed %q", out[:80])
	}
	if got := strings.Count(out, "\n"); got != 50 {
		t.Fatalf("kept %d lines", got)
	}
}

func TestTrimCapsBytes(t *testing.T) {
	out := trim(strings.Repeat("y", 10000)+"\nend", 100, 100)
	if len(out) > 100+len("… output cut to the last 100 bytes\n") || !strings.HasSuffix(out, "end") {
		t.Fatalf("trimmed %d bytes: %q", len(out), out)
	}
}

func TestTrimLeavesShortOutputAlone(t *testing.T) {
	if got := trim("ok\n", 50, 1000); got != "ok" {
		t.Fatalf("trimmed %q", got)
	}
}
