package domain

import (
	"fmt"
	"slices"
	"strings"
	"time"
)

func NeedsAnswer(i Issue) bool {
	return i.Wayfinder != "" && i.Wayfinder != "map" && strings.TrimSpace(i.Resolution) == ""
}

func StatusHold(i Issue, next IssueStatus, openChildren int) string {
	if next == i.Status {
		return ""
	}
	if i.Status == StatusCancelled {
		return "A cancelled issue cannot be reopened."
	}
	if next == StatusDone && i.Wayfinder == "map" && openChildren > 0 {
		noun := "decisions are"
		if openChildren == 1 {
			noun = "decision is"
		}
		return fmt.Sprintf("%d %s still open on this map.", openChildren, noun)
	}
	if next.Terminal() && NeedsAnswer(i) {
		return "Record the answer to this " + i.Wayfinder + " ticket first."
	}
	return ""
}

type IssueEdit struct {
	Title    string   `json:"title"`
	Body     string   `json:"body"`
	Priority Priority `json:"priority"`
	Size     int      `json:"size"`
}

func (e IssueEdit) Validate() error {
	if strings.TrimSpace(e.Title) == "" || !slices.Contains(Priorities, e.Priority) || !slices.Contains([]int{0, 1, 2, 3, 5, 8}, e.Size) {
		return fmt.Errorf("%w: a title, valid priority and size are required", ErrInvalidInput)
	}
	return nil
}

type IssuePatch struct {
	Status          IssueStatus `json:"status,omitempty"`
	Resolution      *string     `json:"resolution,omitempty"`
	ResolutionEntry *string     `json:"resolution_entry_id,omitempty"`
	Archived        *bool       `json:"archived,omitempty"`
}

type ShareLink struct {
	ID             string    `json:"id"`
	IssueID        string    `json:"issue_id"`
	PlanID         string    `json:"plan_id"`
	Label          string    `json:"label"`
	Token          string    `json:"token"`
	CreatedAt      time.Time `json:"created_at"`
	LastAccessedAt time.Time `json:"last_accessed_at,omitempty"`
}
