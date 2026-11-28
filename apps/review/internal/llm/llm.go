package llm

import (
	"bytes"
	"context"
	"crypto/sha256"
	_ "embed"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
)

const (
	DefaultModel   = "claude-sonnet-5-5"
	SchemaVersion  = "1"
	MaxDiff        = 200_000
	MaxReport      = 50_000
	discoverBudget = "1.00"
	validateBudget = "0.50"
	readOnlyTools  = "Read,Glob,Grep"
)

//go:embed discover-prompt.txt
var discoverPrompt string

//go:embed validate-prompt.txt
var validatePrompt string

const citations = `{"type":"array","items":{"type":"object","properties":{"file":{"type":"string"},"line":{"type":"integer"},"text":{"type":"string"}},"required":["file","line","text"],"additionalProperties":false}}`

const discoverSchema = `{"type":"object","properties":{"findings":{"type":"array","items":{"type":"object","properties":{` +
	`"category":{"type":"string"},"severity":{"type":"string","enum":["low","medium","high"]},` +
	`"claim":{"type":"string"},"trigger":{"type":"string"},"impact":{"type":"string"},` +
	`"location":{"type":"object","properties":{"file":{"type":"string"},"symbol":{"type":"string"},"line":{"type":"integer"}},"required":["file","symbol","line"],"additionalProperties":false},` +
	`"citations":` + citations + `},"required":["category","severity","claim","trigger","impact","location","citations"],"additionalProperties":false}}},"required":["findings"],"additionalProperties":false}`

const validateSchema = `{"type":"object","properties":{"verdicts":{"type":"array","items":{"type":"object","properties":{` +
	`"finding":{"type":"string"},"stance":{"type":"string","enum":["confirmed","disputed","needs_evidence"]},` +
	`"rationale":{"type":"string"},"citations":` + citations + `},"required":["finding","stance","rationale","citations"],"additionalProperties":false}}},"required":["verdicts"],"additionalProperties":false}`

type Citation struct {
	File string `json:"file"`
	Line int    `json:"line"`
	Text string `json:"text"`
}

type Location struct {
	File   string `json:"file"`
	Symbol string `json:"symbol"`
	Line   int    `json:"line"`
}

type Finding struct {
	Category  string     `json:"category"`
	Severity  string     `json:"severity"`
	Claim     string     `json:"claim"`
	Trigger   string     `json:"trigger"`
	Impact    string     `json:"impact"`
	Location  Location   `json:"location"`
	Citations []Citation `json:"citations"`
}

type Claim struct {
	ID      string `json:"id"`
	Claim   string `json:"claim"`
	Trigger string `json:"trigger"`
	Impact  string `json:"impact"`
	File    string `json:"file"`
	Line    int    `json:"line,omitempty"`
}

type Verdict struct {
	Finding   string     `json:"finding"`
	Stance    string     `json:"stance"`
	Rationale string     `json:"rationale"`
	Citations []Citation `json:"citations"`
}

type Run struct {
	Model  string
	Prompt string
	Schema string
}

type DiscoverRequest struct {
	Dir          string
	Goal         string
	Snapshot     string
	Base         string
	Head         string
	Diff         string
	Verification string
	Untracked    []string
	Excluded     []string
}

type ValidateRequest struct {
	Dir      string
	Goal     string
	Snapshot string
	Diff     string
	Findings []Claim
	Own      []Claim
}

type Backend interface {
	Discover(ctx context.Context, req DiscoverRequest) ([]Finding, Run, error)
	Validate(ctx context.Context, req ValidateRequest) ([]Verdict, Run, error)
}

type runner func(ctx context.Context, argv []string, dir string, env []string, stdin string) ([]byte, error)

type Claude struct {
	Bin   string
	Model string
	run   runner
}

var _ Backend = (*Claude)(nil)

func NewClaude() *Claude {
	return &Claude{Bin: "claude", Model: DefaultModel, run: execute}
}

func (c *Claude) Discover(ctx context.Context, req DiscoverRequest) ([]Finding, Run, error) {
	var b strings.Builder
	fmt.Fprintf(&b, "Goal: %s\nSnapshot: %s\nBase: %s\nHead: %s\n", req.Goal, req.Snapshot, req.Base, req.Head)
	fmt.Fprintf(&b, "New untracked files, not in the diff: %s\n", strings.Join(req.Untracked, ", "))
	fmt.Fprintf(&b, "Excluded files: %s\n\n", strings.Join(req.Excluded, ", "))
	fmt.Fprintf(&b, "folio-verify report:\n%s\n\n", cut(req.Verification, MaxReport))
	fmt.Fprintf(&b, "Diff:\n%s\n", cut(req.Diff, MaxDiff))
	var out struct {
		Findings []Finding `json:"findings"`
	}
	run, err := c.ask(ctx, req.Dir, discoverPrompt, discoverSchema, discoverBudget, b.String(), &out)
	if err != nil {
		return nil, run, err
	}
	var kept []Finding
	for _, f := range out.Findings {
		f.Claim, f.Trigger, f.Impact = strings.TrimSpace(f.Claim), strings.TrimSpace(f.Trigger), strings.TrimSpace(f.Impact)
		if f.Claim == "" || f.Trigger == "" || f.Impact == "" || !filepath.IsLocal(f.Location.File) {
			continue
		}
		f.Citations = cited(req.Dir, f.Citations)
		kept = append(kept, f)
	}
	return kept, run, nil
}

