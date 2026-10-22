package ui

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/test"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type stubAuth struct{ signedOut bool }

func (s *stubAuth) Restore(context.Context) (domain.Session, error) { return domain.Session{}, nil }
func (s *stubAuth) SignIn(context.Context, string, string) (domain.Session, error) {
	return domain.Session{}, nil
}
func (s *stubAuth) SignOut(context.Context) error {
	s.signedOut = true
	return nil
}

type stubProjects struct {
	byDomain map[string][]domain.Project
	forgets  *int
}

func (s stubProjects) Forget() {
	if s.forgets != nil {
		*s.forgets++
	}
}

func (s stubProjects) List(context.Context, bool) ([]domain.Project, error) { return nil, nil }
func (s stubProjects) InDomain(_ context.Context, id string) ([]domain.Project, error) {
	return s.byDomain[id], nil
}

type stubDirectory struct {
	clients []domain.Client
	domains []domain.Domain
	err     error
	forgets *int
}

func (s stubDirectory) Forget() {
	if s.forgets != nil {
		*s.forgets++
	}
}

func (s stubDirectory) Clients(context.Context) ([]domain.Client, error) { return s.clients, s.err }
func (s stubDirectory) Domains(context.Context) ([]domain.Domain, error) { return s.domains, s.err }

var (
	acme   = domain.Client{ID: "c1", Slug: "acme", Name: "Acme Client"}
	solo   = domain.Client{ID: "c2", Slug: "solo", Name: "Solo Client"}
	web    = domain.Domain{ID: "d1", ClientID: "c1", Slug: "web", Name: "Web Domain"}
	ops    = domain.Domain{ID: "d2", ClientID: "c1", Slug: "ops", Name: "Ops Domain"}
	single = domain.Domain{ID: "d3", ClientID: "c2", Slug: "main", Name: "Main Domain"}
)

func newTestApp(t *testing.T, dir stubDirectory, projects map[string][]domain.Project) (*App, *stubAuth) {
	t.Helper()
	a := test.NewTempApp(t)
	a.Settings().SetTheme(kit.NewTheme(kit.ModeLight))
	w := test.NewTempWindow(t, nil)
	w.Resize(fyne.NewSize(1200, 800))
	auth := &stubAuth{}
	app := &App{fyne: a, window: w, spawn: func(f func()) { f() }, deps: Deps{Auth: auth, Projects: stubProjects{byDomain: projects}, Directory: dir, Content: &stubContent{}}}
	app.session = domain.Session{Name: "Sample User", Email: "user@test.com"}
	app.shell = newShell(app)
	w.SetContent(app.shell)
	return app, auth
}

func strs(o fyne.CanvasObject) []string {
	var out []string
	switch v := o.(type) {
	case *kit.Text:
		out = append(out, v.Text)
	case *kit.WrappedText:
		out = append(out, v.Text)
	case interface{ String() string }:
		out = append(out, v.String())
	case *kit.Link:
		out = append(out, v.Text)
	case *kit.CommandChip:
		out = append(out, v.Command)
	case *kit.Badge:
		out = append(out, v.Text)
	}
	switch v := o.(type) {
	case *fyne.Container:
		for _, c := range v.Objects {
			out = append(out, strs(c)...)
		}
	case fyne.Widget:
		for _, c := range test.WidgetRenderer(v).Objects() {
			out = append(out, strs(c)...)
		}
	}
	return out
}

func waitFor(t *testing.T, app *App, want string) {
	t.Helper()
	deadline := time.Now().Add(2 * time.Second)
	for time.Now().Before(deadline) {
		if strings.Contains(strings.Join(strs(app.window.Content()), "\n"), want) {
			return
		}
		time.Sleep(10 * time.Millisecond)
	}
	t.Fatalf("%q never appeared; saw %q", want, strs(app.window.Content()))
}

func find[T fyne.CanvasObject](o fyne.CanvasObject, match func(T) bool) (T, bool) {
	if v, ok := o.(T); ok && match(v) {
		return v, true
	}
	var children []fyne.CanvasObject
	switch v := o.(type) {
	case *fyne.Container:
		children = v.Objects
	case fyne.Widget:
		children = test.WidgetRenderer(v).Objects()
	}
	for _, c := range children {
		if found, ok := find(c, match); ok {
			return found, true
		}
	}
	var zero T
	return zero, false
}

func TestClientsPageListsClientsAndOpensOne(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme, solo}, domains: []domain.Domain{web, ops, single}}, nil)
	app.navigate(route{})
	waitFor(t, app, "acme · 2 domains")
	waitFor(t, app, "solo · 1 domain")

	card, ok := find(app.window.Content(), func(c *kit.Card) bool {
		return strings.Contains(strings.Join(strs(c), " "), "Acme Client")
	})
	if !ok {
		t.Fatal("acme card not found")
	}
	test.Tap(card)
	waitFor(t, app, "web · 0 members")
	waitFor(t, app, "ACME CLIENT")
}

