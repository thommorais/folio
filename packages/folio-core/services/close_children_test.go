package services_test

import (
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

func (f *ticketFixture) child(t *testing.T, parent domain.IssueID, w domain.WayfinderType, title string) domain.Issue {
	t.Helper()
	issue, err := f.issueSvc.CreateIssue(t.Context(), f.owner, ports.CreateIssueInput{
		ProjectID: f.project, Kind: domain.IssueTicket, Title: title, Wayfinder: w, ParentID: parent,
	})
	if err != nil {
		t.Fatal(err)
	}
	return issue
}

func (f *ticketFixture) setStatus(t *testing.T, id domain.IssueID, status domain.IssueStatus, resolution string) error {
	t.Helper()
	in := ports.UpdateIssueInput{Status: ptr(status)}
	if resolution != "" {
		in.Resolution = ptr(resolution)
	}
	_, err := f.issueSvc.UpdateIssue(t.Context(), f.owner, id, in)
	return err
}

func (f *ticketFixture) todoUnder(t *testing.T, parent domain.IssueID, title string) domain.Issue {
	t.Helper()
	issue, err := f.issueSvc.CreateIssue(t.Context(), f.owner, ports.CreateIssueInput{
		ProjectID: f.project, Kind: domain.IssueTicket, Title: title, ParentID: parent,
	})
	if err != nil {
		t.Fatal(err)
	}
	return issue
}

func TestATicketCannotCloseWhileASubTicketIsOpen(t *testing.T) {
	for _, to := range []domain.IssueStatus{domain.IssueDone, domain.IssueCancelled} {
		f := newTicketFixture(t)
		parent := f.ticket(t, f.project, "Parent")
		sub := f.child(t, parent.ID, "", "Sub-ticket")

		if err := f.setStatus(t, parent.ID, to, ""); !errors.Is(err, domain.ErrValidation) {
			t.Fatalf("%s with an open sub-ticket must be refused, got %v", to, err)
		}
		if err := f.setStatus(t, sub.ID, domain.IssueDone, ""); err != nil {
			t.Fatal(err)
		}
		if err := f.setStatus(t, parent.ID, to, ""); err != nil {
			t.Fatalf("%s once the sub-ticket is closed, got %v", to, err)
		}
	}
}

func TestATicketCannotCloseWhileATodoIsOpen(t *testing.T) {
	f := newTicketFixture(t)
	parent := f.ticket(t, f.project, "Parent")
	todo := f.todoUnder(t, parent.ID, "Step")

	if err := f.setStatus(t, parent.ID, domain.IssueDone, ""); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("done with an open todo must be refused, got %v", err)
	}
	if err := f.setStatus(t, todo.ID, domain.IssueCancelled, ""); err != nil {
		t.Fatal(err)
	}
	if err := f.setStatus(t, parent.ID, domain.IssueDone, ""); err != nil {
		t.Fatalf("a cancelled todo does not hold the ticket, got %v", err)
	}
}

func TestAnArchivedChildDoesNotHoldATicket(t *testing.T) {
	f := newTicketFixture(t)
	parent := f.ticket(t, f.project, "Parent")
	sub := f.child(t, parent.ID, "", "Sub-ticket")

	if _, err := f.issueSvc.UpdateIssue(t.Context(), f.owner, sub.ID, ports.UpdateIssueInput{Archived: ptr(true)}); err != nil {
		t.Fatal(err)
	}
	if err := f.setStatus(t, parent.ID, domain.IssueDone, ""); err != nil {
		t.Fatalf("an archived child is out of the way, got %v", err)
	}
}

func TestOnlyDirectChildrenHoldATicket(t *testing.T) {
	f := newTicketFixture(t)
	grand := f.ticket(t, f.project, "Grandparent")
	parent := f.child(t, grand.ID, "", "Parent")
	f.child(t, parent.ID, "", "Child")

	if err := f.setStatus(t, parent.ID, domain.IssueDone, ""); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("the parent is held by its child, got %v", err)
	}
	if err := f.setStatus(t, grand.ID, domain.IssueDone, ""); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("the grandparent is held by the open parent, got %v", err)
	}
}

func TestAMapClosesOnceItsDecisionsAreRuledOutOrAnswered(t *testing.T) {
	f := newTicketFixture(t)
	theMap := f.child(t, "", domain.WayfinderMap, "Plan the wayfinder view")
	asked := f.child(t, theMap.ID, domain.WayfinderGrilling, "Tree or graph")
	ruled := f.child(t, theMap.ID, domain.WayfinderResearch, "How dense does it get")

	if err := f.setStatus(t, theMap.ID, domain.IssueDone, ""); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("a map with open decisions must not close, got %v", err)
	}
	if err := f.setStatus(t, asked.ID, domain.IssueDone, "A graph."); err != nil {
		t.Fatal(err)
	}
	if err := f.setStatus(t, ruled.ID, domain.IssueCancelled, "Out of scope."); err != nil {
		t.Fatal(err)
	}
	if err := f.setStatus(t, theMap.ID, domain.IssueDone, ""); err != nil {
		t.Fatalf("every decision is closed, got %v", err)
	}
}
