package gallery

import (
	"fmt"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"

	"folio/desktop/internal/adapters/ui/kit"
)

func New(app fyne.App, window fyne.Window) fyne.CanvasObject {
	switcher := kit.NewThemeSwitch(kit.ModeSystem, func(mode kit.Mode) {
		app.Settings().SetTheme(kit.NewTheme(mode))
	})
	shell := kit.NewShell(
		[]fyne.CanvasObject{kit.NewSearchTrigger("Find anything...", "⌘K", nil)},
		[]fyne.CanvasObject{switcher, kit.NewAvatar("TM")},
	)
	shell.SetContent(kit.Column(48,
		section("Breadcrumbs", kit.NewBreadcrumbs(
			kit.Crumb{Icon: kit.IconHouse, Label: "Home", OnTapped: func() {}},
			kit.Crumb{Label: "Client", OnTapped: func() {}},
			kit.Crumb{Label: "Domain"},
		)),
		section("Typography", typography()),
		section("Links", kit.Row(kit.SpaceMedium, kit.NewLink("Plain link", kit.TextDim, func() {}), underlined())),
		section("Buttons", buttons()),
		section("Badges", badges()),
		section("Inputs", inputs()),
		section("Tabs", tabs()),
		section("Info cards", infoCards()),
		section("Empty state", kit.NewEmptyState("Nothing here yet.", "folio example create")),
		section("Load error", kit.NewLoadError("Something failed.", func() {})),
		section("Stat cards", stats()),
		section("Record cards", records()),
		section("Table", table()),
		section("Sheet", sheet(window)),
	))
	return shell
}

func underlined() fyne.CanvasObject {
	l := kit.NewLink("Underlined link", kit.TextDim, func() {})
	l.Underline = true
	return l
}

func infoCards() fyne.CanvasObject {
	return kit.Grid(2, kit.SpaceMedium,
		kit.NewInfoCard("Interactive card", "Description line.", "slug · meta", nil, func() {}),
		kit.NewInfoCard("Card with badge", "Description line.", "slug", kit.NewBadge("Archived", kit.BadgeMuted), nil),
	)
}

func section(title string, body fyne.CanvasObject) fyne.CanvasObject {
	return kit.Column(kit.SpaceMedium, kit.NewText(title, kit.TextCaption), body)
}

func typography() fyne.CanvasObject {
	return kit.Column(kit.SpaceSmall,
		kit.NewText("Heading", kit.TextHeading),
		kit.NewText("Title", kit.TextTitle),
		kit.NewText("Subheading", kit.TextSubheading),
		kit.NewText("Body text", kit.TextBody),
		kit.NewText("Dim text", kit.TextDim),
		kit.NewText("Small text", kit.TextSmall),
		kit.NewText("Caption text", kit.TextCaption),
		kit.NewText("mono 0123456789", kit.TextMono),
		kit.NewText("0,000.00", kit.TextDisplay),
	)
}

func buttons() fyne.CanvasObject {
	variants := []struct {
		name    string
		variant kit.ButtonVariant
	}{
		{"Solid", kit.ButtonSolid},
		{"Outline", kit.ButtonOutline},
		{"Secondary", kit.ButtonSecondary},
		{"Ghost", kit.ButtonGhost},
		{"Destructive", kit.ButtonDestructive},
		{"Link", kit.ButtonLink},
	}
	row := kit.Row(kit.SpaceSmall)
	for _, v := range variants {
		b := kit.NewButton(v.name, func() {})
		b.Variant = v.variant
		row.Add(b)
	}

	small := kit.NewButton("Small", func() {})
	small.Sizing = kit.ButtonSmall
	large := kit.NewButton("Large", func() {})
	large.Sizing = kit.ButtonLarge
	withIcon := kit.NewButton("New ticket", func() {})
	withIcon.Icon = kit.IconPlus
	disabled := kit.NewButton("Disabled", func() {})
	disabled.Disable()
	icon := kit.NewIconButton(kit.IconFilter, func() {})

	return kit.Column(kit.SpaceSmall,
		row,
		kit.Row(kit.SpaceSmall, small, kit.NewButton("Medium", func() {}), large, withIcon, disabled, icon),
	)
}

func badges() fyne.CanvasObject {
	mono := kit.NewBadge("mono", kit.BadgeNeutral)
	mono.Mono = true
	detail := kit.NewBadge("Name", kit.BadgeActive)
	detail.Detail = "owner"
	return kit.Row(kit.SpaceSmall,
		kit.NewBadge("Muted", kit.BadgeMuted),
		kit.NewBadge("Neutral", kit.BadgeNeutral),
		kit.NewBadge("Active", kit.BadgeActive),
		kit.NewBadge("Destructive", kit.BadgeDestructive),
		mono,
		detail,
	)
}

func inputs() fyne.CanvasObject {
	search := kit.NewSearchInput("Search or filter")
	filter := kit.NewIcon(kit.IconFilter)
	filter.Color = kit.ColorMutedForeground
	search.Trailing = filter

	return kit.Fixed(420, 0, kit.Column(kit.SpaceSmall,
		kit.NewInput("Input"),
		kit.NewPasswordInput("Password"),
		search,
	))
}

func tabs() fyne.CanvasObject {
	return kit.Column(kit.SpaceMedium,
		kit.Row(0, kit.NewTabs(kit.TabsUnderline, "All", "Pending", "Completed")),
		kit.Row(0, kit.NewTabs(kit.TabsSegmented, "Todo", "Completed")),
	)
}

func stats() fyne.CanvasObject {
	return container.NewGridWithColumns(3,
		kit.NewStatCard("0,000", "Label", "Detail line"),
		kit.NewStatCard("0,000", "Label", "Detail line"),
		kit.NewStatCard("0,000", "Label", "Detail line"),
	)
}

func records() fyne.CanvasObject {
	selected := kit.NewRecordCard("Selected record", "meta", "subtitle", kit.NewBadge("Badge", kit.BadgeNeutral))
	selected.Selected = true
	tappable := kit.NewRecordCard("Interactive record", "meta", "subtitle", kit.NewBadge("Badge", kit.BadgeMuted))
	tappable.OnTapped = func() {}
	return kit.Column(kit.SpaceMedium,
		selected,
		tappable,
		kit.NewRecordCard("Plain record with a long title that should truncate before it reaches the meta column on the right", "meta", "subtitle", nil),
	)
}

func table() fyne.CanvasObject {
	columns := []kit.TableColumn{{Title: "Column A", Width: 200}, {Title: "Column B", Width: 160}, {Title: "Column C", Width: 320}, {Title: "Column D", Width: 140}}
	t := kit.NewTable(columns, func() int { return 5 }, func(row, col int) string {
		return fmt.Sprintf("Row %d · %s", row+1, columns[col].Title)
	})
	return kit.Fixed(0, 300, t)
}

func sheet(window fyne.Window) fyne.CanvasObject {
	open := kit.NewButton("Open sheet", nil)
	open.Variant = kit.ButtonOutline
	open.OnTapped = func() {
		kit.ShowSheet(window.Canvas(), "Sheet", kit.Column(kit.SpaceMedium,
			kit.NewText("Sheet body", kit.TextDim),
			kit.NewInput("Field"),
			kit.Row(0, kit.NewButton("Save", func() {})),
		), 480)
	}
	return kit.Row(0, open)
}
