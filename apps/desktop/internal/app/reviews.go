package app

import (
	"slices"
	"sync"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type ReviewsService struct {
	mu        sync.Mutex
	reviews   map[string]domain.Review
	listeners []func(domain.Review)
}

var _ ports.ReviewsUseCase = (*ReviewsService)(nil)

func NewReviewsService() *ReviewsService {
	return &ReviewsService{reviews: map[string]domain.Review{}}
}

func (s *ReviewsService) Apply(r domain.Review) {
	s.mu.Lock()
	_, held := s.reviews[r.ID]
	if r.Waiting() {
		s.reviews[r.ID] = r
	} else {
		delete(s.reviews, r.ID)
	}
	listeners := slices.Clone(s.listeners)
	s.mu.Unlock()

	if !held && !r.Waiting() {
		return
	}
	for _, changed := range listeners {
		changed(r)
	}
}

func (s *ReviewsService) Watch(changed func(domain.Review)) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.listeners = append(s.listeners, changed)
}

func (s *ReviewsService) Reviews() []domain.Review {
	s.mu.Lock()
	defer s.mu.Unlock()
	out := make([]domain.Review, 0, len(s.reviews))
	for _, r := range s.reviews {
		out = append(out, r)
	}
	slices.SortFunc(out, func(a, b domain.Review) int { return b.At.Compare(a.At) })
	return out
}
