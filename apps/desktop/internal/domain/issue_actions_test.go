package domain

import "testing"

func TestStatusChoicesProtectAnswersAndMaps(t *testing.T) {
	cases := []struct {
		issue   Issue
		next    IssueStatus
		open    int
		blocked bool
	}{
		{Issue{Status: StatusCancelled}, StatusOpen, 0, true},
		{Issue{Status: StatusOpen, Wayfinder: "research"}, StatusDone, 0, true},
		{Issue{Status: StatusOpen, Wayfinder: "decision", Resolution: "  "}, StatusCancelled, 0, true},
		{Issue{Status: StatusOpen, Wayfinder: "decision", Resolution: "Yes"}, StatusDone, 0, false},
		{Issue{Status: StatusOpen, Wayfinder: "map"}, StatusDone, 2, true},
		{Issue{Status: StatusOpen, Wayfinder: "map"}, StatusCancelled, 2, false},
		{Issue{Status: StatusOpen, Wayfinder: "map"}, StatusDone, 0, false},
		{Issue{Status: StatusOpen}, StatusDone, 2, false},
		{Issue{Status: StatusDone, Wayfinder: "map"}, StatusDone, 2, false},
	}
	for _, tc := range cases {
		if got := StatusHold(tc.issue, tc.next, tc.open); (got != "") != tc.blocked {
			t.Errorf("%+v -> %s: hold = %q", tc.issue, tc.next, got)
		}
	}
}

func TestIssueEditValidation(t *testing.T) {
	for _, size := range []int{0, 1, 2, 3, 5, 8} {
		if err := (IssueEdit{Title: "Title", Priority: PriorityMedium, Size: size}).Validate(); err != nil {
			t.Fatal(err)
		}
	}
	for _, edit := range []IssueEdit{{Title: "  ", Priority: PriorityLow}, {Title: "Title", Priority: "urgent"}, {Title: "Title", Priority: PriorityLow, Size: 4}} {
		if edit.Validate() == nil {
			t.Errorf("accepted %+v", edit)
		}
	}
}
