package rules_test

import (
	"strings"
	"testing"
	"time"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

func noteBase() domain.Issue {
	return domain.Issue{
		ProjectID: "p", Kind: domain.IssueTicket, Slug: "a-slug",
		Title: "Title", Status: domain.IssueOpen,
	}
}

func TestValidateIssueAcceptsANoteOfOneLine(t *testing.T) {
	issue := noteBase()
	issue.Note = strings.Repeat("a", rules.TitleMaxLen)
	if err := rules.ValidateIssue(issue); err != nil {
		t.Fatalf("a 200-character note was rejected: %v", err)
	}
}

func TestValidateIssueRejectsANoteOverTheLimit(t *testing.T) {
	issue := noteBase()
	issue.Note = strings.Repeat("a", rules.TitleMaxLen+1)
	if err := rules.ValidateIssue(issue); err == nil {
		t.Fatal("a 201-character note was accepted")
	}
}

func TestValidateIssueRejectsANoteWithALineBreak(t *testing.T) {
	for _, note := range []string{"first\nsecond", "first\rsecond"} {
		issue := noteBase()
		issue.Note = note
		if err := rules.ValidateIssue(issue); err == nil {
			t.Errorf("note %q was accepted", note)
		}
	}
}

func TestApplyNoteTrimsTheTextAndStampsTheTime(t *testing.T) {
	now := time.Date(2026, 12, 1, 9, 0, 0, 0, time.UTC)

	issue := rules.ApplyNote(noteBase(), "  waiting on the API review  ", now)

	if issue.Note != "waiting on the API review" {
		t.Errorf("note = %q", issue.Note)
	}
	if issue.NoteAt == nil || !issue.NoteAt.Equal(now) {
		t.Errorf("note_at = %v, want %v", issue.NoteAt, now)
	}
}

func TestApplyNoteRestampsTheSameText(t *testing.T) {
	first := time.Date(2026, 12, 1, 9, 0, 0, 0, time.UTC)
	later := first.Add(3 * time.Hour)

	issue := rules.ApplyNote(noteBase(), "still blocked", first)
	issue = rules.ApplyNote(issue, "still blocked", later)

	if issue.NoteAt == nil || !issue.NoteAt.Equal(later) {
		t.Errorf("note_at = %v, want %v", issue.NoteAt, later)
	}
}

func TestApplyNoteWithBlankTextClearsTheNoteAndItsTime(t *testing.T) {
	now := time.Date(2026, 12, 1, 9, 0, 0, 0, time.UTC)
	issue := rules.ApplyNote(noteBase(), "something", now)

	issue = rules.ApplyNote(issue, "   ", now.Add(time.Hour))

	if issue.Note != "" || issue.NoteAt != nil {
		t.Errorf("want no note, got %q at %v", issue.Note, issue.NoteAt)
	}
}
