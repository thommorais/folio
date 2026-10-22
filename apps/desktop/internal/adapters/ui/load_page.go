package ui

import (
	"errors"

	"fyne.io/fyne/v2"

	"folio/desktop/internal/domain"
)

func loadPage[T any](a *App, body *fyne.Container, r route, load func() (T, error), render func(T), notFound func() fyne.CanvasObject) {
	visit := a.visit
	async(a, load, func(data T, err error) {
		if !a.current(visit) {
			return
		}
		if notFound != nil && errors.Is(err, domain.ErrNotFound) {
			body.Add(notFound())
			return
		}
		if err != nil {
			body.Add(failure(a, r, err))
			return
		}
		render(data)
	})
}
