package pb_test

import (
	"slices"
	"testing"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

func TestRegisterTurnsTodosIntoTickets(t *testing.T) {
	s := setup(t)

	issues, err := s.app.FindCollectionByNameOrId(pb.ColIssues)
	if err != nil {
		t.Fatal(err)
	}
	issues.Fields.GetByName("kind").(*core.SelectField).Values = []string{"ticket", "todo"}
	if err := s.app.Save(issues); err != nil {
		t.Fatal(err)
	}

	step := newRecord(t, s.app, pb.ColIssues, map[string]any{
		"domain": s.domain.Id, "project": s.project.Id, "kind": "todo",
		"slug": "wire-the-webhook", "title": "Wire the webhook", "status": "in_progress",
		"priority": "high", "position": 3, "plan": "",
	})

	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}

	got, err := s.app.FindRecordById(pb.ColIssues, step.Id)
	if err != nil {
		t.Fatal(err)
	}
	if got.GetString("kind") != "ticket" {
		t.Errorf("kind = %q, want ticket", got.GetString("kind"))
	}
	if got.GetString("slug") != "wire-the-webhook" || got.GetString("status") != "in_progress" || got.GetInt("position") != 3 {
		t.Errorf("the migration changed more than the kind: %v", got.FieldsData())
	}

	issues, err = s.app.FindCollectionByNameOrId(pb.ColIssues)
	if err != nil {
		t.Fatal(err)
	}
	if values := issues.Fields.GetByName("kind").(*core.SelectField).Values; !slices.Equal(values, []string{"ticket"}) {
		t.Errorf("kind options = %v, want only ticket", values)
	}

	hit, ok := find(search(t, s.app, s.project.Id, domain.SearchQuery{Text: "webhook"}), step.Id)
	if !ok || hit.Kind != domain.SearchKindTicket {
		t.Errorf("search hit = %+v (found %v), want a ticket", hit, ok)
	}
}
