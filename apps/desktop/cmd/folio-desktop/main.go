package main

import (
	"log"

	fyneapp "fyne.io/fyne/v2/app"

	"folio/desktop"
	"folio/desktop/internal/adapters/remote"
	"folio/desktop/internal/adapters/storage"
	"folio/desktop/internal/adapters/ui"
	"folio/desktop/internal/app"
	"folio/desktop/internal/config"
)

func main() {
	cfg, err := config.Load()
	if err != nil {
		log.Fatal(err)
	}

	sessions := storage.NewSessionFile(cfg.SessionPath)
	client := remote.New(cfg.URL, sessions.Token)
	client.SetWebURL(cfg.WebURL)

	application := fyneapp.NewWithID(config.AppID)
	application.SetIcon(desktop.Icon)

	ui.New(application, ui.Deps{
		Auth:       app.NewAuthService(cfg.URL, client, sessions),
		Projects:   app.NewProjectService(client),
		Directory:  app.NewDirectoryService(client),
		Content:    app.NewContentService(client),
		Tickets:    app.NewTicketService(client),
		Records:    app.NewRecordService(client),
		Interviews: app.NewInterviewService(client),
	}).Run()
}
