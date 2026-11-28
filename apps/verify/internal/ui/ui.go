package ui

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"time"

	"folio/verify/internal/profile"
	"folio/verify/internal/report"
	"folio/verify/internal/runner"
)

type CaptureRequest struct {
	Repo       string
	URL        string
	Screenshot string
	Timeout    time.Duration
}

type Page struct {
	Status  int      `json:"status"`
	Title   string   `json:"title"`
	Errors  []string `json:"errors"`
	Console []string `json:"console"`
	Error   string   `json:"error"`
}

type Browser interface {
	Capture(ctx context.Context, req CaptureRequest) (Page, error)
}

type Unavailable struct{ Reason string }

func (u Unavailable) Error() string { return u.Reason }

type Options struct {
	Repo       string
	DevServer  []string
	URL        string
	Screenshot string
	Timeout    time.Duration
	Browser    Browser
}

const poll = 250 * time.Millisecond

func Run(ctx context.Context, o Options) report.Check {
	start := time.Now()
	c := report.Check{Name: string(profile.UI), Command: runner.Display(o.DevServer)}
	var log []string
	finish := func(status report.Status) report.Check {
		c.Status = status
		c.DurationMS = time.Since(start).Milliseconds()
		c.Output = strings.Join(log, "\n")
		return c
	}

	if answers(ctx, o.URL) {
		c.Reason = "a server already answers at " + o.URL + ", so the dev server did not start"
	} else {
		server, err := startServer(ctx, o)
		if server != nil {
			defer server.stop()
		}
		if err != nil {
			log = append(log, err.Error())
			if server != nil {
				log = append(log, server.output())
			}
			return finish(report.Fail)
		}
	}

	if err := os.MkdirAll(filepath.Dir(o.Screenshot), 0o755); err != nil {
		log = append(log, err.Error())
		return finish(report.Fail)
	}
	page, err := o.Browser.Capture(ctx, CaptureRequest{Repo: o.Repo, URL: o.URL, Screenshot: o.Screenshot, Timeout: o.Timeout})
	var unavailable Unavailable
	if errors.As(err, &unavailable) {
		c.Reason = unavailable.Reason
		return finish(report.Skipped)
	}
	if err != nil {
		log = append(log, err.Error())
		return finish(report.Fail)
	}

	failed := false
	if page.Error != "" {
		log = append(log, fmt.Sprintf("GET %s failed: %s", o.URL, page.Error))
		failed = true
	} else {
		log = append(log, fmt.Sprintf("GET %s answered %d", o.URL, page.Status))
		failed = page.Status >= 400 || page.Status == 0
	}
	for _, e := range page.Errors {
		log = append(log, "uncaught: "+e)
		failed = true
	}
	for _, e := range page.Console {
		log = append(log, "console.error: "+e)
	}
	if _, err := os.Stat(o.Screenshot); err == nil {
		log = append(log, "screenshot: "+o.Screenshot)
	}
	if failed {
		return finish(report.Fail)
	}
	return finish(report.Pass)
}

func ScreenshotPath(cacheDir, repo string, at time.Time) string {
	sum := sha256.Sum256([]byte(repo))
	name := filepath.Base(repo) + "-" + hex.EncodeToString(sum[:4])
	return filepath.Join(cacheDir, "folio-verify", "screenshots", name, at.UTC().Format("20060102-150405")+".png")
}

func answers(ctx context.Context, url string) bool {
	ctx, cancel := context.WithTimeout(ctx, time.Second)
	defer cancel()
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return false
	}
	res, err := http.DefaultClient.Do(req)
	if err != nil {
		return false
	}
	res.Body.Close()
	return true
}

type lockedBuffer struct {
	mu sync.Mutex
	b  bytes.Buffer
}

func (l *lockedBuffer) Write(p []byte) (int, error) {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.b.Write(p)
}

func (l *lockedBuffer) String() string {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.b.String()
}

type server struct {
	cmd    *exec.Cmd
	out    *lockedBuffer
	done   chan struct{}
	cancel context.CancelFunc
}

func (s *server) output() string {
	return strings.TrimRight(s.out.String(), "\n")
}

func (s *server) stop() {
	s.cancel()
	<-s.done
}

func startServer(ctx context.Context, o Options) (*server, error) {
	if len(o.DevServer) == 0 {
		return nil, fmt.Errorf("no server answers at %s and no dev server is configured", o.URL)
	}
	ctx, cancel := context.WithCancel(ctx)
	out := &lockedBuffer{}
	cmd := exec.CommandContext(ctx, o.DevServer[0], o.DevServer[1:]...)
	cmd.Dir = o.Repo
	cmd.Stdout, cmd.Stderr = out, out
	cmd.WaitDelay = 2 * time.Second
	runner.Isolate(cmd)
	if err := cmd.Start(); err != nil {
		cancel()
		return nil, fmt.Errorf("the dev server did not start: %w", err)
	}
	s := &server{cmd: cmd, out: out, done: make(chan struct{}), cancel: cancel}
	go func() {
		_ = cmd.Wait()
		close(s.done)
	}()

	deadline := time.After(o.Timeout)
	tick := time.NewTicker(poll)
	defer tick.Stop()
	for {
		select {
		case <-s.done:
			return s, fmt.Errorf("the dev server exited before %s answered", o.URL)
		case <-deadline:
			return s, fmt.Errorf("%s did not answer within %v", o.URL, o.Timeout)
		case <-ctx.Done():
			return s, ctx.Err()
		case <-tick.C:
			if answers(ctx, o.URL) {
				return s, nil
			}
		}
	}
}
