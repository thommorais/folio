package app

import (
	"context"
	"slices"
	"strings"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type entrySlug struct{ project, slug string }

type RecordService struct {
	repo       ports.RecordRepository
	knowledge  memos[string, []domain.Knowledge]
	notes      memos[string, domain.Knowledge]
	plans      memos[string, domain.Plan]
	entries    memos[string, domain.Entry]
	entrySlugs memos[entrySlug, domain.Entry]
}

var _ ports.RecordUseCase = (*RecordService)(nil)
var _ ChangeListener = (*RecordService)(nil)

func NewRecordService(repo ports.RecordRepository) *RecordService { return &RecordService{repo: repo} }
func (s *RecordService) Shared(ctx context.Context, token string) (domain.Shared, error) {
	return s.repo.Shared(ctx, token)
}
func (s *RecordService) Plan(ctx context.Context, id string) (domain.Plan, error) {
	return s.plans.get(id, func() (domain.Plan, error) { return s.repo.Plan(ctx, id) })
}
func (s *RecordService) Entry(ctx context.Context, id string) (domain.Entry, error) {
	return s.entries.get(id, func() (domain.Entry, error) { return s.repo.Entry(ctx, id) })
}
func (s *RecordService) EntryBySlug(ctx context.Context, project, slug string) (domain.Entry, error) {
	return s.entrySlugs.get(entrySlug{project, slug}, func() (domain.Entry, error) { return s.repo.EntryBySlug(ctx, project, slug) })
}
func (s *RecordService) Knowledge(ctx context.Context, term string) ([]domain.Knowledge, error) {
	term = strings.TrimSpace(term)
	notes, err := s.knowledge.get(term, func() ([]domain.Knowledge, error) {
		return s.repo.Knowledge(ctx, term, domain.MaxPageSize)
	})
	return slices.Clone(notes), err
}
func (s *RecordService) Note(ctx context.Context, ref string) (domain.Knowledge, error) {
	return s.notes.get(ref, func() (domain.Knowledge, error) { return s.repo.Note(ctx, ref) })
}
func (s *RecordService) Search(ctx context.Context, term string) ([]domain.SearchHit, error) {
	term = strings.TrimSpace(term)
	if term == "" {
		return nil, nil
	}
	return s.repo.Search(ctx, term, 100)
}

func (s *RecordService) Forget() {
	s.Changed(domain.Change{Topic: domain.TopicAll})
}

func (s *RecordService) Changed(change domain.Change) {
	switch change.Topic {
	case domain.TopicKnowledge:
		s.knowledge.forget(everything)
		s.notes.forget(everything)
	case domain.TopicPlans:
		s.plans.forget(everything)
	case domain.TopicEntries:
		s.entries.forget(everything)
		s.entrySlugs.forget(everything)
	case domain.TopicAll:
		s.knowledge.forget(everything)
		s.notes.forget(everything)
		s.plans.forget(everything)
		s.entries.forget(everything)
		s.entrySlugs.forget(everything)
	}
}
