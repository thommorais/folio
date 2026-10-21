package domain

import (
	"reflect"
	"testing"
	"time"
)

var wednesday = time.Date(2026, 10, 21, 15, 0, 0, 0, time.Local)

func days(n int) time.Duration { return time.Duration(n) * 24 * time.Hour }

func TestCompletedAtPrefersResolutionEntry(t *testing.T) {
	resolved := wednesday.Add(-days(3))
	issue := Issue{Status: StatusDone, ResolutionEntry: "e1", UpdatedAt: wednesday}
	entries := []Entry{{ID: "e1", CreatedAt: resolved}}

	if got, ok := CompletedAt(issue, entries); !ok || !got.Equal(resolved) {
		t.Fatalf("CompletedAt = %v, %v", got, ok)
	}
	issue.ResolutionEntry = "missing"
	if got, _ := CompletedAt(issue, entries); !got.Equal(wednesday) {
		t.Fatalf("fallback = %v, want updated time", got)
	}
	if _, ok := CompletedAt(Issue{Status: StatusOpen}, nil); ok {
		t.Fatal("open issue has a completion date")
	}
}

func TestWorkTotals(t *testing.T) {
	issues := []Issue{
		{Status: StatusDone, Size: 3, UpdatedAt: wednesday.Add(-days(2))},
		{Status: StatusDone, Size: 5, UpdatedAt: wednesday.Add(-days(40))},
		{Status: StatusOpen},
		{Status: StatusOpen, Blocked: true},
		{Status: StatusInProgress},
		{Status: StatusBlocked},
	}
	entries := []Entry{
		{Kind: EntryLog, CreatedAt: wednesday.Add(-days(1))},
		{Kind: EntryLog, CreatedAt: wednesday.Add(-days(31))},
		{Kind: EntryResolution, CreatedAt: wednesday},
	}

	got := Totals(issues, entries, wednesday, 30)
	want := WorkTotals{Done: 1, Points: 3, Logs: 1, Open: 2, InProgress: 1, Blocked: 2}
	if got != want {
		t.Fatalf("got %+v, want %+v", got, want)
	}
}

func TestWeeklyActivityBucketsByMondayWeeks(t *testing.T) {
	monday := time.Date(2026, 10, 19, 0, 0, 0, 0, time.Local)
	issues := []Issue{
		{Status: StatusDone, Size: 2, UpdatedAt: monday.Add(time.Hour)},
		{Status: StatusDone, UpdatedAt: monday.Add(-time.Hour)},
		{Status: StatusDone, UpdatedAt: monday.Add(-days(30))},
	}
	entries := []Entry{{Kind: EntryLog, CreatedAt: wednesday}, {Kind: EntryJournal, CreatedAt: wednesday}}

	weeks := WeeklyActivity(issues, entries, wednesday, 3)
	if len(weeks) != 3 {
		t.Fatalf("weeks = %d", len(weeks))
	}
	if !weeks[2].Start.Equal(monday) || !weeks[0].Start.Equal(monday.AddDate(0, 0, -14)) {
		t.Fatalf("starts = %v, %v", weeks[0].Start, weeks[2].Start)
	}
	if weeks[2] != (WeekActivity{Start: monday, Done: 1, Points: 2, Logs: 1}) {
		t.Fatalf("this week = %+v", weeks[2])
	}
	if weeks[1].Done != 1 || weeks[0].Done != 0 {
		t.Fatalf("earlier weeks = %+v %+v", weeks[0], weeks[1])
	}
}

func TestStatusBreakdownKeepsOrderAndDropsZeros(t *testing.T) {
	issues := []Issue{{Status: StatusDone}, {Status: StatusOpen}, {Status: StatusDone}}
	want := []StatusCount{{StatusOpen, 1}, {StatusDone, 2}}
	if got := StatusBreakdown(issues); !reflect.DeepEqual(got, want) {
		t.Fatalf("got %+v", got)
	}
}

func TestNeedsInput(t *testing.T) {
	issues := []Issue{
		{Slug: "pending", Status: StatusPending},
		{Slug: "research", Status: StatusOpen, Wayfinder: "research"},
		{Slug: "decision", Status: StatusInProgress, Tags: []string{"decision"}},
		{Slug: "task", Status: StatusOpen, Wayfinder: "task"},
		{Slug: "closed", Status: StatusDone, Wayfinder: "grilling"},
		{Slug: "plain", Status: StatusOpen},
	}
	var got []string
	for _, i := range NeedsInput(issues) {
		got = append(got, i.Slug)
	}
	if !reflect.DeepEqual(got, []string{"pending", "research", "decision"}) {
		t.Fatalf("got %v", got)
	}
}

func TestLogTarget(t *testing.T) {
	issues := []Issue{{ID: "i1", Slug: "fix", Title: "Fix it"}}
	plans := []Plan{{ID: "p1", Title: "Plan it"}}

	if got, ok := LogTargetOf(Entry{IssueID: "i1"}, issues, plans); !ok || got != (LogTarget{Kind: "ticket", Ref: "fix", Title: "Fix it"}) {
		t.Fatalf("ticket target = %+v", got)
	}
	if got, ok := LogTargetOf(Entry{PlanID: "p1"}, issues, plans); !ok || got != (LogTarget{Kind: "plan", Ref: "p1", Title: "Plan it"}) {
		t.Fatalf("plan target = %+v", got)
	}
	if _, ok := LogTargetOf(Entry{IssueID: "gone", PlanID: "p1"}, issues, plans); ok {
		t.Fatal("unknown issue should not fall back to the plan")
	}
}

func TestOpenBlockersCountsOnlyKnownOpenOnes(t *testing.T) {
	known := []Issue{{ID: "a", Status: StatusOpen}, {ID: "b", Status: StatusDone}, {ID: "c", Status: StatusBlocked}}
	issue := Issue{DependsOn: []string{"a", "b", "c", "missing"}}
	if got := OpenBlockers(issue, known); got != 2 {
		t.Fatalf("OpenBlockers = %d, want 2", got)
	}
}
