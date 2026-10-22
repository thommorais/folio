package app_test

import (
	"context"
	"errors"
	"reflect"
	"testing"

	"folio/desktop/internal/app"
	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type ticketRepo struct {
	ports.TicketRepository
	calls    []string
	patch    domain.IssuePatch
	patchErr error
	entryErr error
	edit     domain.IssueEdit
	label    string
}

func (r *ticketRepo) Shares(context.Context, string) ([]domain.ShareLink, error) {
	return []domain.ShareLink{{ID: "a", IssueID: "i"}, {ID: "b", IssueID: "other"}}, nil
}

func (r *ticketRepo) CreateShare(_ context.Context, _ string, label string) (domain.ShareLink, error) {
	r.label = label
	return domain.ShareLink{}, nil
}

func TestTicketSharesAreScopedAndLabelsValidated(t *testing.T) {
	r := &ticketRepo{}
	s := app.NewTicketService(r)
	ctx := context.Background()
	links, err := s.Shares(ctx, "p", "i")
	if err != nil || len(links) != 1 || links[0].ID != "a" {
		t.Fatalf("links = %v, %v", links, err)
	}
	if _, err := s.CreateShare(ctx, "i", "   "); !errors.Is(err, domain.ErrInvalidInput) {
		t.Fatal("accepted blank label")
	}
	if _, err := s.CreateShare(ctx, "i", " Vendor "); err != nil {
		t.Fatal(err)
	}
	if r.label != "Vendor" {
		t.Fatalf("label = %q", r.label)
	}
}

func (r *ticketRepo) PatchIssue(_ context.Context, id string, patch domain.IssuePatch) error {
	r.calls = append(r.calls, "patch:"+id)
	r.patch = patch
	return r.patchErr
}

func (r *ticketRepo) CreateResolution(_ context.Context, project, issue, body string) (string, error) {
	r.calls = append(r.calls, "entry:"+project+":"+issue+":"+body)
	return "entry1", r.entryErr
}

func (r *ticketRepo) DeleteEntry(_ context.Context, id string) error {
	r.calls = append(r.calls, "delete:"+id)
	return nil
}

func (r *ticketRepo) EditIssue(_ context.Context, _ string, edit domain.IssueEdit) error {
	r.edit = edit
	return nil
}

func TestResolveSavesReasoningBeforeClosingAndCleansUpOnFailure(t *testing.T) {
	issue := domain.Issue{ID: "i", ProjectID: "p", Status: domain.StatusOpen, Wayfinder: "research"}
	failure := errors.New("write failed")
	for _, tc := range []struct {
		name               string
		detail             string
		entryErr, patchErr error
		calls              []string
	}{
		{"answer only", " ", nil, nil, []string{"patch:i"}},
		{"reasoning", " detail ", nil, nil, []string{"entry:p:i:detail", "patch:i"}},
		{"entry failure", "detail", failure, nil, []string{"entry:p:i:detail"}},
		{"patch failure", "detail", nil, failure, []string{"entry:p:i:detail", "patch:i", "delete:entry1"}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := &ticketRepo{entryErr: tc.entryErr, patchErr: tc.patchErr}
			err := app.NewTicketService(r).Resolve(context.Background(), issue, " Answer ", tc.detail, domain.StatusDone)
			if !reflect.DeepEqual(r.calls, tc.calls) {
				t.Fatalf("calls = %v", r.calls)
			}
			if (err != nil) != (tc.entryErr != nil || tc.patchErr != nil) {
				t.Fatalf("error = %v", err)
			}
			if tc.entryErr == nil {
				if r.patch.Resolution == nil || *r.patch.Resolution != "Answer" || r.patch.Status != domain.StatusDone {
					t.Fatalf("patch = %+v", r.patch)
				}
				if tc.detail == " " && r.patch.ResolutionEntry != nil {
					t.Fatal("unexpected entry")
				}
			}
		})
	}
}

func TestTicketServiceRejectsInvalidWrites(t *testing.T) {
	r := &ticketRepo{}
	s := app.NewTicketService(r)
	ctx := context.Background()
	issue := domain.Issue{ID: "i", Wayfinder: "decision", Status: domain.StatusOpen}
	for _, status := range []domain.IssueStatus{domain.StatusDone, domain.StatusCancelled, "unknown"} {
		if !errors.Is(s.SetStatus(ctx, issue, status, 0), domain.ErrInvalidInput) {
			t.Fatalf("accepted %s", status)
		}
	}
	for _, status := range []domain.IssueStatus{domain.StatusOpen, domain.StatusDone} {
		if !errors.Is(s.Resolve(ctx, issue, " ", "detail", status), domain.ErrInvalidInput) {
			t.Fatal("accepted blank answer")
		}
	}
	issue.Status = domain.StatusCancelled
	if s.Resolve(ctx, issue, "answer", "", domain.StatusDone) == nil {
		t.Fatal("resolved cancelled ticket")
	}
	if len(r.calls) != 0 {
		t.Fatalf("invalid writes reached repository: %v", r.calls)
	}
}

func TestTicketServiceEditsAndRestores(t *testing.T) {
	r := &ticketRepo{}
	s := app.NewTicketService(r)
	if err := s.EditIssue(context.Background(), "i", domain.IssueEdit{Title: " Title ", Priority: domain.PriorityLow}); err != nil {
		t.Fatal(err)
	}
	if r.edit.Title != "Title" || r.edit.Size != 0 {
		t.Fatalf("edit = %+v", r.edit)
	}
	if err := s.ArchiveIssue(context.Background(), "i", false); err != nil {
		t.Fatal(err)
	}
	if r.patch.Archived == nil || *r.patch.Archived {
		t.Fatal("restore flag not sent")
	}
}
