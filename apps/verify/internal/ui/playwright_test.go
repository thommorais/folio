package ui

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"
	"time"
)

func TestPlaywrightCapturesARealPage(t *testing.T) {
	if os.Getenv("FOLIO_VERIFY_LIVE_UI") != "1" {
		t.Skip("set FOLIO_VERIFY_LIVE_UI=1 to install playwright-core and open Chrome")
	}
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		fmt.Fprint(w, `<title>Fixture</title><h1>Hello</h1><script>console.error("noisy"); setTimeout(() => { throw new Error("boom") })</script>`)
	}))
	defer srv.Close()
	shot := filepath.Join(t.TempDir(), "shot.png")

	page, err := Playwright{ToolDir: t.TempDir()}.Capture(context.Background(), CaptureRequest{Repo: t.TempDir(), URL: srv.URL, Screenshot: shot, Timeout: 30 * time.Second})
	if err != nil {
		t.Fatal(err)
	}

	if page.Status != 200 || page.Title != "Fixture" || len(page.Errors) != 1 || len(page.Console) != 1 {
		t.Fatalf("page %+v", page)
	}
	if info, err := os.Stat(shot); err != nil || info.Size() == 0 {
		t.Fatalf("screenshot: %v", err)
	}
}
