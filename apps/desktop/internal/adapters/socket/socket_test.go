package socket

import (
	"context"
	"net"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"

	events "folio/verify-events"

	"folio/desktop/internal/domain"
)

func shortDir(t *testing.T) string {
	t.Helper()
	dir, err := os.MkdirTemp("/tmp", "fd")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	return dir
}

type collected struct {
	mu      sync.Mutex
	updates []domain.RunUpdate
	reviews []domain.Review
}

func (c *collected) review(r domain.Review) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.reviews = append(c.reviews, r)
}

func (c *collected) waitForReview(t *testing.T) domain.Review {
	t.Helper()
	deadline := time.Now().Add(3 * time.Second)
	for time.Now().Before(deadline) {
		c.mu.Lock()
		if len(c.reviews) > 0 {
			r := c.reviews[0]
			c.mu.Unlock()
			return r
		}
		c.mu.Unlock()
		time.Sleep(10 * time.Millisecond)
	}
	t.Fatal("no review arrived")
	return domain.Review{}
}

func (c *collected) apply(u domain.RunUpdate) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.updates = append(c.updates, u)
}

func (c *collected) kinds() []domain.RunUpdateKind {
	c.mu.Lock()
	defer c.mu.Unlock()
	var out []domain.RunUpdateKind
	for _, u := range c.updates {
		out = append(out, u.Kind)
	}
	return out
}

func (c *collected) waitFor(t *testing.T, n int) []domain.RunUpdate {
	t.Helper()
	deadline := time.Now().Add(3 * time.Second)
	for time.Now().Before(deadline) {
		c.mu.Lock()
		if len(c.updates) >= n {
			out := append([]domain.RunUpdate(nil), c.updates...)
			c.mu.Unlock()
			return out
		}
		c.mu.Unlock()
		time.Sleep(10 * time.Millisecond)
	}
	t.Fatalf("got %v, wanted %d updates", c.kinds(), n)
	return nil
}

func start(t *testing.T, path string) (*collected, context.CancelFunc, <-chan error) {
	t.Helper()
	c := &collected{}
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan error, 1)
	go func() { done <- New(path).WithReviews(c.review).Listen(ctx, c.apply) }()
	deadline := time.Now().Add(2 * time.Second)
	for {
		if conn, err := net.Dial("unix", path); err == nil {
			conn.Close()
			break
		}
		if time.Now().After(deadline) {
			cancel()
			t.Fatalf("socket never opened: %v", <-done)
		}
		time.Sleep(10 * time.Millisecond)
	}
	t.Cleanup(cancel)
	return c, cancel, done
}

