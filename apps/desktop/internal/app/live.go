package app

import (
	"context"
	"time"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type LiveService struct {
	feed      ports.ChangeFeed
	listeners listeners
	pause     func(ctx context.Context, d time.Duration) bool
}

var _ ports.LiveUseCase = (*LiveService)(nil)

func NewLiveService(feed ports.ChangeFeed, listeners ...ChangeListener) *LiveService {
	return &LiveService{feed: feed, listeners: listeners, pause: sleep}
}

func (s *LiveService) Watch(ctx context.Context, changed func(domain.Change)) {
	attempt := 0
	connected := false
	for {
		_ = s.feed.Watch(ctx, domain.Topics, func() {
			attempt = 0
			if connected {
				resync := domain.Change{Topic: domain.TopicAll}
				s.listeners.notify(resync)
				changed(resync)
			}
			connected = true
		}, func(change domain.Change) {
			s.listeners.notify(change)
			changed(change)
		})
		if ctx.Err() != nil || !s.pause(ctx, backoff(attempt)) {
			return
		}
		attempt++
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
