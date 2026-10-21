package domain

import (
	"reflect"
	"testing"
	"time"
)

func slugs(issues []Issue) []string {
	out := []string{}
	for _, i := range issues {
		out = append(out, i.Slug)
	}
	return out
}

func at(minutes int) time.Time { return time.Date(2026, 1, 1, 0, minutes, 0, 0, time.UTC) }

func TestTicketFilterDefaults(t *testing.T) {
	var f TicketFilter
	if f.Filtered() {
		t.Fatal("empty filter reports filtered")
	}
	if !reflect.DeepEqual(f.EffectiveStatuses(), DefaultTicketStatuses) {
		t.Fatalf("statuses = %v", f.EffectiveStatuses())
	}
	if hidden := f.HiddenStatuses(); !reflect.DeepEqual(hidden, []IssueStatus{StatusDone, StatusCancelled}) {
		t.Fatalf("hidden = %v", hidden)
	}

	archived := TicketFilter{Archived: true}
	if !archived.Filtered() || archived.EffectiveStatuses() != nil || archived.HiddenStatuses() != nil {
		t.Fatal("archived view should not apply default statuses")
	}
	chosen := TicketFilter{Statuses: []IssueStatus{StatusDone}}
	if !chosen.Filtered() || chosen.HiddenStatuses() != nil {
		t.Fatal("explicit statuses hide nothing by default")
	}
}

func TestMatchTickets(t *testing.T) {
	issues := []Issue{
		{Slug: "a", Title: "Fix Login", Status: StatusOpen, Priority: PriorityHigh, Tags: []string{"Web", "bug"}, CreatedAt: at(1)},
		{Slug: "b", Title: "login page", Status: StatusDone, Priority: PriorityHigh, Tags: []string{"web"}, CreatedAt: at(2)},
		{Slug: "c", Title: "Other", Status: StatusInProgress, Priority: PriorityLow, CreatedAt: at(3)},
	}
	if got := slugs(MatchTickets(issues, TicketFilter{})); !reflect.DeepEqual(got, []string{"c", "a"}) {
		t.Fatalf("default = %v", got)
	}
	f := TicketFilter{Search: "LOGIN", Statuses: IssueStatuses, Tags: []string{"web"}, Priority: PriorityHigh}
	if got := slugs(MatchTickets(issues, f)); !reflect.DeepEqual(got, []string{"b", "a"}) {
		t.Fatalf("filtered = %v", got)
	}
	f.Tags = []string{"web", "bug"}
	if got := slugs(MatchTickets(issues, f)); !reflect.DeepEqual(got, []string{"a"}) {
		t.Fatalf("all tags = %v", got)
	}
}

func TestSortIssues(t *testing.T) {
	issues := []Issue{
		{Slug: "a", Title: "beta", Status: StatusOpen, Priority: PriorityMedium, CreatedAt: at(1), UpdatedAt: at(9)},
		{Slug: "b", Title: "Alpha", Status: StatusDone, Priority: PriorityLow, CreatedAt: at(2), UpdatedAt: at(5)},
		{Slug: "c", Title: "gamma", Status: StatusBlocked, Priority: PriorityHigh, CreatedAt: at(3), UpdatedAt: at(7)},
	}
	cases := []struct {
		sort *Sort
		want []string
	}{
		{nil, []string{"c", "b", "a"}},
		{&Sort{Field: "title"}, []string{"b", "a", "c"}},
		{&Sort{Field: "status"}, []string{"c", "b", "a"}},
		{&Sort{Field: "priority", Desc: true}, []string{"a", "b", "c"}},
		{&Sort{Field: "updated", Desc: true}, []string{"a", "c", "b"}},
		{&Sort{Field: "created"}, []string{"a", "b", "c"}},
	}
	for _, tc := range cases {
		if got := slugs(SortIssues(issues, tc.sort)); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("sort %+v = %v, want %v", tc.sort, got, tc.want)
		}
	}
}

func TestNextSort(t *testing.T) {
	if got := NextSort(nil, "priority"); got != (Sort{Field: "priority", Desc: true}) {
		t.Fatalf("priority starts %+v", got)
	}
	if got := NextSort(nil, "title"); got != (Sort{Field: "title"}) {
		t.Fatalf("title starts %+v", got)
	}
	current := Sort{Field: "title"}
	if got := NextSort(&current, "title"); got != (Sort{Field: "title", Desc: true}) {
		t.Fatalf("toggle = %+v", got)
	}
}

func TestRootsAndChildren(t *testing.T) {
	issues := []Issue{
		{ID: "p", Slug: "parent", Status: StatusOpen, CreatedAt: at(1)},
		{ID: "c1", Slug: "child-open", ParentID: "p", Status: StatusOpen, CreatedAt: at(2)},
		{ID: "c2", Slug: "child-done", ParentID: "p", Status: StatusDone, CreatedAt: at(3)},
		{ID: "x", Slug: "other", Status: StatusDone, CreatedAt: at(4)},
	}
	f := TicketFilter{}
	if got := slugs(Roots(issues, f)); !reflect.DeepEqual(got, []string{"parent"}) {
		t.Fatalf("roots = %v", got)
	}
	if got := slugs(Children(issues, "p", f)); !reflect.DeepEqual(got, []string{"child-open"}) {
		t.Fatalf("children = %v", got)
	}
	if got := ChildCounts(issues, f); got["p"] != 1 || got["x"] != 0 {
		t.Fatalf("counts = %v", got)
	}
}

func TestBuildIssueTreePlacesMatchesUnderContext(t *testing.T) {
	all := []Issue{
		{ID: "g", Slug: "grand"},
		{ID: "p", Slug: "parent", ParentID: "g"},
		{ID: "a", Slug: "a", ParentID: "p"},
		{ID: "b", Slug: "b", ParentID: "p"},
		{ID: "z", Slug: "z"},
	}
	matches := []Issue{all[2], all[3], all[4]}

	rows := BuildIssueTree(matches, all)
	type shape struct {
		slug    string
		depth   int
		last    bool
		context bool
		guides  []bool
	}
	var got []shape
	for _, r := range rows {
		got = append(got, shape{r.Issue.Slug, r.Depth, r.IsLast, r.IsContext, r.Guides})
	}
	want := []shape{
		{"grand", 0, false, true, nil},
		{"parent", 1, true, true, []bool{true}},
		{"a", 2, false, false, []bool{true, false}},
		{"b", 2, true, false, []bool{true, false}},
		{"z", 0, true, false, nil},
	}
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("got  %+v\nwant %+v", got, want)
	}
}

func TestBuildIssueTreeSurvivesCycles(t *testing.T) {
	issues := []Issue{{ID: "a", Slug: "a", ParentID: "b"}, {ID: "b", Slug: "b", ParentID: "a"}}
	rows := BuildIssueTree(issues, nil)
	if len(rows) != 2 {
		t.Fatalf("rows = %d, want both members listed", len(rows))
	}
}