func send(t *testing.T, path string, evs ...events.Event) net.Conn {
	t.Helper()
	conn, err := net.Dial("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	enc := events.NewEncoder(conn)
	for _, e := range evs {
		if err := enc.Encode(e); err != nil {
			t.Fatal(err)
		}
	}
	return conn
}

func TestListenMapsEventsToRunUpdates(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	c, _, _ := start(t, path)
	exit := 1
	conn := send(t, path,
		events.Event{Type: events.RunStarted, RunID: "r1", Goal: "green", Path: "apps/web", Checks: []events.Check{{Name: "test", Status: events.Pending, Command: "make test"}}},
		events.Event{Type: events.CheckFinished, RunID: "r1", Check: &events.Check{Name: "test", Status: events.Fail, ExitCode: &exit, DurationMS: 1500, Output: "boom", Source: "Makefile"}},
		events.Event{Type: events.RunFinished, RunID: "r1", Failed: true},
	)
	conn.Close()

	got := c.waitFor(t, 3)
	if got[0].Kind != domain.RunStarted || got[0].Goal != "green" || got[0].Path != "apps/web" || got[0].Checks[0].State != domain.CheckPending || got[0].Checks[0].Command != "make test" {
		t.Fatalf("started %+v", got[0])
	}
	check := got[1].Check
	if got[1].Kind != domain.CheckFinished || check.State != domain.CheckFail || *check.ExitCode != 1 || check.Duration != 1500*time.Millisecond || check.Output != "boom" || check.Source != "Makefile" {
		t.Fatalf("finished %+v %+v", got[1], check)
	}
	if got[2].Kind != domain.RunFinished || !got[2].Failed {
		t.Fatalf("run finished %+v", got[2])
	}
	time.Sleep(50 * time.Millisecond)
	if kinds := c.kinds(); len(kinds) != 3 {
		t.Fatalf("a finished run was also marked lost: %v", kinds)
	}
}

func TestListenHandsAReviewToTheReviewsAndNotToTheRuns(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	c, _, _ := start(t, path)
	at := time.Date(2026, 12, 2, 10, 0, 0, 0, time.UTC)
	conn := send(t, path, events.Event{Type: events.ReviewChanged, At: at, Review: &events.Review{
		ID: "rv_a", Repo: "git@github.com:thom/folio.git", Dir: "/src/folio", Goal: "gate", Status: "awaiting_human",
	}})
	conn.Close()

	got := c.waitForReview(t)
	want := domain.Review{ID: "rv_a", Repo: "git@github.com:thom/folio.git", Dir: "/src/folio", Goal: "gate", Status: "awaiting_human", At: at}
	if got != want {
		t.Fatalf("review %+v", got)
	}
	time.Sleep(50 * time.Millisecond)
	if kinds := c.kinds(); len(kinds) != 0 {
		t.Fatalf("run updates %v", kinds)
	}
}

func TestAConnectionThatEndsEarlyLosesItsRun(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	c, _, _ := start(t, path)
	conn := send(t, path, events.Event{Type: events.RunStarted, RunID: "r2"})
	c.waitFor(t, 1)
	conn.Close()

	got := c.waitFor(t, 2)
	if got[1].Kind != domain.RunLost || got[1].RunID != "r2" {
		t.Fatalf("updates %+v", got)
	}
}

func TestGarbageEndsOnlyThatConnection(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	c, _, _ := start(t, path)
	bad, err := net.Dial("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	bad.Write([]byte("not json\n"))
	bad.Close()

	conn := send(t, path, events.Event{Type: events.RunStarted, RunID: "r3"}, events.Event{Type: events.RunFinished, RunID: "r3"})
	conn.Close()
	if got := c.waitFor(t, 2); got[0].RunID != "r3" || got[1].Kind != domain.RunFinished {
		t.Fatalf("updates %+v", got)
	}
}

func TestSocketIsPrivateAndRemovedOnStop(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	_, cancel, done := start(t, path)
	info, err := os.Stat(path)
	if err != nil || info.Mode().Perm() != 0o600 {
		t.Fatalf("socket mode %v, %v", info.Mode().Perm(), err)
	}
	cancel()
	if err := <-done; err != nil {
		t.Fatalf("Listen returned %v after cancel", err)
	}
	if _, err := os.Stat(path); !os.IsNotExist(err) {
		t.Fatalf("socket file left behind: %v", err)
	}
}

func TestStaleSocketFileIsReplaced(t *testing.T) {
	dir := shortDir(t)
	path := filepath.Join(dir, "verify.sock")
	if err := os.WriteFile(path, []byte("stale"), 0o600); err != nil {
		t.Fatal(err)
	}
	start(t, path)
}

func TestAnotherListenerKeepsTheSocket(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	start(t, path)
	err := New(path).Listen(context.Background(), func(domain.RunUpdate) {})
	if err == nil || !strings.Contains(err.Error(), "another folio desktop is listening at "+path) {
		t.Fatalf("err %v", err)
	}
}

func TestListenCreatesTheConfigDir(t *testing.T) {
	path := filepath.Join(shortDir(t), "nested", "verify.sock")
	start(t, path)
}

func TestJudgmentsKeepTheirCheckAndLines(t *testing.T) {
	path := filepath.Join(shortDir(t), "verify.sock")
	c, _, _ := start(t, path)
	conn := send(t, path,
		events.Event{Type: events.RunStarted, RunID: "r4"},
		events.Event{Type: events.Judged, RunID: "r4", Judgment: &events.Judgment{Kind: "failure", Check: "lint", Verdict: "One import is not used.", Lines: []string{"src/a.ts:3 unused"}}},
		events.Event{Type: events.RunFinished, RunID: "r4", Failed: true},
	)
	conn.Close()
	got := c.waitFor(t, 3)[1]
	j := got.Judgment
	if got.Kind != domain.Judged || j == nil || j.Kind != "failure" || j.Check != "lint" || j.Verdict != "One import is not used." || len(j.Lines) != 1 || j.Lines[0] != "src/a.ts:3 unused" {
		t.Fatalf("judgment %+v %+v", got, j)
	}
}
