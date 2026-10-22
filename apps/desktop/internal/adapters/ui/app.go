package ui

import (
	"context"
	"errors"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/dialog"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type Deps struct {
	Auth       ports.AuthUseCase
	Projects   ports.ProjectUseCase
	Directory  ports.DirectoryUseCase
	Content    ports.ContentUseCase
	Tickets    ports.TicketUseCase
	Records    ports.RecordUseCase
	Interviews ports.InterviewUseCase
}

type App struct {
	fyne           fyne.App
	window         fyne.Window
	deps           Deps
	session        domain.Session
	shell          *kit.Shell
	stop           func()
	spawn          func(func())
	visit          int
	route          route
	tickets        map[string]*ticketsState
	contentFilters map[string]*domain.ContentFilter
	knowledgeTerm  string
	searchSheet    *kit.Sheet
}

const themePreference = "theme"

func New(fyneApp fyne.App, deps Deps) *App {
	a := &App{fyne: fyneApp, deps: deps, spawn: func(f func()) { go f() }}
	fyneApp.Settings().SetTheme(kit.NewTheme(a.mode()))
	a.window = fyneApp.NewWindow("folio")
	a.window.SetPadded(false)
	a.window.Resize(fyne.NewSize(1200, 800))
	return a
}

func (a *App) Run() {
	if session, err := a.deps.Auth.Restore(context.Background()); err == nil {
		a.signIn(session)
	} else {
		a.showLogin()
	}
	a.window.ShowAndRun()
}

func (a *App) mode() kit.Mode {
	switch a.fyne.Preferences().String(themePreference) {
	case "light":
		return kit.ModeLight
	case "dark":
		return kit.ModeDark
	}
	return kit.ModeSystem
}

func (a *App) setMode(mode kit.Mode) {
	names := map[kit.Mode]string{kit.ModeLight: "light", kit.ModeDark: "dark", kit.ModeSystem: "system"}
	a.fyne.Preferences().SetString(themePreference, names[mode])
	a.fyne.Settings().SetTheme(kit.NewTheme(mode))
	if a.shell != nil {
		a.navigate(a.route)
	}
}

func (a *App) showLogin() {
	a.leave()
	a.visit++
	a.shell = nil
	a.window.SetContent(newLoginView(a))
}

func (a *App) signIn(session domain.Session) {
	a.session = session
	a.shell = newShell(a)
	a.window.SetContent(a.shell)
	a.navigate(route{})
}

func (a *App) navigate(r route) {
	a.leave()
	if a.shell != nil {
		a.shell.SetFooter(nil)
	}
	a.visit++
	a.route = r
	visit := a.visit
	content, stop := r.page(a)
	if a.shell == nil || visit != a.visit {
		if stop != nil {
			stop()
		}
		return
	}
	a.stop = stop
	a.shell.SetContent(content)
}

func (a *App) current(visit int) bool {
	return a.shell != nil && visit == a.visit
}

func (a *App) leave() {
	if a.stop != nil {
		a.stop()
		a.stop = nil
	}
}

func (a *App) signOut() {
	if err := a.deps.Auth.SignOut(context.Background()); err != nil {
		a.showError(err)
		return
	}
	a.session = domain.Session{}
	a.showLogin()
}

func (a *App) handle(err error) bool {
	if errors.Is(err, domain.ErrUnauthenticated) {
		a.signOut()
		return true
	}
	return false
}

func (a *App) showError(err error) {
	dialog.ShowError(err, a.window)
}

func async[T any](a *App, work func() (T, error), done func(T, error)) {
	a.spawn(func() {
		result, err := work()
		fyne.Do(func() { done(result, err) })
	})
}
