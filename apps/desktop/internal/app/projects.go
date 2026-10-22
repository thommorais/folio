package app

import (
	"context"
	"slices"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type ProjectService struct {
	repo     ports.ProjectRepository
	active   memo[[]domain.Project]
	archived memo[[]domain.Project]
}

var _ ports.ProjectUseCase = (*ProjectService)(nil)

func NewProjectService(repo ports.ProjectRepository) *ProjectService {
	return &ProjectService{repo: repo}
}

func (s *ProjectService) List(ctx context.Context, includeArchived bool) ([]domain.Project, error) {
	cache := &s.active
	if includeArchived {
		cache = &s.archived
	}
	projects, err := cache.get(func() ([]domain.Project, error) { return s.repo.List(ctx, includeArchived) })
	return slices.Clone(projects), err
}

func (s *ProjectService) Changed(change domain.Change) {
	if change.Topic == domain.TopicProjects || change.Topic == domain.TopicAll {
		s.Forget()
	}
}

func (s *ProjectService) Forget() {
	s.active.forget()
	s.archived.forget()
}

func (s *ProjectService) InDomain(ctx context.Context, domainID string) ([]domain.Project, error) {
	projects, err := s.List(ctx, true)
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
