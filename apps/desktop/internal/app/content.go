package app

import (
	"context"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type ContentService struct {
	repo ports.ContentRepository
}

var _ ports.ContentUseCase = (*ContentService)(nil)

func NewContentService(repo ports.ContentRepository) *ContentService {
	return &ContentService{repo: repo}
}

func (s *ContentService) Issues(ctx context.Context, projectID string, archived bool) ([]domain.Issue, error) {
	return s.repo.Issues(ctx, projectID, domain.MaxPageSize, archived)
}

func (s *ContentService) Entries(ctx context.Context, projectID string, filter domain.EntryFilter) ([]domain.Entry, error) {
	if filter.Limit == 0 {
		filter.Limit = domain.MaxPageSize
	}
	return s.repo.Entries(ctx, projectID, filter)
}

func (s *ContentService) Plans(ctx context.Context, projectID string) ([]domain.Plan, error) {
	return s.repo.Plans(ctx, projectID, domain.MaxPageSize)
}
