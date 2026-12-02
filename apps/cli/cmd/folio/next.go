package main

import (
	"fmt"

	"folio/cli/internal/client"
)

func closedStatus(status string) bool {
	return status == "done" || status == "cancelled"
}

func nextAfterCreate(t client.Ticket) string {
	switch t.Wayfinder {
	case "map":
		return "next: folio ticket frontier " + t.ID
	case "grilling":
		return "next: folio interview start " + t.ID
	}
	return ""
}

func nextAfterClose(closed client.Ticket, parent client.TicketBrief) string {
	if closedStatus(parent.Ticket.Status) {
		return ""
	}
	for _, child := range parent.Children {
		if child.ID != closed.ID && !child.Archived && !closedStatus(child.Status) {
			if parent.Ticket.Wayfinder == "map" {
				return "next: folio ticket frontier " + parent.Ticket.ID
			}
			return ""
		}
	}
	return fmt.Sprintf("next: folio ticket update %s --status done", parent.Ticket.ID)
}

func nextAfterClosing(folio *client.Client, closed client.Ticket) string {
	if flagJSON || closed.ParentID == "" || !closedStatus(closed.Status) {
		return ""
	}
	brief, err := folio.GetTicketBrief(closed.ParentID, 0)
	if err != nil {
		return ""
	}
	return nextAfterClose(closed, brief)
}

func nextAfterPlan(plan client.Plan) string {
	return fmt.Sprintf("next: folio ticket create \"<title>\" --plan %s", plan.ID)
}
