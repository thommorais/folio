package ui

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/theme"

	"folio/desktop/internal/adapters/ui/kit"
)

func newShell(a *App) *kit.Shell {
	avatar := kit.NewAvatar(kit.Initials(a.session.Name, a.session.Email))
	var menu *kit.Menu
	avatar.OnTapped = func() {
		menu = kit.ShowMenu(a.window.Canvas(), avatar, 240, userMenu(a, func() { menu.Hide() })...)
	}
	return kit.NewShell(nil, []fyne.CanvasObject{avatar})
}

func userMenu(a *App, close func()) []fyne.CanvasObject {
	name := a.session.Name
	if name == "" {
		name = a.session.Email
	}
	title := kit.NewTruncatedText(name, kit.TextSmall)
	title.Color = theme.ColorNameForeground
	themeLabel := kit.NewText("Theme", kit.TextSmall)
	themeLabel.Color = theme.ColorNameForeground
	email := kit.NewTruncatedText(a.session.Email, kit.TextCaption)

	themeRow := kit.LeadingRow(kit.SpaceSmall,
		themeLabel,
		kit.NewThemeSwitch(a.mode(), a.setMode),
	)
	signOut := kit.NewMenuItem("Sign out", func() {
		close()
		a.signOut()
	})

	return []fyne.CanvasObject{
		kit.Inset(kit.Symmetric(kit.SpaceSmall, 12), kit.Column(2, title, email)),
		kit.NewDivider(),
		kit.Inset(kit.Symmetric(6, 12), themeRow),
		kit.NewDivider(),
		signOut,
	}
}
