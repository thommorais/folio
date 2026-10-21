package app

import (
	"context"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type DirectoryService struct {
	repo ports.DirectoryRepository
}

var _ ports.DirectoryUseCase = (*DirectoryService)(nil)

func NewDirectoryService(repo ports.DirectoryRepository) *DirectoryService {
	return &DirectoryService{repo: repo}
}

func (s *DirectoryService) Clients(ctx context.Context) ([]domain.Client, error) {
	return s.repo.Clients(ctx)
}

func (s *DirectoryService) Domains(ctx context.Context) ([]domain.Domain, error) {
	return s.repo.Domains(ctx)
}