func (c *Claude) Validate(ctx context.Context, req ValidateRequest) ([]Verdict, Run, error) {
	theirs, _ := json.MarshalIndent(req.Findings, "", "  ")
	own, _ := json.MarshalIndent(req.Own, "", "  ")
	var b strings.Builder
	fmt.Fprintf(&b, "Goal: %s\nSnapshot: %s\n\n", req.Goal, req.Snapshot)
	fmt.Fprintf(&b, "Findings to assess:\n%s\n\n", theirs)
	fmt.Fprintf(&b, "Your own findings:\n%s\n\n", own)
	fmt.Fprintf(&b, "Diff:\n%s\n", cut(req.Diff, MaxDiff))
	var out struct {
		Verdicts []Verdict `json:"verdicts"`
	}
	run, err := c.ask(ctx, req.Dir, validatePrompt, validateSchema, validateBudget, b.String(), &out)
	if err != nil {
		return nil, run, err
	}
	stances := []string{"confirmed", "disputed", "needs_evidence"}
	var kept []Verdict
	for _, v := range out.Verdicts {
		known := slices.ContainsFunc(req.Findings, func(c Claim) bool { return c.ID == v.Finding })
		if !known || !slices.Contains(stances, v.Stance) || slices.ContainsFunc(kept, func(k Verdict) bool { return k.Finding == v.Finding }) {
			continue
		}
		v.Citations = cited(req.Dir, v.Citations)
		kept = append(kept, v)
	}
	return kept, run, nil
}

func (c *Claude) ask(ctx context.Context, dir, system, schema, budget, prompt string, out any) (Run, error) {
	sum := sha256.Sum256([]byte(system + "\x00" + schema))
	run := Run{Model: c.Model, Prompt: "sha256:" + hex.EncodeToString(sum[:]), Schema: SchemaVersion}
	argv := []string{
		c.Bin, "-p",
		"--model", c.Model,
		"--output-format", "json",
		"--json-schema", schema,
		"--tools", readOnlyTools,
		"--permission-mode", "dontAsk",
		"--no-session-persistence",
		"--max-budget-usd", budget,
		"--system-prompt", system,
	}
	raw, err := c.run(ctx, argv, dir, append(os.Environ(), "FOLIO_REVIEW_INNER=1", "FOLIO_VERIFY_INNER=1"), prompt)
	if err != nil {
		return run, fmt.Errorf("claude: %w", err)
	}
	var result struct {
		IsError    bool            `json:"is_error"`
		Subtype    string          `json:"subtype"`
		Structured json.RawMessage `json:"structured_output"`
	}
	if err := json.Unmarshal(raw, &result); err != nil {
		return run, fmt.Errorf("claude: %w", err)
	}
	if result.IsError {
		return run, fmt.Errorf("claude returned an error: %s", result.Subtype)
	}
	if len(result.Structured) == 0 || string(result.Structured) == "null" {
		return run, errors.New("claude returned no structured output")
	}
	return run, json.Unmarshal(result.Structured, out)
}

func cited(dir string, in []Citation) []Citation {
	kept := []Citation{}
	for _, c := range in {
		c.Text = strings.TrimSpace(c.Text)
		if c.Text == "" || !filepath.IsLocal(c.File) {
			continue
		}
		data, err := os.ReadFile(filepath.Join(dir, c.File))
		if err != nil || !strings.Contains(string(data), c.Text) {
			continue
		}
		kept = append(kept, c)
	}
	return kept
}

func cut(text string, limit int) string {
	if len(text) <= limit {
		return text
	}
	return text[:limit] + fmt.Sprintf("\n[cut at %d bytes. Read the files in the copy for the rest]", limit)
}

func execute(ctx context.Context, argv []string, dir string, env []string, stdin string) ([]byte, error) {
	cmd := exec.CommandContext(ctx, argv[0], argv[1:]...)
	cmd.Dir, cmd.Env = dir, env
	cmd.Stdin = strings.NewReader(stdin)
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil && len(out) == 0 {
		if msg := strings.TrimSpace(stderr.String()); msg != "" {
			return nil, fmt.Errorf("%w: %s", err, msg)
		}
		return nil, err
	}
	return out, nil
}
