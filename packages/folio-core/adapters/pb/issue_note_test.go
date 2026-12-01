package pb_test

import (
	"testing"
	"time"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

func TestIssueNoteRoundTripsAndClears(t *testing.T) {
	s := setup(t)
	repo := pb.NewIssueRepository(s.app)
	issue := newIssue(t, s, domain.IssueTicket, "noted")

	at := time.Date(2026, 12, 1, 9, 30, 0, 0, time.UTC)
	issue.Note = "waiting on the API review"
	issue.NoteAt = &at
	if _, err := repo.Update(t.Context(), issue); err != nil {
		t.Fatal(err)
	}

	got, err := repo.GetByID(t.Context(), issue.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.Note != issue.Note || got.NoteAt == nil || !got.NoteAt.Equal(at) {
		t.Fatalf("got note %q at %v", got.Note, got.NoteAt)
	}

	got.Note = ""
	got.NoteAt = nil
	if _, err := repo.Update(t.Context(), got); err != nil {
		t.Fatal(err)
	}
	cleared, err := repo.GetByID(t.Context(), issue.ID)
	if err != nil {
		t.Fatal(err)
	}
	if cleared.Note != "" || cleared.NoteAt != nil {
		t.Fatalf("want no note, got %q at %v", cleared.Note, cleared.NoteAt)
	}
}

func TestRegisterAddsTheNoteFieldsToAnExistingIssuesCollection(t *testing.T) {
	s := setup(t)

	c, err := s.app.FindCollectionByNameOrId(pb.ColIssues)
	if err != nil {
		t.Fatal(err)
	}
	c.Fields.RemoveByName("note")
	c.Fields.RemoveByName("note_at")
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
	for _, name := range []string{"note", "note_at"} {
		if c.Fields.GetByName(name) == nil {
			t.Errorf("Register did not add issues.%s", name)
		}
	}
}
