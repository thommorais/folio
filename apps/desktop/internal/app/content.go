package app

import (
	"context"
	"slices"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type ChangeListener interface {
	Changed(domain.Change)
}

type listeners []ChangeListener

func (l listeners) notify(changes ...domain.Change) {
	for _, change := range changes {
		for _, listener := range l {
			listener.Changed(change)
		}
	}
}

type issueQuery struct {
	project  string
	archived bool
}

type entryQuery struct {
	project string
	filter  domain.EntryFilter
}

type ContentService struct {
	repo    ports.ContentRepository
	issues  memos[issueQuery, []domain.Issue]
	plans   memos[string, []domain.Plan]
	entries memos[entryQuery, []domain.Entry]
}

var _ ports.ContentUseCase = (*ContentService)(nil)
var _ ChangeListener = (*ContentService)(nil)

func NewContentService(repo ports.ContentRepository) *ContentService {
	return &ContentService{repo: repo}
}

func (s *ContentService) Issues(ctx context.Context, projectID string, archived bool) ([]domain.Issue, error) {
	issues, err := s.issues.get(issueQuery{projectID, archived}, func() ([]domain.Issue, error) {
		return s.repo.Issues(ctx, projectID, domain.MaxPageSize, archived)
	})
	return slices.Clone(issues), err
}

func (s *ContentService) Entries(ctx context.Context, projectID string, filter domain.EntryFilter) ([]domain.Entry, error) {
	if filter.Limit == 0 {
		filter.Limit = domain.MaxPageSize
	}
	entries, err := s.entries.get(entryQuery{projectID, filter}, func() ([]domain.Entry, error) {
		return s.repo.Entries(ctx, projectID, filter)
	})
	return slices.Clone(entries), err
}

func (s *ContentService) Plans(ctx context.Context, projectID string) ([]domain.Plan, error) {
	plans, err := s.plans.get(projectID, func() ([]domain.Plan, error) {
		return s.repo.Plans(ctx, projectID, domain.MaxPageSize)
	})
	return slices.Clone(plans), err
}

func (s *ContentService) Forget() {
	s.Changed(domain.Change{Topic: domain.TopicAll})
}

func (s *ContentService) Changed(change domain.Change) {
	inProject := func(project string) bool { return change.ProjectID == "" || change.ProjectID == project }
	switch change.Topic {
	case domain.TopicIssues:
		s.issues.forget(func(q issueQuery) bool { return inProject(q.project) })
	case domain.TopicPlans:
		s.plans.forget(inProject)
	case domain.TopicEntries:
		s.entries.forget(func(q entryQuery) bool { return inProject(q.project) })
	case domain.TopicAll:
		s.issues.forget(everything)
		s.plans.forget(everything)
		s.entries.forget(everything)
	}
}
