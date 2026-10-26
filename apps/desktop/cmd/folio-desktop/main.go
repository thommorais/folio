package main

import (
	"log"

	"github.com/wailsapp/wails/v3/pkg/application"

	"folio/desktop"
	events "folio/verify-events"

	"folio/desktop/internal/adapters/bridge"
	"folio/desktop/internal/adapters/skills"
	"folio/desktop/internal/adapters/socket"
	"folio/desktop/internal/app"
	"folio/desktop/internal/config"
	"folio/desktop/internal/ports"
)

func main() {
	if dirs, err := config.LoadAgentDirs(); err != nil {
		log.Printf("agent skills: %v", err)
	} else if err := skills.Install(desktop.Skills(), dirs.Folio, dirs.Claude); err != nil {
		log.Printf("agent skills: %v", err)
	}

	var runs ports.RunsUseCase
	path, unavailable := events.SocketPath()
	if unavailable == nil {
		runs = app.NewRunsService(socket.New(path))
	}

	var folio *application.App
	checks := bridge.NewRuns(runs, unavailable, func(run bridge.Run) { folio.Event.Emit(bridge.RunChanged, run) })

	folio = application.New(application.Options{
		Name:     "folio",
		Icon:     desktop.Icon,
		Services: []application.Service{application.NewService(checks)},
		Assets:   application.AssetOptions{Handler: application.AssetFileServerFS(desktop.Frontend())},
		Mac:      application.MacOptions{ApplicationShouldTerminateAfterLastWindowClosed: true},
	})

	folio.Window.NewWithOptions(application.WebviewWindowOptions{
		Title:     "folio",
		Width:     1280,
		Height:    800,
		MinWidth:  720,
		MinHeight: 480,
		URL:       "/",
	})

	if err := folio.Run(); err != nil {
		log.Fatal(err)
	}
}