func TestClientWithOneDomainOpensIt(t *testing.T) {
	projects := map[string][]domain.Project{"d3": {{Name: "Lone Project", Slug: "lone", DomainID: "d3"}}}
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{solo}, domains: []domain.Domain{single}}, projects)
	app.navigate(route{client: "solo"})
	waitFor(t, app, "LONE")
	waitFor(t, app, "MAIN DOMAIN")
	if app.route.client != "solo" || app.route.domain != "main" || app.route.project != "lone" {
		t.Fatalf("redirect route = %+v", app.route)
	}
}

func TestDomainPageShowsRosterProjectsAndArchived(t *testing.T) {
	members := web
	members.Members = []domain.Member{{Name: "Viewer Person", Role: domain.RoleViewer}, {Name: "Owner Person", Role: domain.RoleOwner}}
	projects := map[string][]domain.Project{"d1": {{Name: "Old Project", Slug: "old", Archived: true}, {Name: "Current Project", Slug: "current"}}}
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{members, ops}}, projects)
	app.navigate(route{client: "acme", domain: "web"})
	waitFor(t, app, "Old Project")
	waitFor(t, app, "Archived")

	seen := strings.Join(strs(app.window.Content()), "\n")
	if strings.Index(seen, "Owner Person") > strings.Index(seen, "Viewer Person") {
		t.Fatalf("roster not ordered by role: %q", seen)
	}
}

func TestEmptyDomainOffersCreateCommand(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{web, ops}}, nil)
	app.navigate(route{client: "acme", domain: "ops"})
	waitFor(t, app, `folio project create "<name>" --domain acme/ops`)
}

func TestMissingRecordsReadAsDeleted(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{web}}, nil)
	app.navigate(route{client: "gone"})
	waitFor(t, app, "Back to clients")

	app.navigate(route{client: "acme", domain: "gone"})
	waitFor(t, app, "Back to acme")
}

func TestLoadErrorRetries(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{err: errors.New("boom")}, nil)
	app.navigate(route{client: "acme"})
	waitFor(t, app, "boom")

	app.deps.Directory = stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{web, ops}}
	retry, ok := find(app.window.Content(), func(b *kit.Button) bool { return b.Text == "Retry" })
	if !ok {
		t.Fatal("retry button not found")
	}
	test.Tap(retry)
	waitFor(t, app, "Acme Client")
}

func TestExpiredSessionSignsOut(t *testing.T) {
	app, auth := newTestApp(t, stubDirectory{err: domain.ErrUnauthenticated}, nil)
	app.navigate(route{})
	waitFor(t, app, "Sign in to your account")
	if !auth.signedOut {
		t.Fatal("session not cleared")
	}
}

func TestUserMenuSignsOut(t *testing.T) {
	app, auth := newTestApp(t, stubDirectory{}, nil)
	test.Tap(app.shell.Trailing[0].(fyne.Tappable))

	var item *kit.MenuItem
	for _, o := range app.window.Canvas().Overlays().List() {
		if found, ok := find(o, func(m *kit.MenuItem) bool { return m.Text == "Sign out" }); ok {
			item = found
		}
	}
	if item == nil {
		t.Fatal("sign out item not in menu")
	}
	test.Tap(item)
	if !auth.signedOut {
		t.Fatal("not signed out")
	}
	if _, ok := app.window.Content().(*fyne.Container); !ok {
		t.Fatalf("content = %T, want login view", app.window.Content())
	}
}

func TestStaleLoadDoesNotRedirect(t *testing.T) {
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme, solo}, domains: []domain.Domain{web, ops, single}}, nil)
	var pending []func()
	app.spawn = func(f func()) { pending = append(pending, f) }

	app.navigate(route{client: "solo"})
	app.navigate(route{})
	for _, f := range pending {
		f()
	}

	waitFor(t, app, "acme · 2 domains")
	if strings.Contains(strings.Join(strs(app.window.Content()), "\n"), "MAIN DOMAIN") {
		t.Fatal("stale client load redirected to its only domain")
	}
}

func TestSessionChangesForgetCachedDirectory(t *testing.T) {
	var directoryForgets, projectForgets int
	app, _ := newTestApp(t, stubDirectory{clients: []domain.Client{acme}, domains: []domain.Domain{web}, forgets: &directoryForgets}, nil)
	app.deps.Projects = stubProjects{forgets: &projectForgets}
	content := &stubContent{}
	app.deps.Content = content
	var recordForgets int
	app.deps.Records = stubRecords{forgets: &recordForgets}

	app.signIn(domain.Session{Name: "Sample User"})
	if directoryForgets != 1 || projectForgets != 1 || content.forgets != 1 || recordForgets != 1 {
		t.Fatalf("after sign in forgets directory %d projects %d content %d records %d, want 1 each", directoryForgets, projectForgets, content.forgets, recordForgets)
	}
	app.signOut()
	if directoryForgets != 2 || projectForgets != 2 || content.forgets != 2 || recordForgets != 2 {
		t.Fatalf("after sign out forgets directory %d projects %d content %d records %d, want 2 each", directoryForgets, projectForgets, content.forgets, recordForgets)
	}
}
