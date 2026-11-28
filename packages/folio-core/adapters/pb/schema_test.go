package pb_test

import (
	"slices"
	"testing"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/adapters/pb"
)

// The repositories address these columns by name, so a relation dropped from
// the schema reads as an empty field rather than an error.
func TestSchemaKeepsTheRelationsTheRepositoriesRead(t *testing.T) {
	s := setup(t)

	for _, want := range []struct{ collection, field string }{
		{pb.ColPlans, "issue"},
		{pb.ColInterviews, "issue"},
		{pb.ColInterviews, "project"},
		{pb.ColInterviewEvents, "interview"},
		{pb.ColInterviewEvents, "project"},
		{pb.ColEntries, "issue"},
		{pb.ColEntries, "plan"},
		{pb.ColIssues, "plan"},
		{pb.ColIssues, "resolution"},
		{pb.ColIssues, "resolution_entry"},
		{pb.ColProjects, "domain"},
		{pb.ColMembers, "domain"},
		{pb.ColDomains, "client"},
	} {
		c, err := s.app.FindCollectionByNameOrId(want.collection)
		if err != nil {
			t.Fatalf("%s: %v", want.collection, err)
		}
		if c.Fields.GetByName(want.field) == nil {
			t.Errorf("%s has no %s field", want.collection, want.field)
		}
	}
}

func TestEntriesAcceptTheResolutionKind(t *testing.T) {
	s := setup(t)

	c, err := s.app.FindCollectionByNameOrId(pb.ColEntries)
	if err != nil {
		t.Fatal(err)
	}
	field, ok := c.Fields.GetByName("kind").(*core.SelectField)
	if !ok {
		t.Fatal("entries.kind is not a select field")
	}
	field.Values = slices.DeleteFunc(field.Values, func(v string) bool { return v == "resolution" })
	if err := s.app.Save(c); err != nil {
		t.Fatal(err)
	}

	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}

	c, err = s.app.FindCollectionByNameOrId(pb.ColEntries)
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Contains(c.Fields.GetByName("kind").(*core.SelectField).Values, "resolution") {
		t.Fatal("Register did not add the resolution kind to an existing collection")
	}
}

func TestIssuesAcceptThePendingStatus(t *testing.T) {
	s := setup(t)

	c, err := s.app.FindCollectionByNameOrId(pb.ColIssues)
	if err != nil {
		t.Fatal(err)
	}
	field, ok := c.Fields.GetByName("status").(*core.SelectField)
	if !ok {
		t.Fatal("issues.status is not a select field")
	}
	field.Values = slices.DeleteFunc(field.Values, func(v string) bool { return v == "pending" })
	if err := s.app.Save(c); err != nil {
		t.Fatal(err)
	}

	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}

	c, err = s.app.FindCollectionByNameOrId(pb.ColIssues)
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Contains(c.Fields.GetByName("status").(*core.SelectField).Values, "pending") {
		t.Fatal("Register did not add the pending status to an existing collection")
	}
}

func TestKnowledgeGainsTheStructuredFieldsOnAnExistingDatabase(t *testing.T) {
	s := setup(t)
	names := []string{"symptom", "errors", "cause", "fix", "verification", "source"}

	for _, suffix := range []string{"ai", "ad", "au"} {
		if _, err := s.app.DB().NewQuery("DROP TRIGGER IF EXISTS fts_" + pb.ColKnowledge + "_" + suffix).Execute(); err != nil {
			t.Fatal(err)
		}
	}

	c, err := s.app.FindCollectionByNameOrId(pb.ColKnowledge)
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range names {
		c.Fields.RemoveByName(name)
	}
	if err := s.app.Save(c); err != nil {
		t.Fatal(err)
	}

	if err := pb.Register(s.app); err != nil {
		t.Fatal(err)
	}

	c, err = s.app.FindCollectionByNameOrId(pb.ColKnowledge)
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range names {
		if c.Fields.GetByName(name) == nil {
			t.Errorf("Register did not add %s to an existing knowledge collection", name)
		}
	}
}
