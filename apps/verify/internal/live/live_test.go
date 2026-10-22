package live

import (
	"net"
	"os"
	"path/filepath"
	"testing"
	"time"

	events "folio/verify-events"

	"folio/verify/internal/report"
)

func socket(t *testing.T) (string, net.Listener) {
	t.Helper()
	dir, err := os.MkdirTemp("/tmp", "fv")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	path := filepath.Join(dir, "verify.sock")
	ln, err := net.Listen("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { ln.Close() })
	return path, ln
}

func received(t *testing.T, ln net.Listener) <-chan []events.Event {
	t.Helper()
	out := make(chan []events.Event, 1)
	go func() {
		conn, err := ln.Accept()
		if err != nil {
			out <- nil
			return
		}
		defer conn.Close()
		dec := events.NewDecoder(conn)
		var got []events.Event
		for {
			e, err := dec.Decode()
			if err != nil {
				out <- got
				return
			}
			got = append(got, e)
		}
	}()
	return out
}

func TestSessionStreamsARun(t *testing.T) {
	path, ln := socket(t)
	got := received(t, ln)

	s := Dial(path)
	s.Start(report.Report{Repo: "repo", Path: "apps/web", Goal: "green labels"}, []report.Check{{Name: "types", Status: events.Pending}, {Name: "ui", Status: events.NotConfigured}})
	s.CheckStarted(report.Check{Name: "types", Command: "tsc"})
	s.CheckFinished(report.Check{Name: "types", Status: events.Pass})
	s.Finish(false)
	if !s.Connected() {
		t.Fatal("session reports a lost desktop")
	}

	var run []events.Event
	select {
	case run = <-got:
	case <-time.After(2 * time.Second):
		t.Fatal("desktop received nothing")
	}
	want := []events.Type{events.RunStarted, events.CheckStarted, events.CheckFinished, events.RunFinished}
	if len(run) != len(want) {
		t.Fatalf("events %+v", run)
	}
	for i, e := range run {
		if e.Type != want[i] || e.RunID != run[0].RunID || e.RunID == "" || e.At.IsZero() {
			t.Fatalf("event %d %+v", i, e)
		}
	}
	if run[0].Goal != "green labels" || run[0].Path != "apps/web" || len(run[0].Checks) != 2 {
		t.Fatalf("run_started %+v", run[0])
	}
	if run[1].Check.Status != events.Running || run[1].Check.Command != "tsc" {
		t.Fatalf("check_started %+v", run[1].Check)
	}
}

func TestNoDesktopMeansNotConnectedAndNoErrors(t *testing.T) {
	s := Dial(filepath.Join(os.TempDir(), "folio-verify-no-desktop.sock"))
	s.Start(report.Report{}, nil)
	s.CheckStarted(report.Check{Name: "types"})
	s.Finish(true)
	if s.Connected() {
		t.Fatal("connected without a desktop")
	}
}

func TestADesktopThatGoesAwayStopsTheStream(t *testing.T) {
	path, ln := socket(t)
	accepted := make(chan net.Conn, 1)
	go func() {
		conn, _ := ln.Accept()
		accepted <- conn
	}()
	s := Dial(path)
	s.Start(report.Report{}, nil)
	conn := <-accepted
	conn.Close()
	ln.Close()

	done := make(chan struct{})
	go func() {
		for range 50 {
			s.CheckFinished(report.Check{Name: "test", Output: string(make([]byte, 64<<10))})
		}
		s.Finish(false)
		close(done)
	}()
	select {
	case <-done:
	case <-time.After(5 * time.Second):
		t.Fatal("sending to a closed desktop blocked")
	}
	if s.Connected() {
		t.Fatal("still connected after the desktop went away")
	}
}
