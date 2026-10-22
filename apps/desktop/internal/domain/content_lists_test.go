package domain

import (
	"reflect"
	"testing"
	"time"
)

func TestPlanFiltersAndGrouping(t *testing.T) {
	plans := []Plan{{ID: "a", Title: "Build", Status: "active", IssueID: "t", Tags: []string{"web"}}, {ID: "b", Title: "Done", Status: "done"}, {ID: "c", Title: "Draft", Status: "draft", IssueID: "missing"}}
	if got := MatchPlans(plans, ContentFilter{}); len(got) != 2 {
		t.Fatalf("default plans = %v", got)
	}
	if got := MatchPlans(plans, ContentFilter{Statuses: []string{"done"}}); len(got) != 1 || got[0].ID != "b" {
		t.Fatal(got)
	}
	if got := MatchPlans(plans, ContentFilter{Search: "build", Tags: []string{"WEB"}, TicketID: "t"}); len(got) != 1 || got[0].ID != "a" {
		t.Fatal(got)
	}
	groups := GroupPlans(plans, []Issue{{ID: "t", Title: "Ticket"}})
	if len(groups) != 2 || groups[0].Ticket == nil || groups[0].Ticket.ID != "t" || len(groups[1].Plans) != 2 {
		t.Fatalf("groups = %+v", groups)
	}
}

func TestJournalExcludesWorkLogsAndSearchesTitles(t *testing.T) {
	entries := []Entry{{ID: "j", Kind: EntryJournal, Title: "Decision", Body: "other"}, {ID: "d", Kind: EntryDoc, Title: "Guide"}, {ID: "l", Kind: EntryLog, Body: "Decision"}, {ID: "r", Kind: EntryResolution, Title: "Decision"}}
	if got := MatchEntries(entries, ContentFilter{}, false); len(got) != 2 {
		t.Fatal(got)
	}
	if got := MatchEntries(entries, ContentFilter{Search: "decision"}, false); len(got) != 1 || got[0].ID != "j" {
		t.Fatal(got)
	}
	if got := MatchEntries(entries, ContentFilter{Kinds: []EntryKind{EntryDoc}}, false); len(got) != 1 || got[0].ID != "d" {
		t.Fatal(got)
	}
	if got := MatchEntries(entries, ContentFilter{Search: "decision"}, true); len(got) != 1 || got[0].ID != "l" {
		t.Fatal(got)
	}
}

func TestContentSortAndStepProgress(t *testing.T) {
	now := time.Now()
	entries := []Entry{{ID: "old", Kind: EntryLog, CreatedAt: now.Add(-time.Hour)}, {ID: "new", Kind: EntryLog, CreatedAt: now}}
	for _, tc := range []struct {
		sort *Sort
		want []string
	}{{nil, []string{"new", "old"}}, {&Sort{Field: "created"}, []string{"old", "new"}}} {
		got := MatchEntries(entries, ContentFilter{Sort: tc.sort}, true)
		ids := []string{got[0].ID, got[1].ID}
		if !reflect.DeepEqual(ids, tc.want) {
			t.Fatal(ids)
		}
	}
	p := StepProgress([]Issue{{Status: StatusDone}, {Status: StatusCancelled}, {Status: StatusOpen}})
	if p.Done != 1 || p.Total != 2 || p.Percent != 50 {
		t.Fatal(p)
	}
}
