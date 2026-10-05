package client

import "testing"

func strptr(s string) *string { return &s }

func TestFiltersAskForTheArchivedView(t *testing.T) {
	if got := (TicketFilter{Archived: true}).query(); got != "?archived=only" {
		t.Errorf("ticket query = %q", got)
	}
	if got := (TicketFilter{}).query(); got != "" {
		t.Errorf("default ticket query = %q, want none", got)
	}
}

func TestTicketFilterCarriesTheParentAndPlan(t *testing.T) {
	if got := (TicketFilter{ParentID: "t1", PlanID: "p1"}).query(); got != "?parent=t1&plan_id=p1" {
		t.Errorf("query = %q", got)
	}
}
