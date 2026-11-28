package ui

import (
	"bytes"
	"context"
	_ "embed"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
)

const PlaywrightVersion = "1.64.1"

//go:embed capture.cjs
var captureScript []byte

type Playwright struct {
	ToolDir string
}

var _ Browser = Playwright{}

type captured struct {
	Page
	Missing   bool   `json:"missing"`
	NoBrowser string `json:"browser"`
	Fatal     string `json:"fatal"`
}

func (p Playwright) Capture(ctx context.Context, req CaptureRequest) (Page, error) {
	node, err := exec.LookPath("node")
	if err != nil {
		return Page{}, Unavailable{Reason: "node is not installed, so the UI check cannot open a browser"}
	}
	if err := os.MkdirAll(p.ToolDir, 0o755); err != nil {
		return Page{}, err
	}
	script := filepath.Join(p.ToolDir, "capture.cjs")
	if err := os.WriteFile(script, captureScript, 0o644); err != nil {
		return Page{}, err
	}
	got, err := p.run(ctx, node, script, req)
	if err == nil && got.Missing {
		if err := p.install(ctx); err != nil {
			return Page{}, err
		}
		got, err = p.run(ctx, node, script, req)
	}
	switch {
	case err != nil:
		return Page{}, err
	case got.Missing:
		return Page{}, Unavailable{Reason: "Playwright is not available after the install"}
	case got.NoBrowser != "":
		return Page{}, Unavailable{Reason: "no Chrome or Playwright Chromium opened: " + got.NoBrowser + ". Install Chrome, or run npx playwright install chromium"}
	case got.Fatal != "":
		return Page{}, errors.New(got.Fatal)
	}
	return got.Page, nil
}

func (p Playwright) run(ctx context.Context, node, script string, req CaptureRequest) (captured, error) {
	cmd := exec.CommandContext(ctx, node, script, req.Repo, req.URL, req.Screenshot, strconv.FormatInt(req.Timeout.Milliseconds(), 10))
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil {
		return captured{}, fmt.Errorf("the capture script failed: %w: %s", err, strings.TrimSpace(stderr.String()))
	}
	var got captured
	if err := json.Unmarshal(out, &got); err != nil {
		return captured{}, fmt.Errorf("the capture script printed no result: %w", err)
	}
	return got, nil
}

func (p Playwright) install(ctx context.Context) error {
	npm, err := exec.LookPath("npm")
	if err != nil {
		return Unavailable{Reason: "the repo has no Playwright and npm is not installed to add it"}
	}
	cmd := exec.CommandContext(ctx, npm, "install", "--prefix", p.ToolDir, "--no-audit", "--no-fund", "playwright-core@"+PlaywrightVersion)
	if out, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("npm could not install playwright-core@%s: %w: %s", PlaywrightVersion, err, strings.TrimSpace(string(out)))
	}
	return nil
}
