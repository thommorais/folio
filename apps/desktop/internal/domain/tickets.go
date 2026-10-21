package domain

import (
	"slices"
	"sort"
	"strings"
)

var DefaultTicketStatuses = []IssueStatus{StatusOpen, StatusInProgress, StatusBlocked, StatusPending}

var TicketSortFields = []string{"title", "status", "priority", "created", "updated"}

var Priorities = []Priority{PriorityLow, PriorityMedium, PriorityHigh}

type Sort struct {
	Field string
	Desc  bool
}

var startsDescending = []string{"priority", "size", "created", "updated"}

func NextSort(current *Sort, field string) Sort {
	if current == nil || current.Field != field {
		return Sort{Field: field, Desc: slices.Contains(startsDescending, field)}
	}
	return Sort{Field: field, Desc: !current.Desc}
}

type TicketFilter struct {
	Statuses []IssueStatus
	Priority Priority
	Tags     []string
	Search   string
	Archived bool
	Sort     *Sort
}

func (f TicketFilter) Filtered() bool {
	return f.Search != "" || f.Statuses != nil || len(f.Tags) > 0 || f.Priority != "" || f.Archived
}

func (f TicketFilter) EffectiveStatuses() []IssueStatus {
	if f.Archived || f.Statuses != nil {
		return f.Statuses
	}
	return DefaultTicketStatuses
}

func (f TicketFilter) HiddenStatuses() []IssueStatus {
	if f.Archived || f.Statuses != nil {
		return nil
	}
	var hidden []IssueStatus
	for _, s := range IssueStatuses {
		if !slices.Contains(DefaultTicketStatuses, s) {
			hidden = append(hidden, s)
		}
	}
	return hidden
}

func (f TicketFilter) admits(i Issue) bool {
	if statuses := f.EffectiveStatuses(); statuses != nil && !slices.Contains(statuses, i.Status) {
		return false
	}
	return f.Priority == "" || i.Priority == f.Priority
}

func (f TicketFilter) matches(i Issue) bool {
	if !f.admits(i) {
		return false
	}
	if f.Search != "" && !strings.Contains(strings.ToLower(i.Title), strings.ToLower(f.Search)) {
		return false
	}
	return hasAllTags(i.Tags, f.Tags)
}

func hasAllTags(have, want []string) bool {
	lower := make([]string, len(have))
	for i, t := range have {
		lower[i] = strings.ToLower(t)
	}
	for _, t := range want {
		if !slices.Contains(lower, strings.ToLower(t)) {
			return false
		}
	}
	return true
}

func MatchTickets(issues []Issue, f TicketFilter) []Issue {
	var out []Issue
	for _, i := range issues {
		if f.matches(i) {
			out = append(out, i)
		}
	}
	return SortIssues(out, f.Sort)
}

func Roots(issues []Issue, f TicketFilter) []Issue {
	var out []Issue
	for _, i := range issues {
		if i.ParentID == "" && f.admits(i) {
			out = append(out, i)
		}
	}
	return SortIssues(out, f.Sort)
}

func Children(issues []Issue, parentID string, f TicketFilter) []Issue {
	var out []Issue
	for _, i := range issues {
		if i.ParentID == parentID && f.admits(i) {
			out = append(out, i)
		}
	}
	return SortIssues(out, f.Sort)
}

func ChildCounts(issues []Issue, f TicketFilter) map[string]int {
	counts := map[string]int{}
	for _, i := range issues {
		if i.ParentID != "" && f.admits(i) {
			counts[i.ParentID]++
		}
	}
	return counts
}

func SortIssues(issues []Issue, s *Sort) []Issue {
	out := append([]Issue(nil), issues...)
	if s == nil {
		sort.SliceStable(out, func(a, b int) bool { return out[a].CreatedAt.After(out[b].CreatedAt) })
		return out
	}
	less := func(a, b Issue) bool {
		switch s.Field {
		case "title":
			return a.Title < b.Title
		case "status":
			return a.Status < b.Status
		case "priority":
			return a.Priority < b.Priority
		case "size":
			return a.Size < b.Size
		case "updated":
			return a.UpdatedAt.Before(b.UpdatedAt)
		}
		return a.CreatedAt.Before(b.CreatedAt)
	}
	sort.SliceStable(out, func(a, b int) bool {
		if s.Desc {
			return less(out[b], out[a])
		}
		return less(out[a], out[b])
	})
	return out
}

type IssueRow struct {
	Issue     Issue
	Depth     int
	IsLast    bool
	IsContext bool
	Guides    []bool
}

func BuildIssueTree(matches []Issue, context []Issue) []IssueRow {
	matched := map[string]bool{}
	for _, i := range matches {
		matched[i.ID] = true
	}
	contextByID := map[string]Issue{}
	for _, i := range context {
		contextByID[i.ID] = i
	}

	type entry struct {
		issue     Issue
		isContext bool
	}
	var ordered []entry
	placed := map[string]bool{}
	for _, issue := range matches {
		var chain []Issue
		seen := map[string]bool{issue.ID: true}
		for parent := issue.ParentID; parent != "" && !placed[parent] && !seen[parent]; {
			seen[parent] = true
			p, ok := contextByID[parent]
			if !ok {
				break
			}
			chain = append(chain, p)
			parent = p.ParentID
		}
		for i := len(chain) - 1; i >= 0; i-- {
			if placed[chain[i].ID] {
				continue
			}
			placed[chain[i].ID] = true
			ordered = append(ordered, entry{chain[i], !matched[chain[i].ID]})
		}
		if placed[issue.ID] {
			continue
		}
		placed[issue.ID] = true
		ordered = append(ordered, entry{issue, false})
	}

	const root = "\x00root"
	children := map[string][]entry{}
	for _, e := range ordered {
		key := root
		if e.issue.ParentID != "" && placed[e.issue.ParentID] {
			key = e.issue.ParentID
		}
		children[key] = append(children[key], e)
	}

	var rows []IssueRow
	visited := map[string]bool{}
	var walk func(siblings []entry, depth int, guides []bool)
	walk = func(siblings []entry, depth int, guides []bool) {
		for i, e := range siblings {
			if visited[e.issue.ID] {
				continue
			}
			visited[e.issue.ID] = true
			last := i == len(siblings)-1
			rows = append(rows, IssueRow{Issue: e.issue, Depth: depth, IsLast: last, IsContext: e.isContext, Guides: guides})
			if kids := children[e.issue.ID]; len(kids) > 0 {
				walk(kids, depth+1, append(append([]bool(nil), guides...), !last))
			}
		}
	}
	walk(children[root], 0, nil)

	for _, e := range ordered {
		if visited[e.issue.ID] {
			continue
		}
		visited[e.issue.ID] = true
		rows = append(rows, IssueRow{Issue: e.issue, IsLast: true, IsContext: e.isContext})
	}
	return rows
}
