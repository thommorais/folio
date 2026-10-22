package app

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"unicode/utf8"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type TicketService struct {
	repo      ports.TicketRepository
	listeners listeners
}

var _ ports.TicketUseCase = (*TicketService)(nil)

func NewTicketService(repo ports.TicketRepository, listeners ...ChangeListener) *TicketService {
	return &TicketService{repo: repo, listeners: listeners}
}

func (s *TicketService) CreateTicket(ctx context.Context, project string, input domain.IssueEdit) (string, error) {
	input.Title = strings.TrimSpace(input.Title)
	if err := input.Validate(); err != nil {
		return "", err
	}
	if strings.TrimSpace(input.Body) == "" {
		input.Body = ""
	}
	defer s.listeners.notify(domain.Change{Topic: domain.TopicIssues, ProjectID: project})
	return s.repo.CreateTicket(ctx, project, input)
}

func (s *TicketService) SetStatus(ctx context.Context, issue domain.Issue, status domain.IssueStatus, open int) error {
	if !slices.Contains(domain.IssueStatuses, status) {
		return domain.ErrInvalidInput
	}
	if reason := domain.StatusHold(issue, status, open); reason != "" {
		return fmt.Errorf("%w: %s", domain.ErrInvalidInput, reason)
	}
	if status == issue.Status {
		return nil
	}
	defer s.listeners.notify(domain.Change{Topic: domain.TopicIssues, ProjectID: issue.ProjectID})
	return s.repo.PatchIssue(ctx, issue.ID, domain.IssuePatch{Status: status})
}

func (s *TicketService) Resolve(ctx context.Context, issue domain.Issue, answer, detail string, status domain.IssueStatus) error {
	answer, detail = strings.TrimSpace(answer), strings.TrimSpace(detail)
	if answer == "" || issue.Status.Terminal() || !domain.NeedsAnswer(issue) || (status != domain.StatusDone && status != domain.StatusCancelled) {
		return domain.ErrInvalidInput
	}
	defer s.listeners.notify(
		domain.Change{Topic: domain.TopicIssues, ProjectID: issue.ProjectID},
		domain.Change{Topic: domain.TopicEntries, ProjectID: issue.ProjectID},
	)
	entryID := ""
	if detail != "" {
		var err error
		entryID, err = s.repo.CreateResolution(ctx, issue.ProjectID, issue.ID, detail)
		if err != nil {
			return err
		}
	}
	patch := domain.IssuePatch{Status: status, Resolution: &answer}
	if entryID != "" {
		patch.ResolutionEntry = &entryID
	}
	err := s.repo.PatchIssue(ctx, issue.ID, patch)
	if err != nil && entryID != "" {
		if cleanup := s.repo.DeleteEntry(context.WithoutCancel(ctx), entryID); cleanup != nil {
			return fmt.Errorf("%w; could not remove unused reasoning entry: %v", err, cleanup)
		}
	}
	return err
}

func (s *TicketService) EditIssue(ctx context.Context, id string, edit domain.IssueEdit) error {
	edit.Title = strings.TrimSpace(edit.Title)
	if err := edit.Validate(); err != nil {
		return err
	}
	defer s.listeners.notify(domain.Change{Topic: domain.TopicIssues})
	return s.repo.EditIssue(ctx, id, edit)
}

func (s *TicketService) ArchiveIssue(ctx context.Context, id string, archived bool) error {
	defer s.listeners.notify(domain.Change{Topic: domain.TopicIssues})
	return s.repo.PatchIssue(ctx, id, domain.IssuePatch{Archived: &archived})
}

func (s *TicketService) DeleteIssue(ctx context.Context, id string) error {
	defer s.listeners.notify(domain.Change{Topic: domain.TopicIssues})
	return s.repo.DeleteIssue(ctx, id)
}

func (s *TicketService) Shares(ctx context.Context, project, issue string) ([]domain.ShareLink, error) {
	links, err := s.repo.Shares(ctx, project)
	if err != nil {
		return nil, err
	}
	var out []domain.ShareLink
	for _, link := range links {
		if link.IssueID == issue {
			out = append(out, link)
		}
	}
	return out, nil
}

func (s *TicketService) CreateShare(ctx context.Context, id, label string) (domain.ShareLink, error) {
	label = strings.TrimSpace(label)
	if label == "" || utf8.RuneCountInString(label) > 120 {
		return domain.ShareLink{}, domain.ErrInvalidInput
	}
	return s.repo.CreateShare(ctx, id, label)
}

func (s *TicketService) RevokeShare(ctx context.Context, id string) error {
	return s.repo.RevokeShare(ctx, id)
}

func (s *TicketService) PlanShares(ctx context.Context, project, plan string) ([]domain.ShareLink, error) {
	links, err := s.repo.Shares(ctx, project)
	if err != nil {
		return nil, err
	}
	out := []domain.ShareLink{}
	for _, link := range links {
		if link.PlanID == plan {
			out = append(out, link)
		}
	}
	return out, nil
}

func (s *TicketService) CreatePlanShare(ctx context.Context, id, label string) (domain.ShareLink, error) {
	label = strings.TrimSpace(label)
	if label == "" || utf8.RuneCountInString(label) > 120 {
		return domain.ShareLink{}, domain.ErrInvalidInput
	}
	return s.repo.CreatePlanShare(ctx, id, label)
}
func (s *TicketService) ShareURL(token string) string { return s.repo.ShareURL(token) }
