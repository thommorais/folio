package app

import (
	"context"
	"errors"
	"slices"
	"testing"
	"time"

	"folio/desktop/internal/domain"
)

type countingDirectory struct{ calls int }

func (d *countingDirectory) Clients(context.Context) ([]domain.Client, error) {
	d.calls++
	return nil, nil
}
func (d *countingDirectory) Domains(context.Context) ([]domain.Domain, error) {
	d.calls++
	return nil, nil
}

type countingProjects struct{ calls int }

func (p *countingProjects) List(context.Context, bool) ([]domain.Project, error) {
	p.calls++
	return nil, nil
}

type session func(ready func(), changed func(domain.Change)) error

type scriptedFeed struct {
	sessions []session
	topics   []domain.Topic
	cancel   context.CancelFunc
}

func (f *scriptedFeed) Watch(_ context.Context, topics []domain.Topic, ready func(), changed func(domain.Change)) error {
	f.topics = topics
	if len(f.sessions) == 0 {
		f.cancel()
		return context.Canceled
	}
	next := f.sessions[0]
	f.sessions = f.sessions[1:]
	return next(ready, changed)
}

type liveFixture struct {
	live      *LiveService
	dirs      *DirectoryService
	projs     *ProjectService
	feed      *scriptedFeed
	directory *countingDirectory
	projects  *countingProjects
	pauses    []time.Duration
	changes   []domain.Change
}

func newLiveFixture(sessions ...session) *liveFixture {
	f := &liveFixture{feed: &scriptedFeed{sessions: sessions}, directory: &countingDirectory{}, projects: &countingProjects{}}
	f.dirs, f.projs = NewDirectoryService(f.directory), NewProjectService(f.projects)
	f.live = NewLiveService(f.feed, f.dirs, f.projs)
	f.live.pause = func(_ context.Context, d time.Duration) bool {
		f.pauses = append(f.pauses, d)
		return true
	}
	return f
}

func (f *liveFixture) run() {
	ctx, cancel := context.WithCancel(context.Background())
	f.feed.cancel = cancel
	f.live.Watch(ctx, func(c domain.Change) { f.changes = append(f.changes, c) })
}

func (f *liveFixture) warm() {
	ctx := context.Background()
	_, _ = f.dirs.Clients(ctx)
	_, _ = f.dirs.Domains(ctx)
	_, _ = f.projs.List(ctx, true)
}

func TestLiveWatchesEveryTopicAndForwardsChanges(t *testing.T) {
	f := newLiveFixture(func(ready func(), changed func(domain.Change)) error {
		ready()
		changed(domain.Change{Topic: domain.TopicIssues, ID: "i1"})
		return errors.New("stream closed")
	})
	f.run()

	if !slices.Equal(f.feed.topics, domain.Topics) {
		t.Fatalf("topics %v", f.feed.topics)
	}
	if !slices.Equal(f.changes, []domain.Change{{Topic: domain.TopicIssues, ID: "i1"}}) {
		t.Fatalf("changes %v", f.changes)
	}
}

func TestLiveForgetsTheCacheOfTheChangedTopic(t *testing.T) {
	var f *liveFixture
	f = newLiveFixture(func(ready func(), changed func(domain.Change)) error {
		ready()
		f.warm()
		changed(domain.Change{Topic: domain.TopicProjects})
		f.warm()
		changed(domain.Change{Topic: domain.TopicDomains})
		f.warm()
		changed(domain.Change{Topic: domain.TopicIssues})
		f.warm()
		return nil
	})
	f.run()

	if f.projects.calls != 2 || f.directory.calls != 4 {
		t.Fatalf("project loads %d directory loads %d, want 2 and 4", f.projects.calls, f.directory.calls)
	}
}

func TestLiveResyncsAfterReconnect(t *testing.T) {
	var f *liveFixture
	f = newLiveFixture(
		func(ready func(), _ func(domain.Change)) error {
			ready()
			f.warm()
			return errors.New("stream closed")
		},
		func(ready func(), _ func(domain.Change)) error {
			ready()
			f.warm()
			return errors.New("stream closed")
		},
	)
	f.run()

	if !slices.Equal(f.changes, []domain.Change{{Topic: domain.TopicAll}}) {
		t.Fatalf("changes %v, want one resync", f.changes)
	}
	if f.projects.calls != 2 || f.directory.calls != 4 {
		t.Fatalf("project loads %d directory loads %d, want caches forgotten on reconnect", f.projects.calls, f.directory.calls)
	}
}

func TestLiveBacksOffUntilConnected(t *testing.T) {
	fail := func(func(), func(domain.Change)) error { return errors.New("offline") }
	connect := func(ready func(), _ func(domain.Change)) error { ready(); return errors.New("stream closed") }
	f := newLiveFixture(fail, fail, fail, connect, fail)
	f.run()

	want := []time.Duration{time.Second, 2 * time.Second, 4 * time.Second, time.Second, 2 * time.Second}
	if !slices.Equal(f.pauses, want) {
		t.Fatalf("pauses %v, want %v", f.pauses, want)
	}
}

func TestLiveBackoffStopsGrowingAtThirtySeconds(t *testing.T) {
	if got := backoff(10); got != 30*time.Second {
		t.Fatalf("backoff(10) = %v", got)
	}
}

func TestLiveStopsWhenPauseIsCancelled(t *testing.T) {
	f := newLiveFixture(func(func(), func(domain.Change)) error { return errors.New("offline") })
	f.live.pause = func(context.Context, time.Duration) bool { return false }
	f.run()

	if len(f.feed.sessions) != 0 || len(f.changes) != 0 {
		t.Fatalf("sessions left %d changes %v", len(f.feed.sessions), f.changes)
	}
}
