package domain

import "time"

type DecisionStatus string

const (
	DecisionProposed   DecisionStatus = "proposed"
	DecisionAccepted   DecisionStatus = "accepted"
	DecisionRejected   DecisionStatus = "rejected"
	DecisionDeprecated DecisionStatus = "deprecated"
	DecisionSuperseded DecisionStatus = "superseded"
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
	ID           DecisionID
	ProjectID    ProjectID
	Number       int
	Slug         string
	Status       DecisionStatus
	Content      DecisionContent
	Version      int
	IssueID      IssueID
	InterviewID  InterviewID
	QuestionID   string
	Supersedes   DecisionID
	SupersededBy DecisionID
	DecidedAt    *time.Time
	CreatedBy    UserID
	CreatedAt    time.Time
	UpdatedAt    time.Time
}

type DecisionVersion struct {
	ID         DecisionVersionID
	DecisionID DecisionID
	Version    int
	Status     DecisionStatus
	Content    DecisionContent
	Author     UserID
	CreatedAt  time.Time
}

type DecisionFilter struct {
	Status      DecisionStatus
	InterviewID InterviewID
	Search      string
	Limit       int
	Offset      int
}
