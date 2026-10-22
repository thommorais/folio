package ui

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"

	"folio/desktop/internal/adapters/ui/kit"
)

func newShell(a *App) *kit.Shell {
	avatar := kit.NewAvatar(kit.Initials(a.session.Name, a.session.Email))
	var menu *kit.Menu
	avatar.OnTapped = func() {
		menu = kit.ShowMenu(a.window.Canvas(), avatar, 240, userMenu(a, func() { menu.Hide() })...)
	}
	leading := []fyne.CanvasObject{}
	trailing := []fyne.CanvasObject{}
	if a.deps.Runs != nil {
		trailing = append(trailing, kit.NewLink("Checks", kit.TextBody, func() { a.navigate(route{section: sectionChecks}) }))
	}
	if a.deps.Records != nil {
		leading = append(leading, kit.Fixed(256, 0, kit.NewSearchTrigger("Find anything...", "⌘K", a.showSearch)))
		trailing = append(trailing, kit.NewLink("Knowledge", kit.TextBody, func() { a.navigate(route{section: "knowledge"}) }))
		a.window.Canvas().AddShortcut(&desktop.CustomShortcut{KeyName: fyne.KeyK, Modifier: fyne.KeyModifierSuper}, func(fyne.Shortcut) { a.showSearch() })
		a.window.Canvas().AddShortcut(&desktop.CustomShortcut{KeyName: fyne.KeyK, Modifier: fyne.KeyModifierControl}, func(fyne.Shortcut) { a.showSearch() })
	}
	trailing = append(trailing, avatar)
	return kit.NewShell(leading, trailing)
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
	reduceMotion := kit.NewMenuItem("Reduce motion", func() {
		preferences := a.fyne.Preferences()
		preferences.SetBool(kit.ReduceMotionPreference, !preferences.Bool(kit.ReduceMotionPreference))
		close()
	})
	reduceMotion.Trailing = "Off"
	if a.fyne.Preferences().Bool(kit.ReduceMotionPreference) {
		reduceMotion.Trailing = "On"
	}

	return []fyne.CanvasObject{
		kit.Inset(kit.Symmetric(kit.SpaceSmall, 12), kit.Column(2, title, email)),
		kit.NewDivider(),
		kit.Inset(kit.Symmetric(6, 12), themeRow),
		reduceMotion,
		kit.NewDivider(),
		signOut,
	}
}
