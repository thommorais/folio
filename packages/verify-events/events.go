package events

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"time"
)

type Type string

const (
	RunStarted    Type = "run_started"
	CheckStarted  Type = "check_started"
	CheckFinished Type = "check_finished"
	Judged        Type = "judgment"
	RunFinished   Type = "run_finished"
	ReviewChanged Type = "review_changed"
)

var types = []Type{RunStarted, CheckStarted, CheckFinished, Judged, RunFinished, ReviewChanged}

type Status string

const (
	Pending       Status = "pending"
	Running       Status = "running"
	Pass          Status = "pass"
	Fail          Status = "fail"
	NotConfigured Status = "not_configured"
	Skipped       Status = "skipped"
)

type Check struct {
	Name       string `json:"name"`
	Package    string `json:"package,omitempty"`
	Status     Status `json:"status"`
	Command    string `json:"command,omitempty"`
	Source     string `json:"source,omitempty"`
	ExitCode   *int   `json:"exit_code"`
	DurationMS int64  `json:"duration_ms"`
	Output     string `json:"output"`
	Scope      string `json:"scope,omitempty"`
	Reason     string `json:"reason,omitempty"`
}

type Judgment struct {
	Kind     string   `json:"kind"`
	Check    string   `json:"check,omitempty"`
	Package  string   `json:"package,omitempty"`
	Verdict  string   `json:"verdict"`
	Lines    []string `json:"lines,omitempty"`
	Evidence string   `json:"evidence,omitempty"`
}

type Review struct {
	ID     string `json:"id"`
	Repo   string `json:"repo"`
	Dir    string `json:"dir"`
	Goal   string `json:"goal,omitempty"`
	Status string `json:"status"`
}

type Event struct {
	Type     Type      `json:"type"`
	RunID    string    `json:"run_id"`
	At       time.Time `json:"at"`
	Repo     string    `json:"repo,omitempty"`
	Path     string    `json:"path,omitempty"`
	Goal     string    `json:"goal,omitempty"`
	Checks   []Check   `json:"checks,omitempty"`
	Check    *Check    `json:"check,omitempty"`
	Judgment *Judgment `json:"judgment,omitempty"`
	Failed   bool      `json:"failed,omitempty"`
	Review   *Review   `json:"review,omitempty"`
}

type Encoder struct{ enc *json.Encoder }

func NewEncoder(w io.Writer) *Encoder { return &Encoder{json.NewEncoder(w)} }

func (e *Encoder) Encode(event Event) error { return e.enc.Encode(event) }

type Decoder struct{ r *bufio.Reader }

func NewDecoder(r io.Reader) *Decoder { return &Decoder{bufio.NewReader(r)} }

func (d *Decoder) Decode() (Event, error) {
	line, err := d.r.ReadBytes('\n')
	if err != nil && (len(line) == 0 || err != io.EOF) {
		return Event{}, err
	}
	var event Event
	if err := json.Unmarshal(line, &event); err != nil {
		return Event{}, err
	}
	if !slices.Contains(types, event.Type) {
		return Event{}, fmt.Errorf("unknown event type %q", event.Type)
	}
	return event, nil
}

const SocketName = "verify.sock"

func ConfigDir() (string, error) {
	if dir := os.Getenv("FOLIO_DESKTOP_CONFIG_DIR"); dir != "" {
		return dir, nil
	}
	base, err := os.UserConfigDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(base, "folio-desktop"), nil
}

func SocketPath() (string, error) {
	dir, err := ConfigDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(dir, SocketName), nil
}
