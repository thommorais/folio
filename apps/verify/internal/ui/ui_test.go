package ui

import (
	"context"
	"errors"
	"fmt"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"folio/verify/internal/report"
)

func TestMain(m *testing.M) {
	if addr := os.Getenv("FOLIO_VERIFY_UI_HELPER"); addr != "" {
		time.Sleep(200 * time.Millisecond)
		_ = http.ListenAndServe(addr, http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) { fmt.Fprint(w, "ok") }))
		os.Exit(0)
	}
	os.Exit(m.Run())
}

func freeAddr(t *testing.T) string {
	t.Helper()
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	addr := ln.Addr().String()
	ln.Close()
	return addr
}

type fakeBrowser struct {
	page  Page
	err   error
	calls int
	url   string
}

func (f *fakeBrowser) Capture(_ context.Context, req CaptureRequest) (Page, error) {
	f.calls++
	f.url = req.URL
	if f.err != nil {
		return Page{}, f.err
	}
	if err := os.WriteFile(req.Screenshot, []byte("png"), 0o644); err != nil {
		return Page{}, err
	}
	return f.page, nil
}

func options(t *testing.T, url string, b Browser, devServer ...string) Options {
	return Options{Repo: t.TempDir(), DevServer: devServer, URL: url, Screenshot: filepath.Join(t.TempDir(), "shot.png"), Timeout: 10 * time.Second, Browser: b}
}

func TestStartsTheDevServerAndCapturesThePage(t *testing.T) {
	addr := freeAddr(t)
	b := &fakeBrowser{page: Page{Status: 200, Title: "App"}}
	o := options(t, "http://"+addr+"/", b, "env", "FOLIO_VERIFY_UI_HELPER="+addr, os.Args[0])

	c := Run(context.Background(), o)

	if c.Status != report.Pass || b.calls != 1 {
		t.Fatalf("check %+v calls %d", c, b.calls)
	}
	if !strings.Contains(c.Output, "GET http://"+addr+"/ answered 200") || !strings.Contains(c.Output, "screenshot: "+o.Screenshot) {
		t.Fatalf("output %q", c.Output)
	}
	if _, err := http.Get("http://" + addr + "/"); err == nil {
		t.Fatal("the dev server is still running")
	}
}

func TestReusesAServerThatAlreadyAnswers(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {}))
	defer srv.Close()
	b := &fakeBrowser{page: Page{Status: 200}}

	c := Run(context.Background(), options(t, srv.URL, b, "false"))

	if c.Status != report.Pass || !strings.Contains(c.Reason, "already answers") {
		t.Fatalf("check %+v", c)
	}
}

func TestFailsWhenTheDevServerNeverAnswers(t *testing.T) {
	addr := freeAddr(t)
	b := &fakeBrowser{}
	o := options(t, "http://"+addr+"/", b, "sh", "-c", "echo booting; sleep 30")
	o.Timeout = 700 * time.Millisecond

	c := Run(context.Background(), o)

	if c.Status != report.Fail || b.calls != 0 || !strings.Contains(c.Output, "booting") || !strings.Contains(c.Output, "did not answer") {
		t.Fatalf("check %+v", c)
	}
}

func TestFailsWhenTheDevServerExits(t *testing.T) {
	addr := freeAddr(t)
	c := Run(context.Background(), options(t, "http://"+addr+"/", &fakeBrowser{}, "sh", "-c", "echo missing script; exit 3"))

	if c.Status != report.Fail || !strings.Contains(c.Output, "missing script") || !strings.Contains(c.Output, "exited") {
		t.Fatalf("check %+v", c)
	}
}

func TestPageErrorsAndBadStatusFailTheCheck(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {}))
	defer srv.Close()
	cases := map[string]Page{
		"server error":    {Status: 500},
		"uncaught error":  {Status: 200, Errors: []string{"TypeError: x is undefined"}},
		"navigation fail": {Error: "net::ERR_CONNECTION_REFUSED"},
	}
	for name, page := range cases {
		t.Run(name, func(t *testing.T) {
			c := Run(context.Background(), options(t, srv.URL, &fakeBrowser{page: page}))

			if c.Status != report.Fail {
				t.Fatalf("check %+v", c)
			}
		})
	}
}

func TestConsoleErrorsAreListedButDoNotFail(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {}))
	defer srv.Close()

	c := Run(context.Background(), options(t, srv.URL, &fakeBrowser{page: Page{Status: 200, Console: []string{"Failed to load favicon"}}}))

	if c.Status != report.Pass || !strings.Contains(c.Output, "console.error: Failed to load favicon") {
		t.Fatalf("check %+v", c)
	}
}

func TestAMissingBrowserSkipsTheCheck(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {}))
	defer srv.Close()

	c := Run(context.Background(), options(t, srv.URL, &fakeBrowser{err: Unavailable{Reason: "node is not installed"}}))

	if c.Status != report.Skipped || c.Reason != "node is not installed" {
		t.Fatalf("check %+v", c)
	}
}

func TestABrowserErrorFailsTheCheck(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {}))
	defer srv.Close()

	c := Run(context.Background(), options(t, srv.URL, &fakeBrowser{err: errors.New("capture crashed")}))

	if c.Status != report.Fail || !strings.Contains(c.Output, "capture crashed") {
		t.Fatalf("check %+v", c)
	}
}

func TestScreenshotPathIsPerRepoAndRun(t *testing.T) {
	at := time.Date(2026, 10, 26, 20, 30, 5, 0, time.UTC)

	a := ScreenshotPath("/cache", "/work/acme/app", at)
	b := ScreenshotPath("/cache", "/work/other/app", at)

	if !strings.HasPrefix(a, "/cache/folio-verify/screenshots/app-") || !strings.HasSuffix(a, "/20261026-203005.png") || a == b {
		t.Fatalf("paths %q %q", a, b)
	}
}
