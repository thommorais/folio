package ui

import (
	"context"
	"errors"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

func loginMessage(err error) string {
	switch {
	case errors.Is(err, domain.ErrInvalidInput):
		return "Enter your email and password."
	case errors.Is(err, domain.ErrUnauthenticated):
		return "Wrong email or password."
	case errors.Is(err, domain.ErrUnreachable):
		return "Cannot reach the server."
	}
	return err.Error()
}

func newLoginView(a *App) fyne.CanvasObject {
	email := kit.NewInput("Enter email address")
	password := kit.NewPasswordInput("Enter password")
	emailField := newRequiredInput(email, "Enter your email address.")
	passwordField := newRequiredInput(password, "Enter your password.")
	email.OnChanged = func(string) { emailField.refresh() }
	password.OnChanged = func(string) { passwordField.refresh() }

	failure := kit.NewText("", kit.TextBody)
	failure.Color = kit.ColorDestructive
	failure.Hide()

	submit := kit.NewButton("Sign in", nil)
	submit.LoadingText = "Signing in…"
	submit.Sizing = kit.ButtonLarge
	busy := false
	submit.OnTapped = func() {
		if busy {
			return
		}
		failure.Hide()
		emailValid := emailField.validate(a.window.Canvas())
		passwordValid := passwordField.validate(a.window.Canvas())
		if !emailValid || !passwordValid {
			if !emailValid {
				a.window.Canvas().Focus(email)
			}
			return
		}
		busy = true
		submit.Disable()
		submit.SetLoading(true)
		email.Disable()
		password.Disable()
		async(a, func() (domain.Session, error) {
			return a.deps.Auth.SignIn(context.Background(), strings.TrimSpace(email.Text), password.Text)
		}, func(session domain.Session, err error) {
			busy = false
			submit.Enable()
			submit.SetLoading(false)
			email.Enable()
			password.Enable()
			if err != nil {
				failure.SetText(loginMessage(err))
				failure.Show()
				return
			}
			a.signIn(session)
		})
	}
	email.OnSubmitted = func(string) { a.window.Canvas().Focus(password) }
	password.OnSubmitted = func(string) { submit.OnTapped() }

	heading := kit.NewText("Welcome", kit.TextHeading)
	heading.Alignment = fyne.TextAlignCenter
	subtitle := kit.NewText("Sign in to your account", kit.TextDim)
	subtitle.Alignment = fyne.TextAlignCenter

	fields := kit.Column(kit.SpaceMedium, formField("Email", emailField.content, ""), formField("Password", passwordField.content, ""), submit, failure)
	if a.deps.Records != nil {
		fields.Add(kit.NewButton("Open shared link", a.openSharedLink))
	}
	form := kit.Fixed(360, 0, kit.Column(kit.SpaceXLarge,
		kit.Column(kit.SpaceSmall, heading, subtitle),
		fields,
	))

	quote := kit.NewText("“Not all those who wander are lost.”", kit.TextHeading)
	art := kit.NewSurface(kit.ColorCard, kit.Inset(kit.Uniform(48), kit.Column(0,
		kit.NewText("folio", kit.TextBrand),
		kit.Spacer(),
		quote,
	)))
	art.Stroke = kit.ColorBorder

	return container.NewGridWithColumns(2, art, container.NewCenter(form))
}
