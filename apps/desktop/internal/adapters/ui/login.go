package ui

import (
	"context"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/layout"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/domain"
)

func newLoginView(a *App) fyne.CanvasObject {
	email := widget.NewEntry()
	email.SetPlaceHolder("you@example.com")
	password := widget.NewPasswordEntry()

	form := widget.NewForm(
		widget.NewFormItem("Email", email),
		widget.NewFormItem("Password", password),
	)
	form.SubmitText = "Sign in"
	form.OnSubmit = func() {
		form.Disable()
		async(func() (domain.Session, error) {
			return a.deps.Auth.SignIn(context.Background(), email.Text, password.Text)
		}, func(_ domain.Session, err error) {
			form.Enable()
			if err != nil {
				a.showError(err)
				return
			}
			a.showProjects()
		})
	}
	password.OnSubmitted = func(string) { form.OnSubmit() }

	title := widget.NewLabelWithStyle("folio", fyne.TextAlignCenter, fyne.TextStyle{Bold: true})
	card := container.NewVBox(title, form)

	return container.NewCenter(container.New(layout.NewGridWrapLayout(fyne.NewSize(360, card.MinSize().Height)), card))
}
