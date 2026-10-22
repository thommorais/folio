package ui

import (
	"context"
	"fmt"
	"testing"
	"time"

	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/domain"
)

type stubLive struct{ watching chan context.Context }

func (s stubLive) Watch(ctx context.Context, _ func(domain.Change)) {
	s.watching <- ctx
	<-ctx.Done()
}

func TestSessionStartsAndStopsTheLiveWatch(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{web}}, nil)
	live := stubLive{watching: make(chan context.Context, 1)}
	app.deps.Live = live

	app.signIn(domain.Session{Name: "Sample User"})
	ctx := <-live.watching
	app.signOut()

	<-ctx.Done()
}

func tallTickets() *stubContent {
	content := &stubContent{}
	for i := range 60 {
		content.live = append(content.live, domain.Issue{ID: fmt.Sprint("i", i), Slug: fmt.Sprint("t", i), Title: fmt.Sprint("Ticket ", i), Status: domain.StatusPending})
	}
	return content
}

func ticketsRoute() route {
	r := deskRoute
	r.section = sectionTickets
	return r
}

func TestRefreshReloadsThePageAndKeepsTheScroll(t *testing.T) {
	content := tallTickets()
	app := projectApp(t, content)
	app.navigate(ticketsRoute())
	app.shell.ScrollTo(300)
	loads := len(content.asked)

	if !app.refresh() {
		t.Fatal("refresh was deferred")
	}
	if len(content.asked) != loads+1 {
		t.Fatalf("issue loads %d, want %d", len(content.asked), loads+1)
	}
	if got := app.shell.Offset(); got != 300 {
		t.Fatalf("offset %v, want 300", got)
	}
}

func TestRefreshWaitsWhileAnOverlayIsOpen(t *testing.T) {
	content := tallTickets()
	app := projectApp(t, content)
	app.navigate(ticketsRoute())
	app.window.Canvas().Overlays().Add(widget.NewLabel("menu"))
	loads := len(content.asked)

	if app.refresh() || len(content.asked) != loads {
		t.Fatalf("refresh ran with an overlay open")
	}
}

func TestRefreshWaitsWhileAnInputHasFocus(t *testing.T) {
	content := tallTickets()
	app := projectApp(t, content)
	app.navigate(ticketsRoute())
	entry := widget.NewEntry()
	app.shell.SetFooter(entry)
	app.window.Canvas().Focus(entry)
	loads := len(content.asked)

	if app.refresh() || len(content.asked) != loads {
		t.Fatalf("refresh ran while typing")
	}
}

func TestRefreshLeavesTheInterviewAlone(t *testing.T) {
	app := projectApp(t, tallTickets())
	app.route = route{client: "acme", domain: "web", project: "desk", section: "interview", ticket: "t1"}
	visit := app.visit

	if !app.refresh() || app.visit != visit {
		t.Fatalf("interview was refreshed")
	}
}

type blockingRuns struct{ stopped chan struct{} }

func (b blockingRuns) Watch(ctx context.Context, _ func(domain.VerifyRun)) error {
	<-ctx.Done()
	close(b.stopped)
	return nil
}
func (blockingRuns) Runs() []domain.VerifyRun            { return nil }
func (blockingRuns) Run(string) (domain.VerifyRun, bool) { return domain.VerifyRun{}, false }

func TestRunsWatchStopsWhenTheAppStops(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{}, nil)
	runs := blockingRuns{stopped: make(chan struct{})}
	app.deps.Runs = runs
	ctx, cancel := context.WithCancel(context.Background())

	done := app.watchRuns(ctx)
	cancel()
	select {
	case <-done:
	case <-time.After(2 * time.Second):
		t.Fatal("watchRuns did not report that it stopped")
	}
	select {
	case <-runs.stopped:
	default:
		t.Fatal("the runs watch was still running")
	}
}

func TestRunsWatchWithoutRunsIsAlreadyStopped(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{}, nil)
	select {
	case <-app.watchRuns(context.Background()):
	default:
		t.Fatal("watchRuns without runs did not report stopped")
	}
}
