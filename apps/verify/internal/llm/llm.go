package llm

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
	"strings"
)

const (
	MaxLines      = 20
	DefaultModel  = "claude-sonnet-5-5"
	excerptBudget = "0.25"
	proposeBudget = "0.50"
	judgeBudget   = "0.25"
	readOnlyTools = "Read,Glob,Grep"
)

//go:embed excerpt-prompt.txt
var excerptPrompt string

//go:embed propose-prompt.txt
var proposePrompt string

//go:embed judge-prompt.txt
var judgePrompt string

const judgeSchema = `{"type":"object","properties":{"verdict":{"type":"string"}},"required":["verdict"],"additionalProperties":false}`

const proposeSchema = `{"type":"object","properties":{"proposals":{"type":"array","items":{"type":"object","properties":{"check":{"type":"string"},"run":{"type":"array","items":{"type":"string"}},"paths":{"type":"boolean"},"reason":{"type":"string"},"evidence":{"type":"array","items":{"type":"object","properties":{"file":{"type":"string"},"line":{"type":"integer"},"text":{"type":"string"}},"required":["file","line","text"],"additionalProperties":false}}},"required":["check","run","paths","reason","evidence"],"additionalProperties":false}}},"required":["proposals"],"additionalProperties":false}`

const excerptSchema = `{"type":"object","properties":{"summary":{"type":"string"},"lines":{"type":"array","items":{"type":"string"}}},"required":["summary","lines"],"additionalProperties":false}`

type ExcerptRequest struct {
	Check   string
	Command string
	Output  string
}

type Excerpt struct {
	Summary string
	Lines   []string
}

type ProposeRequest struct {
	Checks []string
	Stacks []string
}

type Evidence struct {
	File string `json:"file"`
	Line int    `json:"line"`
	Text string `json:"text"`
}

type Proposal struct {
	Check    string     `json:"check"`
	Run      []string   `json:"run"`
	Paths    bool       `json:"paths"`
	Reason   string     `json:"reason"`
	Evidence []Evidence `json:"evidence"`
}

type JudgeRequest struct {
	Goal       string
	URL        string
	Screenshot string
}

type Backend interface {
	Excerpt(ctx context.Context, req ExcerptRequest) (Excerpt, error)
	Propose(ctx context.Context, req ProposeRequest) ([]Proposal, error)
	Judge(ctx context.Context, req JudgeRequest) (string, error)
}

type runner func(ctx context.Context, argv []string, dir string, env []string, stdin string) ([]byte, error)

type Claude struct {
	Bin   string
	Model string
	Dir   string
	run   runner
}

var _ Backend = (*Claude)(nil)

func NewClaude(dir string) *Claude {
	return &Claude{Bin: "claude", Model: DefaultModel, Dir: dir, run: execute}
}

func (c *Claude) Excerpt(ctx context.Context, req ExcerptRequest) (Excerpt, error) {
	prompt := fmt.Sprintf("Check: %s\nCommand: %s\nOutput:\n%s\n", req.Check, req.Command, req.Output)
	var out struct {
		Summary string   `json:"summary"`
		Lines   []string `json:"lines"`
	}
	if err := c.ask(ctx, excerptPrompt, excerptSchema, "", excerptBudget, prompt, &out); err != nil {
		return Excerpt{}, err
	}
	if strings.TrimSpace(out.Summary) == "" {
		return Excerpt{}, errors.New("claude returned an empty summary")
	}
	return Excerpt{Summary: strings.TrimSpace(out.Summary), Lines: verbatim(out.Lines, req.Output)}, nil
}

func (c *Claude) Propose(ctx context.Context, req ProposeRequest) ([]Proposal, error) {
	prompt := fmt.Sprintf("Checks: %s\nStacks: %s\n", strings.Join(req.Checks, ", "), strings.Join(req.Stacks, ", "))
	var out struct {
		Proposals []Proposal `json:"proposals"`
	}
	if err := c.ask(ctx, proposePrompt, proposeSchema, readOnlyTools, proposeBudget, prompt, &out); err != nil {
		return nil, err
	}
	return out.Proposals, nil
}

func (c *Claude) Judge(ctx context.Context, req JudgeRequest) (string, error) {
	prompt := fmt.Sprintf("Goal: %s\nURL: %s\nScreenshot: %s\n", req.Goal, req.URL, req.Screenshot)
	var out struct {
		Verdict string `json:"verdict"`
	}
	if err := c.ask(ctx, judgePrompt, judgeSchema, "Read", judgeBudget, prompt, &out, "--add-dir", filepath.Dir(req.Screenshot)); err != nil {
		return "", err
	}
	if strings.TrimSpace(out.Verdict) == "" {
		return "", errors.New("claude returned an empty verdict")
	}
	return strings.TrimSpace(out.Verdict), nil
}

func (c *Claude) ask(ctx context.Context, system, schema, tools, budget, prompt string, out any, extra ...string) error {
	argv := []string{
		c.Bin, "-p",
		"--model", c.Model,
		"--output-format", "json",
		"--json-schema", schema,
		"--tools", tools,
		"--permission-mode", "dontAsk",
		"--no-session-persistence",
		"--max-budget-usd", budget,
		"--system-prompt", system,
	}
	argv = append(argv, extra...)
	raw, err := c.run(ctx, argv, c.Dir, append(os.Environ(), "FOLIO_VERIFY_INNER=1"), prompt)
	if err != nil {
		return fmt.Errorf("claude: %w", err)
	}
	var result struct {
		IsError    bool            `json:"is_error"`
		Subtype    string          `json:"subtype"`
		Structured json.RawMessage `json:"structured_output"`
	}
	if err := json.Unmarshal(raw, &result); err != nil {
		return fmt.Errorf("claude: %w", err)
	}
	if result.IsError {
		return fmt.Errorf("claude returned an error: %s", result.Subtype)
	}
	if len(result.Structured) == 0 || string(result.Structured) == "null" {
		return errors.New("claude returned no structured output")
	}
	return json.Unmarshal(result.Structured, out)
}

func verbatim(lines []string, output string) []string {
	var kept []string
	for _, line := range lines {
		line = strings.TrimSpace(line)
		if line == "" || !strings.Contains(output, line) {
			continue
		}
		kept = append(kept, line)
		if len(kept) == MaxLines {
			break
		}
	}
	return kept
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
