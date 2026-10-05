package services_test

import (
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

func (f *ticketFixture) reparent(t *testing.T, id, parent domain.IssueID) error {
	t.Helper()
	_, err := f.issueSvc.UpdateIssue(t.Context(), f.owner, id, ports.UpdateIssueInput{ParentID: ptr(parent)})
	return err
}

func TestAMapAboveTheTicketCannotHoldItsCycle(t *testing.T) {
	f := newTicketFixture(t)
	ctx := t.Context()
	theMap := f.child(t, "", domain.WayfinderMap, "Map")
	middle := f.child(t, theMap.ID, "", "Middle")
	work := f.child(t, middle.ID, "", "Work")

	for _, ticket := range []domain.Issue{middle, work} {
		cycle, err := f.cycleSvc.OpenCycle(ctx, f.owner, ticket.ID)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := f.cycleSvc.SetCycleMap(ctx, f.owner, cycle.ID, theMap.ID); !errors.Is(err, domain.ErrValidation) {
			t.Fatalf("a map above %q must be refused, got %v", ticket.Title, err)
		}
	}
}

func TestAMapBelowTheTicketCanHoldItsCycle(t *testing.T) {
	f := newTicketFixture(t)
	ctx := t.Context()
	work := f.ticket(t, f.project, "Work")
	theMap := f.child(t, work.ID, domain.WayfinderMap, "Map")

	cycle, err := f.cycleSvc.OpenCycle(ctx, f.owner, work.ID)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.cycleSvc.SetCycleMap(ctx, f.owner, cycle.ID, theMap.ID); err != nil {
		t.Fatalf("a map under the ticket is the intended shape, got %v", err)
	}
}

func TestATicketCannotMoveUnderTheMapHoldingItsCycle(t *testing.T) {
	f := newTicketFixture(t)
	ctx := t.Context()
	work := f.ticket(t, f.project, "Work")
	theMap := f.child(t, work.ID, domain.WayfinderMap, "Map")
	cycle, err := f.cycleSvc.OpenCycle(ctx, f.owner, work.ID)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.cycleSvc.SetCycleMap(ctx, f.owner, cycle.ID, theMap.ID); err != nil {
		t.Fatal(err)
	}

	if err := f.reparent(t, work.ID, theMap.ID); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("moving the ticket under its own map must be refused, got %v", err)
	}
}

func TestATicketCannotMoveUnderItsMapThroughADescendant(t *testing.T) {
	f := newTicketFixture(t)
	ctx := t.Context()
	outer := f.ticket(t, f.project, "Outer")
	work := f.child(t, outer.ID, "", "Work")
	other := f.ticket(t, f.project, "Other")
	theMap := f.child(t, other.ID, domain.WayfinderMap, "Map")
	cycle, err := f.cycleSvc.OpenCycle(ctx, f.owner, work.ID)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.cycleSvc.SetCycleMap(ctx, f.owner, cycle.ID, theMap.ID); err != nil {
		t.Fatal(err)
	}

	if err := f.reparent(t, outer.ID, theMap.ID); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("moving an ancestor of the ticket under its map must be refused, got %v", err)
	}
}

func TestATicketCanMoveUnderAnUnrelatedIssue(t *testing.T) {
	f := newTicketFixture(t)
	ctx := t.Context()
	work := f.ticket(t, f.project, "Work")
	theMap := f.child(t, work.ID, domain.WayfinderMap, "Map")
	elsewhere := f.ticket(t, f.project, "Elsewhere")
	cycle, err := f.cycleSvc.OpenCycle(ctx, f.owner, work.ID)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.cycleSvc.SetCycleMap(ctx, f.owner, cycle.ID, theMap.ID); err != nil {
		t.Fatal(err)
	}

	if err := f.reparent(t, work.ID, elsewhere.ID); err != nil {
		t.Fatalf("an unrelated parent is fine, got %v", err)
	}
}
