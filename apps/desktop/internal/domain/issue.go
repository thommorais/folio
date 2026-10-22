package domain

import "time"

type IssueStatus string

const (
	StatusOpen       IssueStatus = "open"
	StatusInProgress IssueStatus = "in_progress"
	StatusBlocked    IssueStatus = "blocked"
	StatusPending    IssueStatus = "pending"
	StatusDone       IssueStatus = "done"
	StatusCancelled  IssueStatus = "cancelled"
)

var IssueStatuses = []IssueStatus{StatusOpen, StatusInProgress, StatusBlocked, StatusPending, StatusDone, StatusCancelled}

func (s IssueStatus) Terminal() bool {
	return s == StatusDone || s == StatusCancelled
}

type Priority string

const (
	PriorityLow    Priority = "low"
	PriorityMedium Priority = "medium"
	PriorityHigh   Priority = "high"
)

type Issue struct {
	ID              string
	ProjectID       string
	ParentID        string
	PlanID          string
	Assignee        string
	Slug            string
	Title           string
	Body            string
	Status          IssueStatus
	Priority        Priority
	Size            int
	Tags            []string
	Wayfinder       string
	ExternalRef     string
	Resolution      string
	ResolutionEntry string
	DependsOn       []string
	RelatedTo       []string
	Blocked         bool
	Archived        bool
	CreatedAt       time.Time
	UpdatedAt       time.Time
}

type EntryKind string

const (
	EntryJournal    EntryKind = "journal"
	EntryDoc        EntryKind = "doc"
	EntryLog        EntryKind = "log"
	EntryResolution EntryKind = "resolution"
	EntryHandoff    EntryKind = "handoff"
)

type Entry struct {
	ID          string
	Kind        EntryKind
	ProjectID   string
	IssueID     string
	PlanID      string
	Slug        string
	Title       string
	Body        string
	Branch      string
	PR          string
	ExternalRef string
	Tags        []string
	CreatedAt   time.Time
	UpdatedAt   time.Time
}

type EntryFilter struct {
	Kind    EntryKind
	IssueID string
	PlanID  string
	Limit   int
}

type Progress struct {
	Total   int
	Done    int
	Percent int
}

type Plan struct {
	ID        string
	ProjectID string
	IssueID   string
	Title     string
	Goal      string
	Status    string
	Tags      []string
	Progress  Progress
	CreatedAt time.Time
	UpdatedAt time.Time
}

const MaxPageSize = 500
