package pb_test

import (
	"slices"
	"testing"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

func newIssue(t *testing.T, s scenario, kind domain.IssueKind, slug string) domain.Issue {
	t.Helper()

	repo := pb.NewIssueRepository(s.app)
	created, err := repo.Create(t.Context(), domain.Issue{
		Kind:      kind,
		ProjectID: domain.ProjectID(s.project.Id),
		Slug:      slug,
		Title:     slug,
		Status:    domain.IssueOpen,
		Priority:  domain.PriorityMedium,
	})
	if err != nil {
		t.Fatalf("create %s %s: %v", kind, slug, err)
	}
	return created
}

func TestIssueRoundTrip(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	due := s.ticket.GetDateTime("created").Time()
	created, err := repo.Create(t.Context(), domain.Issue{
		Kind:      domain.IssueTicket,
		ProjectID: domain.ProjectID(s.project.Id),
		Slug:      "write-tests",
		Title:     "Write tests",
		Body:      "details here",
		Status:    domain.IssueOpen,
		Priority:  domain.PriorityHigh,
		Size:      domain.SizeM,
		Tags:      []string{"backend"},
		Position:  3,
		DueDate:   &due,
	})
	if err != nil {
		t.Fatal(err)
	}

	got, err := repo.GetByID(t.Context(), created.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.Kind != domain.IssueTicket {
		t.Errorf("kind = %q, want ticket", got.Kind)
	}
	if got.Size != domain.SizeM {
		t.Errorf("size = %d, want 3", got.Size)
	}
	if got.Position != 3 {
		t.Errorf("position = %d, want 3", got.Position)
	}
	if len(got.Tags) != 1 || got.Tags[0] != "backend" {
		t.Errorf("tags = %v, want [backend]", got.Tags)
	}
	if got.DueDate == nil {
		t.Error("due date did not survive the round trip")
	}
}

func newChild(t *testing.T, s scenario, slug string, parent domain.IssueID) domain.Issue {
	t.Helper()

	created, err := pb.NewIssueRepository(s.app).Create(t.Context(), domain.Issue{
		Kind:      domain.IssueTicket,
		ProjectID: domain.ProjectID(s.project.Id),
		Slug:      slug,
		Title:     slug,
		Status:    domain.IssueOpen,
		Priority:  domain.PriorityMedium,
		ParentID:  parent,
	})
	if err != nil {
		t.Fatalf("create %s: %v", slug, err)
	}
	return created
}

func TestParentIsStoredOnTheIssue(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	ticket := newIssue(t, s, domain.IssueTicket, "parent-ticket")
	child := newChild(t, s, "child-ticket", ticket.ID)
	spawned := newChild(t, s, "spawned-ticket", child.ID)

	got, err := repo.GetByID(t.Context(), child.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.ParentID != ticket.ID {
		t.Errorf("child.ParentID = %q, want %q", got.ParentID, ticket.ID)
	}

	children, err := repo.ListByParent(t.Context(), ticket.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(children) != 1 || children[0].ID != child.ID {
		t.Errorf("ticket has %d children, want the child", len(children))
	}

	under, err := repo.ListByParent(t.Context(), child.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(under) != 1 || under[0].ID != spawned.ID {
		t.Errorf("child has %d children, want the spawned ticket", len(under))
	}
}

func TestListFiltersByParentBeforePaging(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	ticket := newIssue(t, s, domain.IssueTicket, "parent-ticket")
	newIssue(t, s, domain.IssueTicket, "unrelated")
	first := newChild(t, s, "first-child", ticket.ID)
	second := newChild(t, s, "second-child", ticket.ID)

	got, err := repo.List(t.Context(), domain.ProjectID(s.project.Id), domain.IssueFilter{ParentID: ticket.ID, Limit: 1})
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != 1 || (got[0].ID != first.ID && got[0].ID != second.ID) {
		t.Errorf("got %d issues, want one child of the parent", len(got))
	}
}

func TestUpdateMovesAndClearsTheParent(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	one := newIssue(t, s, domain.IssueTicket, "one")
	two := newIssue(t, s, domain.IssueTicket, "two")
	child := newChild(t, s, "child", one.ID)

	child.ParentID = two.ID
	if _, err := repo.Update(t.Context(), child); err != nil {
		t.Fatal(err)
	}
	if under, _ := repo.ListByParent(t.Context(), one.ID); len(under) != 0 {
		t.Errorf("old parent still has %d children", len(under))
	}
	if under, _ := repo.ListByParent(t.Context(), two.ID); len(under) != 1 {
		t.Errorf("new parent has %d children, want 1", len(under))
	}

	child.ParentID = ""
	if _, err := repo.Update(t.Context(), child); err != nil {
		t.Fatal(err)
	}
	got, err := repo.GetByID(t.Context(), child.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.ParentID != "" {
		t.Errorf("ParentID = %q after clearing, want empty", got.ParentID)
	}
}

func TestDeletingAParentLeavesItsChildren(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	ticket := newIssue(t, s, domain.IssueTicket, "parent-ticket")
	child := newChild(t, s, "child-ticket", ticket.ID)

	if err := repo.Delete(t.Context(), ticket.ID); err != nil {
		t.Fatal(err)
	}

	got, err := repo.GetByID(t.Context(), child.ID)
	if err != nil {
		t.Fatalf("the child went with its parent: %v", err)
	}
	if got.ParentID != "" {
		t.Errorf("child.ParentID = %q, want empty once the parent is gone", got.ParentID)
	}
}

func TestRegisterMovesParentLinksOntoTheIssue(t *testing.T) {
	s := setup(t)

	ticket := newIssue(t, s, domain.IssueTicket, "parent-ticket")
	child := newIssue(t, s, domain.IssueTicket, "child-ticket")
	other := newIssue(t, s, domain.IssueTicket, "other-ticket")
	newRecord(t, s.app, pb.ColLinks, map[string]any{
		"domain": s.domain.Id, "from": string(child.ID), "to": string(ticket.ID), "kind": "parent",
	})
	newRecord(t, s.app, pb.ColLinks, map[string]any{
		"domain": s.domain.Id, "from": string(other.ID), "to": string(ticket.ID), "kind": "blocks",
	})

	for range 2 {
		if err := pb.Register(s.app); err != nil {
			t.Fatal(err)
		}
	}

	got, err := s.app.FindRecordById(pb.ColIssues, string(child.ID))
	if err != nil {
		t.Fatal(err)
	}
	if got.GetString("parent") != string(ticket.ID) {
		t.Errorf("child.parent = %q, want %q", got.GetString("parent"), ticket.ID)
	}

	links, err := s.app.FindAllRecords(pb.ColLinks)
	if err != nil {
		t.Fatal(err)
	}
	if len(links) != 1 || links[0].GetString("kind") != "blocks" {
		t.Errorf("%d links left, want only the blocks link", len(links))
	}
}

func TestLinkIsIdempotentAndRemovable(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	a := newIssue(t, s, domain.IssueTicket, "issue-a")
	b := newIssue(t, s, domain.IssueTicket, "issue-b")

	for range 2 {
		if err := repo.Link(t.Context(), a.ID, b.ID, domain.LinkBlocks); err != nil {
			t.Fatal(err)
		}
	}
	links, err := repo.Links(t.Context(), a.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(links) != 1 {
		t.Fatalf("linking twice produced %d rows, want 1", len(links))
	}

	if err := repo.Unlink(t.Context(), a.ID, b.ID, domain.LinkBlocks); err != nil {
		t.Fatal(err)
	}
	links, err = repo.Links(t.Context(), a.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(links) != 0 {
		t.Errorf("unlink left %d rows", len(links))
	}
}

func TestSetLinksReplacesTheSet(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	subject := newIssue(t, s, domain.IssueTicket, "subject")
	a := newIssue(t, s, domain.IssueTicket, "dep-a")
	b := newIssue(t, s, domain.IssueTicket, "dep-b")
	c := newIssue(t, s, domain.IssueTicket, "dep-c")

	if err := repo.SetLinks(t.Context(), subject.ID, domain.LinkBlocks, []domain.IssueID{a.ID, b.ID}); err != nil {
		t.Fatal(err)
	}
	if err := repo.SetLinks(t.Context(), subject.ID, domain.LinkBlocks, []domain.IssueID{b.ID, c.ID}); err != nil {
		t.Fatal(err)
	}

	links, err := repo.Links(t.Context(), subject.ID)
	if err != nil {
		t.Fatal(err)
	}
	got := make(map[domain.IssueID]bool)
	for _, l := range links {
		got[l.To] = true
	}
	if got[a.ID] || !got[b.ID] || !got[c.ID] {
		t.Errorf("links are %v, want b and c only", got)
	}
}

func TestBlockedIsDerivedFromLinks(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	blocker := newIssue(t, s, domain.IssueTicket, "blocker")
	blocked := newIssue(t, s, domain.IssueTicket, "blocked-one")
	if err := repo.Link(t.Context(), blocker.ID, blocked.ID, domain.LinkBlocks); err != nil {
		t.Fatal(err)
	}

	load := func() []domain.Issue {
		issues, err := repo.List(t.Context(), domain.ProjectID(s.project.Id), domain.IssueFilter{})
		if err != nil {
			t.Fatal(err)
		}
		links, err := repo.LinksOfProject(t.Context(), domain.ProjectID(s.project.Id))
		if err != nil {
			t.Fatal(err)
		}
		rules.ApplyLinks(issues, links)
		return issues
	}

	find := func(issues []domain.Issue, id domain.IssueID) domain.Issue {
		for _, i := range issues {
			if i.ID == id {
				return i
			}
		}
		t.Fatalf("issue %s missing from the listing", id)
		return domain.Issue{}
	}

	if !find(load(), blocked.ID).Blocked {
		t.Fatal("issue is not blocked while its blocker is open")
	}

	blocker.Status = domain.IssueDone
	if _, err := repo.Update(t.Context(), blocker); err != nil {
		t.Fatal(err)
	}
	if find(load(), blocked.ID).Blocked {
		t.Error("issue is still blocked after its blocker closed")
	}
}

func TestIssueKeepsItsResolution(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)

	issue := newIssue(t, s, domain.IssueTicket, "tree-or-graph")
	detail := newRecord(t, s.app, pb.ColEntries, map[string]any{
		"domain": s.domain.Id, "project": s.project.Id, "kind": "resolution",
		"issue": string(issue.ID), "body": "The tree hides blockers.",
	})

	issue.Status = domain.IssueDone
	issue.Resolution = "A graph."
	issue.ResolutionEntry = domain.EntryID(detail.Id)
	if _, err := repo.Update(t.Context(), issue); err != nil {
		t.Fatal(err)
	}

	got, err := repo.GetByID(t.Context(), issue.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.Resolution != "A graph." || got.ResolutionEntry != domain.EntryID(detail.Id) {
		t.Fatalf("resolution = %q, entry = %q", got.Resolution, got.ResolutionEntry)
	}
}

func TestArchivedFlagRoundTripsAndFiltersTheListing(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)
	project := domain.ProjectID(s.project.Id)

	live := newIssue(t, s, domain.IssueTicket, "live-one")
	shelved := newIssue(t, s, domain.IssueTicket, "shelved-one")

	shelved.Archived = true
	if _, err := repo.Update(t.Context(), shelved); err != nil {
		t.Fatal(err)
	}

	got, err := repo.GetByID(t.Context(), shelved.ID)
	if err != nil {
		t.Fatal(err)
	}
	if !got.Archived {
		t.Error("archived did not survive the round trip")
	}

	slugs := func(view domain.ArchiveView) []string {
		issues, err := repo.List(t.Context(), project, domain.IssueFilter{Archive: view})
		if err != nil {
			t.Fatal(err)
		}
		out := make([]string, 0, len(issues))
		for _, i := range issues {
			out = append(out, i.Slug)
		}
		return out
	}

	has := func(view domain.ArchiveView, slug string) bool {
		return slices.Contains(slugs(view), slug)
	}

	if !has(domain.ArchiveLive, live.Slug) || has(domain.ArchiveLive, shelved.Slug) {
		t.Errorf("live view = %v, want %s without %s", slugs(domain.ArchiveLive), live.Slug, shelved.Slug)
	}
	if !has(domain.ArchiveOnly, shelved.Slug) || has(domain.ArchiveOnly, live.Slug) {
		t.Errorf("archived view = %v, want only %s", slugs(domain.ArchiveOnly), shelved.Slug)
	}
	if !has(domain.ArchiveAny, live.Slug) || !has(domain.ArchiveAny, shelved.Slug) {
		t.Errorf("any view = %v, want both", slugs(domain.ArchiveAny))
	}
}
