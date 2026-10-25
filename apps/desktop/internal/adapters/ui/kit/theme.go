package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/theme"
)

type Mode int

const (
	ModeSystem Mode = iota
	ModeLight
	ModeDark
)

const (
	SizeText       float32 = 14
	SizeTextSmall  float32 = 12
	SizeTextXSmall float32 = 11
	SizeTextLarge  float32 = 18
	SizeHeading    float32 = 20
	SizeDisplay    float32 = 32
	SizeIcon       float32 = 16
	SizeIconLarge  float32 = 20
	SizeControl    float32 = 36
	SizeHeader     float32 = 70
	SizeRail       float32 = 72
	SpaceXSmall    float32 = 4
	SpaceSmall     float32 = 8
	SpaceMedium    float32 = 16
	SpaceLarge     float32 = 24
	SpaceXLarge    float32 = 32
	BorderWidth    float32 = 1
)

const SizeNameTextSmall fyne.ThemeSizeName = "kit.textSmall"

type Theme struct {
	Mode Mode
}

var _ fyne.Theme = (*Theme)(nil)

func NewTheme(mode Mode) *Theme {
	return &Theme{Mode: mode}
}

func (t *Theme) palette(variant fyne.ThemeVariant) palette {
	switch t.Mode {
	case ModeLight:
		return lightPalette
	case ModeDark:
		return darkPalette
	}
	if variant == theme.VariantDark {
		return darkPalette
	}
	return lightPalette
}

func (t *Theme) variant(variant fyne.ThemeVariant) fyne.ThemeVariant {
	switch t.Mode {
	case ModeLight:
		return theme.VariantLight
	case ModeDark:
		return theme.VariantDark
	}
	return variant
}

func (t *Theme) Color(name fyne.ThemeColorName, variant fyne.ThemeVariant) color.Color {
	p := t.palette(variant)
	if c, ok := p.lookup(name); ok {
		return c
	}

	switch name {
	case theme.ColorNameBackground, theme.ColorNameHeaderBackground:
		return p.background
	case theme.ColorNameForeground, theme.ColorNameHyperlink:
		return p.foreground
	case theme.ColorNamePrimary:
		return p.ring
	case theme.ColorNameFocus:
		return p.accent
	case theme.ColorNameForegroundOnPrimary:
		return p.primaryForeground
	case theme.ColorNameButton, theme.ColorNameHover:
		return p.accent
	case theme.ColorNamePressed, theme.ColorNameSelection:
		return p.muted
	case theme.ColorNameDisabledButton:
		return p.muted
	case theme.ColorNameDisabled:
		return p.dimmer
	case theme.ColorNamePlaceHolder:
		return p.mutedForeground
	case theme.ColorNameInputBackground, theme.ColorNameScrollBarBackground:
		return color.Transparent
	case theme.ColorNameInputBorder, theme.ColorNameSeparator:
		return p.border
	case theme.ColorNameMenuBackground, theme.ColorNameOverlayBackground:
		return p.popover
	case theme.ColorNameScrollBar:
		return WithAlpha(p.dim, 0.6)
	case theme.ColorNameShadow:
		return color.NRGBA{A: 0x1A}
	case theme.ColorNameError:
		return p.destructive
	case theme.ColorNameForegroundOnError:
		return p.destructiveForeground
	}
	return theme.DefaultTheme().Color(name, t.variant(variant))
}

func (t *Theme) Font(style fyne.TextStyle) fyne.Resource {
	if style.Monospace || style.Symbol || style.Italic || style.Bold {
		return theme.DefaultTheme().Font(style)
	}
	return FontSans
}

func (t *Theme) Icon(name fyne.ThemeIconName) fyne.Resource {
	return theme.DefaultTheme().Icon(name)
}

func (t *Theme) Size(name fyne.ThemeSizeName) float32 {
	switch name {
	case theme.SizeNameText:
		return SizeText
	case SizeNameTextSmall:
		return SizeTextSmall
	case theme.SizeNameCaptionText:
		return SizeTextSmall
	case theme.SizeNameHeadingText:
		return SizeHeading
	case theme.SizeNameSubHeadingText:
		return SizeTextLarge
	case theme.SizeNameInlineIcon:
		return SizeIcon
	case theme.SizeNameInputBorder:
		return BorderWidth
	case theme.SizeNameInputRadius, theme.SizeNameSelectionRadius, theme.SizeNameScrollBarRadius:
		return 0
	case theme.SizeNameSeparatorThickness:
		return BorderWidth
	}
	return theme.DefaultTheme().Size(name)
}

func Color(name fyne.ThemeColorName) color.Color {
	return theme.Color(name)
}
