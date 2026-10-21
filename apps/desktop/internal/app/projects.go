package app

import (
	"context"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type ProjectService struct {
	repo ports.ProjectRepository
}

var _ ports.ProjectUseCase = (*ProjectService)(nil)

func NewProjectService(repo ports.ProjectRepository) *ProjectService {
	return &ProjectService{repo: repo}
}

func (s *ProjectService) List(ctx context.Context, includeArchived bool) ([]domain.Project, error) {
	return s.repo.List(ctx, includeArchived)
}
