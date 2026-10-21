package ui

import (
	"context"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/domain"
)

func newProjectsView(a *App) fyne.CanvasObject {
	var projects []domain.Project

	list := widget.NewList(
		func() int { return len(projects) },
		func() fyne.CanvasObject {
			return container.NewVBox(
				widget.NewLabelWithStyle("", fyne.TextAlignLeading, fyne.TextStyle{Bold: true}),
				widget.NewLabel(""),
			)
		},
		func(id widget.ListItemID, item fyne.CanvasObject) {
			p := projects[id]
			labels := item.(*fyne.Container).Objects
			labels[0].(*widget.Label).SetText(p.Name)
			labels[1].(*widget.Label).SetText(p.Ref)
		},
	)

	archived := widget.NewCheck("Archived", nil)
	status := widget.NewLabel("")

	load := func() {
		status.SetText("Loading…")
		async(func() ([]domain.Project, error) {
			return a.deps.Projects.List(context.Background(), archived.Checked)
		}, func(result []domain.Project, err error) {
			status.SetText("")
			if err != nil {
				a.handle(err)
				return
			}
			projects = result
			list.Refresh()
		})
	}
	archived.OnChanged = func(bool) { load() }

	toolbar := widget.NewToolbar(
		widget.NewToolbarAction(theme.ViewRefreshIcon(), load),
		widget.NewToolbarSpacer(),
		widget.NewToolbarAction(theme.LogoutIcon(), a.signOut),
	)
	header := container.NewBorder(nil, nil, widget.NewLabelWithStyle("Projects", fyne.TextAlignLeading, fyne.TextStyle{Bold: true}), toolbar, container.NewHBox(archived, status))

	load()
	return container.NewBorder(header, nil, nil, nil, list)
}
