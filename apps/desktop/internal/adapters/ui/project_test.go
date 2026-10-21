package ui

import (
	"context"
	"strings"
	"testing"
	"time"

	"fyne.io/fyne/v2/test"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type stubContent struct {
	live     []domain.Issue
	archived []domain.Issue
	entries  map[domain.EntryKind][]domain.Entry
	asked    []bool
}

func (s *stubContent) Issues(_ context.Context, _ string, archived bool) ([]domain.Issue, error) {
	s.asked = append(s.asked, archived)
	if archived {
		return s.archived, nil
	}
	return s.live, nil
}

func (s *stubContent) Entries(_ context.Context, _ string, f domain.EntryFilter) ([]domain.Entry, error) {
	return s.entries[f.Kind], nil
}

func (s *stubContent) Plans(context.Context, string) ([]domain.Plan, error) { return nil, nil }

var deskRoute = route{client: "acme", domain: "web", project: "desk"}

func projectApp(t *testing.T, content *stubContent) *App {
	t.Helper()
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{web, ops}},
		map[string][]domain.Project{"d1": {{ID: "p1", Slug: "desk", Name: "Desk"}}})
	app.deps.Content = content
	return app
}

func seen(app *App) string { return strings.Join(strs(app.window.Content()), "\n") }

func TestWorkPageSummarisesTheProject(t *testing.T) {
	now := time.Now()
	content := &stubContent{
		live: []domain.Issue{
			{ID: "i1", Title: "Pick a strategy", Status: domain.StatusPending, Priority: domain.PriorityHigh, UpdatedAt: now},
			{ID: "i2", Title: "Closed work", Status: domain.StatusDone, Size: 3, UpdatedAt: now.Add(-time.Hour)},
			{ID: "i3", Title: "Building", Status: domain.StatusInProgress, Blocked: true, UpdatedAt: now},
		},
		entries: map[domain.EntryKind][]domain.Entry{
			domain.EntryLog: {{Kind: domain.EntryLog, IssueID: "i3", Body: "Shipped the **summary**.", CreatedAt: now}},
			domain.EntryHandoff: {
				{IssueID: "i3", Body: "Live handoff", CreatedAt: now},
				{IssueID: "i2", Body: "Stale handoff", CreatedAt: now},
			},
		},
	}
	app := projectApp(t, content)
	app.navigate(deskRoute)
	waitFor(t, app, "Done, last 30 days")

	for _, want := range []string{"3 points", "1 blocked", "Tickets done per week", "Tickets by status", "NEEDS YOUR INPUT", "Pick a strategy", "LAST LOG", "Building", "HANDOFFS"} {
		if !strings.Contains(seen(app), want) {
			t.Errorf("missing %q", want)
		}
	}

	copyButton, ok := find(app.window.Content(), func(b *kit.Button) bool { return b.Text == "Copy resume" })
	if !ok {
		t.Fatal("no copy resume button")
	}
	test.Tap(copyButton)
	if got := app.fyne.Clipboard().Content(); got != "folio resume i3" {
		t.Fatalf("clipboard = %q", got)
	}
	buttons := 0
	find(app.window.Content(), func(b *kit.Button) bool {
		if b.Text == "Copy resume" || b.Text == "Copied" {
			buttons++
		}
		return false
	})
	if buttons != 1 {
		t.Fatalf("handoff rows = %d, want only the live one", buttons)
	}
}

func ticketsApp(t *testing.T) (*App, *stubContent) {
	now := time.Now()
	content := &stubContent{
		live: []domain.Issue{
			{ID: "p", Slug: "p", Title: "Parent ticket", Status: domain.StatusOpen, CreatedAt: now},
			{ID: "c", Slug: "c", ParentID: "p", Title: "Child ticket", Status: domain.StatusOpen, CreatedAt: now.Add(-time.Minute)},
			{ID: "d", Slug: "d", Title: "Finished ticket", Status: domain.StatusDone, CreatedAt: now.Add(-2 * time.Minute)},
		},
		archived: []domain.Issue{{ID: "a", Slug: "a", Title: "Archived ticket", Status: domain.StatusOpen, Archived: true}},
	}
	app := projectApp(t, content)
	r := deskRoute
	r.section = sectionTickets
	app.navigate(r)
	waitFor(t, app, "Parent ticket")
	return app, content
}

func TestTicketsHideClosedByDefault(t *testing.T) {
	app, _ := ticketsApp(t)
	if strings.Contains(seen(app), "Finished ticket") || strings.Contains(seen(app), "Child ticket") {
		t.Fatalf("default view shows closed or nested tickets: %q", seen(app))
	}
	chip, ok := find(app.window.Content(), func(c *kit.Chip) bool { return c.Label == "Hiding done, cancelled" })
	if !ok {
		t.Fatal("hiding chip missing")
	}
	test.Tap(chip)
	waitFor(t, app, "Finished ticket")
}

func TestTicketsExpandChildren(t *testing.T) {
	app, _ := ticketsApp(t)
	toggle, ok := find(app.window.Content(), func(*expander) bool { return true })
	if !ok {
		t.Fatal("no expander on the parent")
	}
	test.Tap(toggle)
	waitFor(t, app, "Child ticket")
}

func TestTicketsSearchShowsMatchesUnderTheirParent(t *testing.T) {
	app, _ := ticketsApp(t)
	search, _ := find(app.window.Content(), func(*kit.SearchInput) bool { return true })
	search.Entry.SetText("child")
	search.Entry.OnSubmitted("child")

	waitFor(t, app, "Child ticket")
	text := seen(app)
	if !strings.Contains(text, "Parent ticket") || strings.Index(text, "Parent ticket") > strings.Index(text, "Child ticket") {
		t.Fatalf("context parent not placed above the match: %q", text)
	}

	search, _ = find(app.window.Content(), func(*kit.SearchInput) bool { return true })
	search.Entry.SetText("nothing like this")
	search.Entry.OnSubmitted("nothing like this")
	waitFor(t, app, "No tickets match.")
}

func TestTicketsSortMenu(t *testing.T) {
	app, _ := ticketsApp(t)
	sortButton, _ := find(app.window.Content(), func(b *kit.Button) bool { return b.Text == defaultSortLabel })
	test.Tap(sortButton)
	title, ok := find(app.window.Canvas().Overlays().Top(), func(m *kit.MenuItem) bool { return m.Text == "Title" })
	if !ok {
		t.Fatal("title sort missing")
	}
	test.Tap(title)
	if _, ok := find(app.window.Content(), func(b *kit.Button) bool { return b.Text == "Title ↑" }); !ok {
		t.Fatalf("sort button not updated: %q", seen(app))
	}
}

func TestTicketsArchivedRefetches(t *testing.T) {
	app, content := ticketsApp(t)
	filter, _ := find(app.window.Content(), func(l *kit.Link) bool { return l.Icon == kit.IconListFilter })
	test.Tap(filter)
	archived, ok := find(app.window.Canvas().Overlays().Top(), func(m *kit.MenuItem) bool { return m.Text == "Archived" })
	if !ok {
		t.Fatal("archived item missing")
	}
	test.Tap(archived)
	waitFor(t, app, "Archived ticket")
	if len(content.asked) != 2 || !content.asked[1] {
		t.Fatalf("issue fetches = %v, want a second archived fetch", content.asked)
	}
}

func TestTicketsEmptyProjectOffersCommand(t *testing.T) {
	app := projectApp(t, &stubContent{})
	r := deskRoute
	r.section = sectionTickets
	app.navigate(r)
	waitFor(t, app, `folio ticket create "<title>" -p desk`)
}
