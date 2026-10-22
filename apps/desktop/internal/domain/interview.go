package domain

import (
	"strings"
	"time"
)

type InterviewOption struct {
	Key  string `json:"k"`
	Text string `json:"text"`
}
type Recommendation struct {
	Option string `json:"option,omitempty"`
	Text   string `json:"text,omitempty"`
	Why    string `json:"why"`
}
type InterviewAnswer struct {
	Kind   string `json:"kind"`
	Option string `json:"option,omitempty"`
	Text   string `json:"text,omitempty"`
}
type ExploreRow struct {
	Option string   `json:"option"`
	Pros   []string `json:"pros"`
	Cons   []string `json:"cons"`
}
type Explore struct {
	At   time.Time    `json:"at"`
	Rows []ExploreRow `json:"rows"`
}
type InterviewMessage struct {
	Who  string    `json:"who"`
	Text string    `json:"text"`
	At   time.Time `json:"at"`
}
type Question struct {
	ID      string             `json:"id"`
	Round   int                `json:"round"`
	Deps    []string           `json:"deps"`
	Title   string             `json:"title"`
	Body    string             `json:"body"`
	Options []InterviewOption  `json:"options"`
	Rec     Recommendation     `json:"rec"`
	Status  string             `json:"status"`
	Durable bool               `json:"durable"`
	Updated bool               `json:"updated"`
	Answer  *InterviewAnswer   `json:"answer,omitempty"`
	Explore *Explore           `json:"explore,omitempty"`
	Thread  []InterviewMessage `json:"thread"`
}

func (q Question) Open() bool { return q.Status == "open" || q.Status == "reopened" }

type InterviewTerm struct {
	Term  string   `json:"term"`
	Def   string   `json:"def"`
	Avoid []string `json:"avoid"`
}
type InterviewState struct {
	Note      string          `json:"note"`
	Terms     []InterviewTerm `json:"terms"`
	Questions []Question      `json:"questions"`
}
type Interview struct {
	ID          string
	IssueID     string
	ProjectID   string
	Topic       string
	State       InterviewState
	AgentStatus string
	AgentSince  time.Time
	Handled     int
	FinishedAt  *time.Time
	UpdatedAt   time.Time
}
type InterviewAction struct {
	Type   string `json:"type"`
	Q      string `json:"q,omitempty"`
	Kind   string `json:"kind,omitempty"`
	Option string `json:"option,omitempty"`
	Text   string `json:"text,omitempty"`
}
type InterviewSend struct {
	Seq     int               `json:"seq"`
	At      time.Time         `json:"at"`
	Actions []InterviewAction `json:"actions"`
}
type InterviewStage struct {
	Decision *InterviewAction
	Explore  bool
	Thread   []string
}
type InterviewDraft struct {
	Text   string
	Thread string
}
type InterviewSession struct {
	Staged map[string]InterviewStage
	Drafts map[string]InterviewDraft
	Sent   *InterviewSend
}

func (s *InterviewSession) put(id string, stage InterviewStage) {
	if s.Staged == nil {
		s.Staged = map[string]InterviewStage{}
	}
	if stage.Decision == nil && !stage.Explore && len(stage.Thread) == 0 {
		delete(s.Staged, id)
	} else {
		s.Staged[id] = stage
	}
}
func (s *InterviewSession) StageDecision(id string, action InterviewAction) {
	stage := s.Staged[id]
	action.Q = id
	stage.Decision = &action
	s.put(id, stage)
}
func (s *InterviewSession) ClearDecision(id string) {
	stage := s.Staged[id]
	stage.Decision = nil
	s.put(id, stage)
}
func (s *InterviewSession) ToggleExplore(id string) {
	stage := s.Staged[id]
	stage.Explore = !stage.Explore
	s.put(id, stage)
}
func (s *InterviewSession) AddThread(id, text string) {
	text = strings.TrimSpace(text)
	if text == "" {
		return
	}
	stage := s.Staged[id]
	stage.Thread = append(stage.Thread, text)
	s.put(id, stage)
}
func (s *InterviewSession) RemoveThread(id string, index int) {
	stage := s.Staged[id]
	if index < 0 || index >= len(stage.Thread) {
		return
	}
	stage.Thread = append(stage.Thread[:index], stage.Thread[index+1:]...)
	s.put(id, stage)
}
func (s *InterviewSession) SetDraft(id, field, text string) {
	if s.Drafts == nil {
		s.Drafts = map[string]InterviewDraft{}
	}
	draft := s.Drafts[id]
	if field == "text" {
		draft.Text = text
	} else {
		draft.Thread = text
	}
	s.Drafts[id] = draft
}
func (s InterviewSession) Count() int {
	n := 0
	for _, stage := range s.Staged {
		if stage.Decision != nil {
			n++
		}
		if stage.Explore {
			n++
		}
		n += len(stage.Thread)
	}
	return n
}
func (s InterviewSession) Actions(questions []Question) []InterviewAction {
	out := []InterviewAction{}
	for _, q := range questions {
		stage := s.Staged[q.ID]
		if stage.Decision != nil {
			out = append(out, *stage.Decision)
		}
		if stage.Explore {
			out = append(out, InterviewAction{Type: "explore", Q: q.ID})
		}
		for _, text := range stage.Thread {
			out = append(out, InterviewAction{Type: "thread", Q: q.ID, Text: text})
		}
	}
	return out
}
func (i Interview) Pending(sent *InterviewSend) *InterviewSend {
	if sent != nil && sent.Seq > i.Handled {
		return sent
	}
	return nil
}
func (i Interview) CanSend(sent *InterviewSend, now time.Time) bool {
	if i.FinishedAt != nil {
		return false
	}
	if i.AgentStatus == "working" && now.Sub(i.AgentSince) <= 5*time.Minute {
		return false
	}
	if pending := i.Pending(sent); pending != nil && now.Sub(pending.At) <= 5*time.Minute {
		return false
	}
	return true
}
func (i Interview) OpenQuestions() int {
	n := 0
	for _, q := range i.State.Questions {
		if q.Open() {
			n++
		}
	}
	return n
}
func FirstOpenQuestion(questions []Question) string {
	round := 0
	for _, q := range questions {
		round = max(round, q.Round)
	}
	for _, q := range questions {
		if q.Round == round && q.Open() {
			return q.ID
		}
	}
	for _, q := range questions {
		if q.Open() {
			return q.ID
		}
	}
	if len(questions) > 0 {
		return questions[0].ID
	}
	return ""
}
