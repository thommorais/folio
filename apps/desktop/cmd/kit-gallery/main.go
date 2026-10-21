package main

import (
	"fyne.io/fyne/v2"
	fyneapp "fyne.io/fyne/v2/app"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/adapters/ui/kit/gallery"
	"folio/desktop/internal/config"
)

func main() {
	a := fyneapp.NewWithID(config.AppID + ".gallery")
	a.Settings().SetTheme(kit.NewTheme(kit.ModeSystem))
	w := a.NewWindow("folio kit")
	w.SetPadded(false)
	w.Resize(fyne.NewSize(1280, 860))
	w.SetContent(gallery.New(a, w))
	w.ShowAndRun()
}
