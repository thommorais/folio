package ui

import (
	"context"
	"errors"
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/dialog"
	"fyne.io/fyne/v2/theme"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/adapters/ui/windowchrome"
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
	Live       ports.LiveUseCase
	Runs       ports.RunsUseCase
}

type App struct {
	fyne            fyne.App
	window          fyne.Window
	deps            Deps
	session         domain.Session
	shell           *kit.Shell
	stop            func()
	spawn           func(func())
	visit           int
	route           route
	tickets         map[string]*ticketsState
	contentFilters  map[string]*domain.ContentFilter
	knowledgeTerm   string
	knowledgeReturn route
	searchModal     *kit.Modal
	noticeTimer     *time.Timer
	inputTimer      *time.Timer
	inputRevision   int
	noticeRevision  int
	activeSheet     *kit.Sheet
	inflight        map[int]int
	settled         map[int]func()
	stopLive        func()
	runsErr         error
	notifiedRuns    map[string]bool
	liveTimer       *time.Timer
}

const themePreference = "theme"

func New(fyneApp fyne.App, deps Deps) *App {
	a := &App{fyne: fyneApp, deps: deps, spawn: func(f func()) { go f() }}
	fyneApp.Settings().SetTheme(kit.NewTheme(a.mode()))
	a.window = fyneApp.NewWindow("folio")
	a.window.SetPadded(false)
	a.window.Resize(fyne.NewSize(1200, 800))
	fyneApp.Lifecycle().SetOnStarted(a.syncWindowTheme)
	fyneApp.Settings().AddListener(func(fyne.Settings) { a.syncWindowTheme() })
	return a
}

func (a *App) syncWindowTheme() {
	settings := a.fyne.Settings()
	variant := settings.ThemeVariant()
	switch a.mode() {
	case kit.ModeLight:
		variant = theme.VariantLight
	case kit.ModeDark:
		variant = theme.VariantDark
	}
	windowchrome.Apply(a.window, variant == theme.VariantDark, settings.Theme().Color(theme.ColorNameBackground, variant))
}

func (a *App) Run() {
	ctx, cancel := context.WithCancel(context.Background())
	runsStopped := a.watchRuns(ctx)
	defer func() {
		cancel()
		select {
		case <-runsStopped:
		case <-time.After(time.Second):
		}
	}()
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
	a.endLive()
	a.leave()
	if a.noticeTimer != nil {
		a.noticeTimer.Stop()
	}
	a.visit++
	a.shell = nil
	a.window.SetContent(newLoginView(a))
}

func (a *App) signIn(session domain.Session) {
	a.forgetCache()
	a.session = session
	a.knowledgeReturn = route{}
	a.shell = newShell(a)
	a.window.SetContent(a.shell)
	a.navigate(route{})
	a.startLive()
}

func (a *App) navigate(r route) {
	if r.section == "knowledge" && a.route.section != "knowledge" {
		a.knowledgeReturn = a.route
	}
	a.leave()
	a.window.Canvas().Unfocus()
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
	a.cancelInput()
	if a.searchModal != nil {
		a.searchModal.Hide()
	}
	if a.activeSheet != nil {
		a.activeSheet.Hide()
		a.activeSheet = nil
	}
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
	a.forgetCache()
	a.showLogin()
}

func (a *App) forgetCache() {
	a.deps.Directory.Forget()
	a.deps.Projects.Forget()
	a.deps.Content.Forget()
	if a.deps.Records != nil {
		a.deps.Records.Forget()
	}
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

func (a *App) notify(message string) {
	if a.shell == nil {
		return
	}
	if a.noticeTimer != nil {
		a.noticeTimer.Stop()
	}
	a.noticeRevision++
	revision := a.noticeRevision
	shell := a.shell
	shell.ShowMessage(message)
	a.noticeTimer = time.AfterFunc(4*time.Second, func() {
		fyne.Do(func() {
			if a.shell == shell && a.noticeRevision == revision {
				shell.HideMessage()
			}
		})
	})
}

func (a *App) debounceInput(visit int, run func()) {
	a.cancelInput()
	revision := a.inputRevision
	a.inputTimer = time.AfterFunc(200*time.Millisecond, func() {
		fyne.Do(func() {
			if a.current(visit) && a.inputRevision == revision {
				run()
			}
		})
	})
}

func (a *App) cancelInput() {
	a.inputRevision++
	if a.inputTimer != nil {
		a.inputTimer.Stop()
		a.inputTimer = nil
	}
}

func async[T any](a *App, work func() (T, error), done func(T, error)) {
	visit := a.visit
	if a.inflight == nil {
		a.inflight = map[int]int{}
	}
	a.inflight[visit]++
	a.spawn(func() {
		result, err := work()
		fyne.Do(func() {
			done(result, err)
			if a.current(visit) {
				a.shell.RefreshContent()
			}
			a.settle(visit)
		})
	})
}

func (a *App) settle(visit int) {
	if a.inflight[visit]--; a.inflight[visit] > 0 {
		return
	}
	delete(a.inflight, visit)
	if settled, ok := a.settled[visit]; ok {
		delete(a.settled, visit)
		settled()
	}
}

func (a *App) whenSettled(visit int, settled func()) {
	if a.inflight[visit] == 0 {
		settled()
		return
	}
	if a.settled == nil {
		a.settled = map[int]func(){}
	}
	a.settled[visit] = settled
}

const liveDelay = 500 * time.Millisecond

func (a *App) startLive() {
	a.endLive()
	if a.deps.Live == nil {
		return
	}
	ctx, cancel := context.WithCancel(context.Background())
	a.stopLive = cancel
	go a.deps.Live.Watch(ctx, func(domain.Change) { fyne.Do(a.scheduleRefresh) })
}

func (a *App) endLive() {
	if a.stopLive != nil {
		a.stopLive()
		a.stopLive = nil
	}
	if a.liveTimer != nil {
		a.liveTimer.Stop()
		a.liveTimer = nil
	}
}

func (a *App) scheduleRefresh() {
	if a.stopLive == nil {
		return
	}
	if a.liveTimer != nil {
		a.liveTimer.Stop()
	}
	a.liveTimer = time.AfterFunc(liveDelay, func() {
		fyne.Do(func() {
			if !a.refresh() {
				a.scheduleRefresh()
			}
		})
	})
}

func (a *App) refresh() bool {
	if a.shell == nil || a.route.section == "interview" {
		return true
	}
	canvas := a.window.Canvas()
	if canvas.Overlays().Top() != nil || canvas.Focused() != nil {
		return false
	}
	a.leave()
	a.visit++
	visit := a.visit
	content, stop := a.route.page(a)
	a.stop = stop
	a.whenSettled(visit, func() {
		if a.current(visit) {
			a.shell.Keep(content)
		}
	})
	return true
}
