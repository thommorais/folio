package client

import (
	"net/http"
	"net/url"
	"strconv"
)

type DecisionOption struct {
	Key  string   `json:"k"`
	Text string   `json:"text"`
	Pros []string `json:"pros"`
	Cons []string `json:"cons"`
}

type DecisionContent struct {
	Title    string           `json:"title"`
	Context  string           `json:"context"`
	Drivers  []string         `json:"drivers"`
	Options  []DecisionOption `json:"options"`
	Chosen   string           `json:"chosen,omitempty"`
	Outcome  string           `json:"outcome"`
	Why      string           `json:"why"`
	Positive []string         `json:"positive"`
	Negative []string         `json:"negative"`
	Links    []string         `json:"links"`
}

type Decision struct {
	ID           string          `json:"id"`
	ProjectID    string          `json:"project_id"`
	Number       int             `json:"number"`
	Ref          string          `json:"ref"`
	Slug         string          `json:"slug"`
	Status       string          `json:"status"`
	Version      int             `json:"version"`
	Content      DecisionContent `json:"content"`
	IssueID      string          `json:"issue_id,omitempty"`
	InterviewID  string          `json:"interview_id,omitempty"`
	QuestionID   string          `json:"question_id,omitempty"`
	Supersedes   string          `json:"supersedes,omitempty"`
	SupersededBy string          `json:"superseded_by,omitempty"`
	DecidedAt    string          `json:"decided_at,omitempty"`
	CreatedBy    string          `json:"created_by,omitempty"`
	CreatedAt    string          `json:"created_at"`
	UpdatedAt    string          `json:"updated_at"`
}

type DecisionVersion struct {
	Version int             `json:"version"`
	Status  string          `json:"status"`
	Content DecisionContent `json:"content"`
	Author  string          `json:"author,omitempty"`
	At      string          `json:"at"`
}

type DecisionFilter struct {
	Status      string
	InterviewID string
	Search      string
	Limit       int
	Offset      int
}

func (f DecisionFilter) query() string {
	params := url.Values{}
	if f.Status != "" {
		params.Set("status", f.Status)
	}
	if f.InterviewID != "" {
		params.Set("interview", f.InterviewID)
	}
	if f.Search != "" {
		params.Set("q", f.Search)
	}
	if f.Limit > 0 {
		params.Set("limit", strconv.Itoa(f.Limit))
	}
	if f.Offset > 0 {
		params.Set("offset", strconv.Itoa(f.Offset))
	}
	if len(params) == 0 {
		return ""
	}
	return "?" + params.Encode()
}

func decisionPath(project string, number int) string {
	return projectPath(project) + "/decisions/" + strconv.Itoa(number)
}

func (c *Client) ListDecisions(project string, f DecisionFilter) ([]Decision, error) {
	var body struct {
		Decisions []Decision `json:"decisions"`
	}
	if err := c.do(http.MethodGet, projectPath(project)+"/decisions"+f.query(), nil, &body); err != nil {
		return nil, err
	}
	return body.Decisions, nil
}

func (c *Client) GetDecision(project string, number int) (Decision, error) {
	var out Decision
	err := c.do(http.MethodGet, decisionPath(project, number), nil, &out)
	return out, err
}

func (c *Client) DecisionVersions(project string, number int) ([]DecisionVersion, error) {
	var body struct {
		Versions []DecisionVersion `json:"versions"`
	}
	if err := c.do(http.MethodGet, decisionPath(project, number)+"/versions", nil, &body); err != nil {
		return nil, err
	}
	return body.Versions, nil
}

func (c *Client) ReviseDecision(project string, number int, content DecisionContent) (Decision, error) {
	var out Decision
	err := c.do(http.MethodPatch, decisionPath(project, number), map[string]any{"content": content}, &out)
	return out, err
}

func (c *Client) SetDecisionStatus(project string, number int, status string) (Decision, error) {
	var out Decision
	err := c.do(http.MethodPost, decisionPath(project, number)+"/status", map[string]string{"status": status}, &out)
	return out, err
}

func (c *Client) SupersedeDecision(project string, number int) (Decision, error) {
	var out Decision
	err := c.do(http.MethodPost, decisionPath(project, number)+"/supersede", nil, &out)
	return out, err
}
