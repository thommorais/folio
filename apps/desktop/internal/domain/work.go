package domain

import (
	"slices"
	"time"
)

type WorkTotals struct {
	Done       int
	Points     int
	Logs       int
	Open       int
	InProgress int
	Blocked    int
}

type WeekActivity struct {
	Start  time.Time
	Done   int
	Points int
	Logs   int
}

type StatusCount struct {
	Status IssueStatus
	Count  int
}

type LogTarget struct {
	Kind  string
	Ref   string
	Title string
}

func CompletedAt(issue Issue, entries []Entry) (time.Time, bool) {
	if issue.Status != StatusDone {
		return time.Time{}, false
	}
	for _, e := range entries {
		if issue.ResolutionEntry != "" && e.ID == issue.ResolutionEntry {
			return e.CreatedAt, true
		}
	}
	return issue.UpdatedAt, true
}

func Totals(issues []Issue, entries []Entry, now time.Time, days int) WorkTotals {
	since := now.Add(-time.Duration(days) * 24 * time.Hour)
	var t WorkTotals
	for _, i := range issues {
		if at, ok := CompletedAt(i, entries); ok && !at.Before(since) {
			t.Done++
			t.Points += i.Size
		}
		switch i.Status {
		case StatusOpen:
			t.Open++
		case StatusInProgress:
			t.InProgress++
		}
		if i.Status == StatusBlocked || i.Blocked {
			t.Blocked++
		}
	}
	for _, e := range entries {
		if e.Kind == EntryLog && !e.CreatedAt.Before(since) {
			t.Logs++
		}
	}
	return t
}

func startOfWeek(t time.Time) time.Time {
	day := time.Date(t.Year(), t.Month(), t.Day(), 0, 0, 0, 0, t.Location())
	return day.AddDate(0, 0, -((int(day.Weekday()) + 6) % 7))
}

func WeeklyActivity(issues []Issue, entries []Entry, now time.Time, weeks int) []WeekActivity {
	current := startOfWeek(now)
	buckets := make([]WeekActivity, weeks)
	for i := range buckets {
		buckets[i].Start = current.AddDate(0, 0, -7*(weeks-1-i))
	}
	bucketOf := func(at time.Time) int {
		for i := len(buckets) - 1; i >= 0; i-- {
			if !buckets[i].Start.After(at) {
				return i
			}
		}
		return -1
	}

	for _, i := range issues {
		at, ok := CompletedAt(i, entries)
		if !ok {
			continue
		}
		if b := bucketOf(at); b >= 0 {
			buckets[b].Done++
			buckets[b].Points += i.Size
		}
	}
	for _, e := range entries {
		if e.Kind != EntryLog {
			continue
		}
		if b := bucketOf(e.CreatedAt); b >= 0 {
			buckets[b].Logs++
		}
	}
	return buckets
}

func StatusBreakdown(issues []Issue) []StatusCount {
	var out []StatusCount
	for _, status := range IssueStatuses {
		count := 0
		for _, i := range issues {
			if i.Status == status {
				count++
			}
		}
		if count > 0 {
			out = append(out, StatusCount{Status: status, Count: count})
		}
	}
	return out
}

var decisionWayfinders = []string{"research", "prototype", "grilling"}

func InputReasons(issue Issue) []string {
	if issue.Status.Terminal() {
		return nil
	}
	var reasons []string
	if issue.Status == StatusPending {
		reasons = append(reasons, "pending")
	}
	if slices.Contains(decisionWayfinders, issue.Wayfinder) {
		reasons = append(reasons, issue.Wayfinder)
	}
	if slices.Contains(issue.Tags, "decision") {
		reasons = append(reasons, "decision")
	}
	return reasons
}

func NeedsInput(issues []Issue) []Issue {
	var out []Issue
	for _, i := range issues {
		if len(InputReasons(i)) > 0 {
			out = append(out, i)
		}
	}
	return out
}

func LogTargetOf(entry Entry, issues []Issue, plans []Plan) (LogTarget, bool) {
	if entry.IssueID != "" {
		for _, i := range issues {
			if i.ID == entry.IssueID {
				return LogTarget{Kind: "ticket", Ref: i.Slug, Title: i.Title}, true
			}
		}
		return LogTarget{}, false
	}
	if entry.PlanID != "" {
		for _, p := range plans {
			if p.ID == entry.PlanID {
				return LogTarget{Kind: "plan", Ref: p.ID, Title: p.Title}, true
			}
		}
	}
	return LogTarget{}, false
}

func OpenBlockers(issue Issue, known []Issue) int {
	status := map[string]IssueStatus{}
	for _, i := range known {
		status[i.ID] = i.Status
	}
	open := 0
	for _, id := range issue.DependsOn {
		if s, ok := status[id]; ok && !s.Terminal() {
			open++
		}
	}
	return open
}
