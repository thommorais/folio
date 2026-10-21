package ui

import (
	"context"
	"errors"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/dialog"

	"folio/desktop/internal/domain"
	"folio/desktop/internal/ports"
)

type Deps struct {
	Auth     ports.AuthUseCase
	Projects ports.ProjectUseCase
}

type App struct {
	fyne   fyne.App
	window fyne.Window
	deps   Deps
}

func New(fyneApp fyne.App, deps Deps) *App {
	window := fyneApp.NewWindow("folio")
	window.Resize(fyne.NewSize(960, 640))
	return &App{fyne: fyneApp, window: window, deps: deps}
}

func (a *App) Run() {
	if _, err := a.deps.Auth.Restore(context.Background()); err == nil {
		a.showProjects()
	} else {
		a.showLogin()
	}
	a.window.ShowAndRun()
}

func (a *App) showLogin() {
	a.window.SetContent(newLoginView(a))
}

func (a *App) showProjects() {
	a.window.SetContent(newProjectsView(a))
}

func (a *App) signOut() {
	if err := a.deps.Auth.SignOut(context.Background()); err != nil {
		a.showError(err)
		return
	}
	a.showLogin()
}

func (a *App) handle(err error) {
	if errors.Is(err, domain.ErrUnauthenticated) {
		_ = a.deps.Auth.SignOut(context.Background())
		a.showLogin()
		return
	}
	a.showError(err)
}

func (a *App) showError(err error) {
	dialog.ShowError(err, a.window)
}

func async[T any](work func() (T, error), done func(T, error)) {
	go func() {
		result, err := work()
		fyne.Do(func() { done(result, err) })
	}()
}
