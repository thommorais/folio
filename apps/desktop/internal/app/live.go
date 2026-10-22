package app

import (
	"context"
	"time"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type LiveService struct {
	feed      ports.ChangeFeed
	directory ports.DirectoryUseCase
	projects  ports.ProjectUseCase
	pause     func(ctx context.Context, d time.Duration) bool
}

var _ ports.LiveUseCase = (*LiveService)(nil)

func NewLiveService(feed ports.ChangeFeed, directory ports.DirectoryUseCase, projects ports.ProjectUseCase) *LiveService {
	return &LiveService{feed: feed, directory: directory, projects: projects, pause: sleep}
}

func (s *LiveService) Watch(ctx context.Context, changed func(domain.Change)) {
	attempt := 0
	connected := false
	for {
		_ = s.feed.Watch(ctx, domain.Topics, func() {
			attempt = 0
			if connected {
				s.forget(domain.TopicAll)
				changed(domain.Change{Topic: domain.TopicAll})
			}
			connected = true
		}, func(change domain.Change) {
			s.forget(change.Topic)
			changed(change)
		})
		if ctx.Err() != nil || !s.pause(ctx, backoff(attempt)) {
			return
		}
		attempt++
	}
}

func (s *LiveService) forget(topic domain.Topic) {
	switch topic {
	case domain.TopicClients, domain.TopicDomains:
		s.directory.Forget()
	case domain.TopicProjects:
		s.projects.Forget()
	case domain.TopicAll:
		s.directory.Forget()
		s.projects.Forget()
	}
}

func backoff(attempt int) time.Duration {
	return min(30*time.Second, time.Second<<min(attempt, 5))
}

func sleep(ctx context.Context, d time.Duration) bool {
	timer := time.NewTimer(d)
	defer timer.Stop()
	select {
	case <-ctx.Done():
		return false
	case <-timer.C:
		return true
	}
}
