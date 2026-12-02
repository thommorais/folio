package main

import (
	"log"
	"os"
	"path/filepath"

	"github.com/wailsapp/wails/v3/pkg/application"
	"github.com/wailsapp/wails/v3/pkg/services/dock"
	"github.com/wailsapp/wails/v3/pkg/services/kvstore"

	"folio/desktop"
	events "folio/verify-events"

	"folio/desktop/internal/adapters/assets"
	"folio/desktop/internal/adapters/bridge"
	"folio/desktop/internal/adapters/socket"
	"folio/desktop/internal/app"
	"folio/desktop/internal/ports"
)

func stateStore() *kvstore.KVStoreService {
	dir, err := events.ConfigDir()
	if err == nil {
		err = os.MkdirAll(dir, 0o700)
	}
	if err != nil {
		log.Printf("read state kept in memory reason=%q", err)
		return kvstore.New()
	}
	return kvstore.NewWithConfig(&kvstore.Config{Filename: filepath.Join(dir, "state.json"), AutoSave: true})
}

func main() {
	var runs ports.RunsUseCase
	reviews := app.NewReviewsService()
	path, unavailable := events.SocketPath()
	if unavailable == nil {
		runs = app.NewRunsService(socket.New(path).WithReviews(reviews.Apply))
	}

	frontend := desktop.Frontend()
	handler := application.AssetFileServerFS(frontend)
	if os.Getenv("FRONTEND_DEVSERVER_URL") == "" {
		handler = assets.SPA(frontend, handler)
	}
	var folio *application.App
	checks := bridge.NewRuns(runs, unavailable, func(run bridge.Run) { folio.Event.Emit(bridge.RunChanged, run) })
	decisions := bridge.NewReviews(reviews, func(review bridge.Review) { folio.Event.Emit(bridge.ReviewChanged, review) })

	folio = application.New(application.Options{
		Name: "folio",
		Icon: desktop.Icon,
		Services: []application.Service{
			application.NewService(checks),
			application.NewService(decisions),
			application.NewService(stateStore()),
			application.NewService(dock.New()),
		},
		Assets: application.AssetOptions{Handler: handler},
		Mac:    application.MacOptions{ApplicationShouldTerminateAfterLastWindowClosed: true},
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
