package pb_test

import (
	"testing"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

func TestLiveIssuesFilterDropsEntriesOfFinishedTickets(t *testing.T) {
	s := setup(t)
	project := domain.ProjectID(s.project.Id)
	issues := pb.NewIssueRepository(s.app)
	entries := pb.NewEntryRepository(s.app)

	for slug, status := range map[string]domain.IssueStatus{"open": domain.IssueOpen, "done": domain.IssueDone, "cancelled": domain.IssueCancelled} {
		issue, err := issues.Create(t.Context(), domain.Issue{
			Kind: domain.IssueTicket, ProjectID: project, Slug: slug, Title: slug, Status: status, Priority: domain.PriorityMedium,
		})
		if err != nil {
			t.Fatal(err)
		}
		if _, err := entries.Create(t.Context(), domain.Entry{Kind: domain.EntryHandoff, ProjectID: project, IssueID: issue.ID, Body: slug}); err != nil {
			t.Fatal(err)
		}
	}

	all, err := entries.List(t.Context(), project, domain.EntryFilter{Kind: domain.EntryHandoff})
	if err != nil {
		t.Fatal(err)
	}
	if len(all) != 3 {
		t.Fatalf("unfiltered = %d entries, want 3", len(all))
	}

	live, err := entries.List(t.Context(), project, domain.EntryFilter{Kind: domain.EntryHandoff, LiveIssues: true})
	if err != nil {
		t.Fatal(err)
	}
	if len(live) != 1 || live[0].Body != "open" {
		t.Errorf("live = %+v, want only the open ticket's handoff", live)
	}
}
