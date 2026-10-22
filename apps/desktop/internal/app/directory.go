package app

import (
	"context"
	"slices"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type DirectoryService struct {
	repo    ports.DirectoryRepository
	clients memo[[]domain.Client]
	domains memo[[]domain.Domain]
}

var _ ports.DirectoryUseCase = (*DirectoryService)(nil)

func NewDirectoryService(repo ports.DirectoryRepository) *DirectoryService {
	return &DirectoryService{repo: repo}
}

func (s *DirectoryService) Clients(ctx context.Context) ([]domain.Client, error) {
	clients, err := s.clients.get(func() ([]domain.Client, error) { return s.repo.Clients(ctx) })
	return slices.Clone(clients), err
}

func (s *DirectoryService) Domains(ctx context.Context) ([]domain.Domain, error) {
	domains, err := s.domains.get(func() ([]domain.Domain, error) { return s.repo.Domains(ctx) })
	return slices.Clone(domains), err
}

func (s *DirectoryService) Changed(change domain.Change) {
	if change.Topic == domain.TopicClients || change.Topic == domain.TopicDomains || change.Topic == domain.TopicAll {
		s.Forget()
	}
}

func (s *DirectoryService) Forget() {
	s.clients.forget()
	s.domains.forget()
}
