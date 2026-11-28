package app

import (
	"context"
	"slices"
	"sync"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

const keptRuns = 50

type RunsService struct {
	feed  ports.RunFeed
	mu    sync.Mutex
	runs  map[string]*domain.VerifyRun
	order []string
}

var _ ports.RunsUseCase = (*RunsService)(nil)

func NewRunsService(feed ports.RunFeed) *RunsService {
	return &RunsService{feed: feed, runs: map[string]*domain.VerifyRun{}}
}

func (s *RunsService) Watch(ctx context.Context, changed func(domain.VerifyRun)) error {
	return s.feed.Listen(ctx, func(u domain.RunUpdate) {
		if run, ok := s.apply(u); ok {
			changed(run)
		}
	})
}

func (s *RunsService) apply(u domain.RunUpdate) (domain.VerifyRun, bool) {
	s.mu.Lock()
	defer s.mu.Unlock()
	run, ok := s.runs[u.RunID]
	if !ok {
		if u.Kind != domain.RunStarted {
			return domain.VerifyRun{}, false
		}
		run = &domain.VerifyRun{}
		s.runs[u.RunID] = run
		s.order = append([]string{u.RunID}, s.order...)
		if len(s.order) > keptRuns {
			for _, id := range s.order[keptRuns:] {
				delete(s.runs, id)
			}
			s.order = s.order[:keptRuns]
		}
	}
	run.Apply(u)
	return clone(*run), true
}

func (s *RunsService) Runs() []domain.VerifyRun {
	s.mu.Lock()
	defer s.mu.Unlock()
	out := make([]domain.VerifyRun, len(s.order))
	for i, id := range s.order {
		out[i] = clone(*s.runs[id])
	}
	return out
}

func (s *RunsService) Run(id string) (domain.VerifyRun, bool) {
	s.mu.Lock()
	defer s.mu.Unlock()
	run, ok := s.runs[id]
	if !ok {
		return domain.VerifyRun{}, false
	}
	return clone(*run), true
}

func clone(r domain.VerifyRun) domain.VerifyRun {
	r.Checks = slices.Clone(r.Checks)
	r.Judgments = slices.Clone(r.Judgments)
	return r
}
