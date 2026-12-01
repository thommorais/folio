package services_test

import (
	"errors"
	"testing"
	"time"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
)

func TestCreateIssueStoresTheNoteWithTheCreationTime(t *testing.T) {
	f := newIssueFixture(t)

	issue, err := f.svc.CreateIssue(t.Context(), f.owner, ports.CreateIssueInput{
		ProjectID: f.project, Kind: domain.IssueTicket, Title: "Gate", Note: " drafting the gate ",
	})
	if err != nil {
		t.Fatal(err)
	}

	if issue.Note != "drafting the gate" {
		t.Errorf("note = %q", issue.Note)
	}
	if issue.NoteAt == nil || !issue.NoteAt.Equal(issue.CreatedAt) {
		t.Errorf("note_at = %v, want %v", issue.NoteAt, issue.CreatedAt)
	}
}

func TestCreateIssueWithoutANoteLeavesNoteAtEmpty(t *testing.T) {
	f := newIssueFixture(t)

	issue := f.create(t, domain.IssueTicket, "Gate")

	if issue.Note != "" || issue.NoteAt != nil {
		t.Errorf("want no note, got %q at %v", issue.Note, issue.NoteAt)
	}
}

func TestUpdateIssueSetsTheNoteAtTheUpdateTime(t *testing.T) {
	f := newIssueFixture(t)
	issue := f.create(t, domain.IssueTicket, "Gate")
	f.clock.now = f.clock.now.Add(2 * time.Hour)

	updated, err := f.svc.UpdateIssue(t.Context(), f.owner, issue.ID, ports.UpdateIssueInput{Note: ptr("waiting on review")})
	if err != nil {
		t.Fatal(err)
	}

	if updated.Note != "waiting on review" {
		t.Errorf("note = %q", updated.Note)
	}
	if updated.NoteAt == nil || !updated.NoteAt.Equal(f.clock.now) {
		t.Errorf("note_at = %v, want %v", updated.NoteAt, f.clock.now)
	}
}

func TestUpdateIssueWithoutANoteKeepsTheNoteAndItsTime(t *testing.T) {
	f := newIssueFixture(t)
	issue := f.create(t, domain.IssueTicket, "Gate")
	noted, err := f.svc.UpdateIssue(t.Context(), f.owner, issue.ID, ports.UpdateIssueInput{Note: ptr("waiting on review")})
	if err != nil {
		t.Fatal(err)
	}
	f.clock.now = f.clock.now.Add(time.Hour)

	updated, err := f.svc.UpdateIssue(t.Context(), f.owner, issue.ID, ports.UpdateIssueInput{Title: ptr("Gate v2")})
	if err != nil {
		t.Fatal(err)
	}

	if updated.Note != "waiting on review" || updated.NoteAt == nil || !updated.NoteAt.Equal(*noted.NoteAt) {
		t.Errorf("note changed to %q at %v", updated.Note, updated.NoteAt)
	}
}

func TestUpdateIssueRejectsANoteWithALineBreak(t *testing.T) {
	f := newIssueFixture(t)
	issue := f.create(t, domain.IssueTicket, "Gate")

	_, err := f.svc.UpdateIssue(t.Context(), f.owner, issue.ID, ports.UpdateIssueInput{Note: ptr("one\ntwo")})
	if !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("want an invalid error, got %v", err)
	}
}

func TestClosingAnIssueKeepsItsNote(t *testing.T) {
	f := newIssueFixture(t)
	issue := f.create(t, domain.IssueTicket, "Gate")
	if _, err := f.svc.UpdateIssue(t.Context(), f.owner, issue.ID, ports.UpdateIssueInput{Note: ptr("shipped behind a flag")}); err != nil {
		t.Fatal(err)
	}

	done, err := f.svc.UpdateIssue(t.Context(), f.owner, issue.ID, ports.UpdateIssueInput{Status: ptr(domain.IssueDone)})
	if err != nil {
		t.Fatal(err)
	}

	if done.Note != "shipped behind a flag" {
		t.Errorf("note = %q after close", done.Note)
	}
}
