package services_test

import (
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

func (f *ticketFixture) todoUnder(t *testing.T, parent domain.IssueID, title string) domain.Issue {
	t.Helper()
	issue, err := f.issueSvc.CreateIssue(t.Context(), f.owner, ports.CreateIssueInput{
		ProjectID: f.project, Kind: domain.IssueTodo, Title: title, ParentID: parent,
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

func TestLeavingPlanKeepsAMapOpenWhileATodoIsOpen(t *testing.T) {
	f := newTicketFixture(t)
	ctx := t.Context()
	work := f.ticket(t, f.project, "Wayfinder view")
	theMap := f.child(t, work.ID, domain.WayfinderMap, "Plan the wayfinder view")
	f.todoUnder(t, theMap.ID, "Step")

	cycle, err := f.cycleSvc.OpenCycle(ctx, f.owner, work.ID)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.cycleSvc.SetCycleMap(ctx, f.owner, cycle.ID, theMap.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := f.cycleSvc.AdvancePhase(ctx, f.owner, cycle.ID, domain.PhaseDo); err != nil {
		t.Fatal(err)
	}

	got, err := f.issueSvc.GetIssue(ctx, f.owner, theMap.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.Status.IsTerminal() {
		t.Fatalf("map status = %s, want it held open by its todo", got.Status)
	}
}
