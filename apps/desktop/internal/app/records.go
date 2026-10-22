package app

import (
	"context"
	"strings"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type RecordService struct{ repo ports.RecordRepository }

var _ ports.RecordUseCase = (*RecordService)(nil)

func NewRecordService(repo ports.RecordRepository) *RecordService { return &RecordService{repo: repo} }
func (s *RecordService) Shared(ctx context.Context, token string) (domain.Shared, error) {
	return s.repo.Shared(ctx, token)
}
func (s *RecordService) Plan(ctx context.Context, id string) (domain.Plan, error) {
	return s.repo.Plan(ctx, id)
}
func (s *RecordService) Entry(ctx context.Context, id string) (domain.Entry, error) {
	return s.repo.Entry(ctx, id)
}
func (s *RecordService) EntryBySlug(ctx context.Context, project, slug string) (domain.Entry, error) {
	return s.repo.EntryBySlug(ctx, project, slug)
}
func (s *RecordService) Knowledge(ctx context.Context, term string) ([]domain.Knowledge, error) {
	return s.repo.Knowledge(ctx, strings.TrimSpace(term), domain.MaxPageSize)
}
func (s *RecordService) Note(ctx context.Context, ref string) (domain.Knowledge, error) {
	return s.repo.Note(ctx, ref)
}
func (s *RecordService) Search(ctx context.Context, term string) ([]domain.SearchHit, error) {
	term = strings.TrimSpace(term)
	if term == "" {
		return nil, nil
	}
	return s.repo.Search(ctx, term, 100)
}
