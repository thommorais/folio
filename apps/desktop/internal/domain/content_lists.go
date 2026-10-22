package domain

import (
	"slices"
	"sort"
	"strings"
)

var PlanStatuses = []string{"draft", "active", "done", "abandoned"}
var DefaultPlanStatuses = []string{"draft", "active"}
var JournalKinds = []EntryKind{EntryJournal, EntryDoc}

type ContentFilter struct {
	Search   string
	Statuses []string
	Kinds    []EntryKind
	Tags     []string
	TicketID string
	PlanID   string
	Sort     *Sort
}

func (f ContentFilter) Filtered() bool {
	return f.Search != "" || f.Statuses != nil || f.Kinds != nil || len(f.Tags) > 0 || f.TicketID != "" || f.PlanID != ""
}

func MatchPlans(plans []Plan, f ContentFilter) []Plan {
	statuses := f.Statuses
	if statuses == nil {
		statuses = DefaultPlanStatuses
	}
	out := []Plan{}
	for _, p := range plans {
		if !slices.Contains(statuses, p.Status) || (f.TicketID != "" && p.IssueID != f.TicketID) || !hasAllTags(p.Tags, f.Tags) || !strings.Contains(strings.ToLower(p.Title), strings.ToLower(f.Search)) {
			continue
		}
		out = append(out, p)
	}
	sort.SliceStable(out, func(i, j int) bool {
		a, b := out[i], out[j]
		if f.Sort == nil {
			return a.CreatedAt.After(b.CreatedAt)
		}
		if f.Sort.Desc {
			a, b = b, a
		}
		switch f.Sort.Field {
		case "title":
			return a.Title < b.Title
		case "status":
			return a.Status < b.Status
		case "updated":
			return a.UpdatedAt.Before(b.UpdatedAt)
		default:
			return a.CreatedAt.Before(b.CreatedAt)
		}
	})
	return out
}

func MatchEntries(entries []Entry, f ContentFilter, logs bool) []Entry {
	kinds := f.Kinds
	if kinds == nil {
		kinds = JournalKinds
	}
	out := []Entry{}
	for _, e := range entries {
		if logs {
			if e.Kind != EntryLog {
				continue
			}
		} else if !slices.Contains(JournalKinds, e.Kind) || !slices.Contains(kinds, e.Kind) {
			continue
		}
		text := e.Title
		if logs {
			text = e.Body
		}
		if (f.TicketID != "" && e.IssueID != f.TicketID) || (f.PlanID != "" && e.PlanID != f.PlanID) || !hasAllTags(e.Tags, f.Tags) || !strings.Contains(strings.ToLower(text), strings.ToLower(f.Search)) {
			continue
		}
		out = append(out, e)
	}
	sort.SliceStable(out, func(i, j int) bool {
		a, b := out[i], out[j]
		if f.Sort == nil {
			return a.CreatedAt.After(b.CreatedAt)
		}
		if f.Sort.Desc {
			a, b = b, a
		}
		switch f.Sort.Field {
		case "title":
			return a.Title < b.Title
		case "slug":
			return a.Slug < b.Slug
		case "updated":
			return a.UpdatedAt.Before(b.UpdatedAt)
		default:
			return a.CreatedAt.Before(b.CreatedAt)
		}
	})
	return out
}

type PlanGroup struct {
	Ticket *Issue
	Plans  []Plan
}

func GroupPlans(plans []Plan, issues []Issue) []PlanGroup {
	groups := []PlanGroup{}
	indices := map[string]int{}
	var loose []Plan
	for _, p := range plans {
		var ticket *Issue
		for _, i := range issues {
			if i.ID == p.IssueID {
				copy := i
				ticket = &copy
				break
			}
		}
		if ticket == nil {
			loose = append(loose, p)
			continue
		}
		index, ok := indices[ticket.ID]
		if !ok {
			index = len(groups)
			indices[ticket.ID] = index
			groups = append(groups, PlanGroup{Ticket: ticket})
		}
		groups[index].Plans = append(groups[index].Plans, p)
	}
	if len(loose) > 0 {
		groups = append(groups, PlanGroup{Plans: loose})
	}
	return groups
}

func StepProgress(steps []Issue) Progress {
	p := Progress{}
	for _, step := range steps {
		if step.Status == StatusCancelled {
			continue
		}
		p.Total++
		if step.Status == StatusDone {
			p.Done++
		}
	}
	if p.Total > 0 {
		p.Percent = p.Done * 100 / p.Total
	}
	return p
}
