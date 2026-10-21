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

func (s *ProjectService) InDomain(ctx context.Context, domainID string) ([]domain.Project, error) {
	projects, err := s.repo.List(ctx, true)
	if err != nil {
		return nil, err
	}

	out := make([]domain.Project, 0, len(projects))
	for _, p := range projects {
		if p.DomainID == domainID {
			out = append(out, p)
		}
	}
	return out, nil
}
