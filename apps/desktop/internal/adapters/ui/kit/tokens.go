package kit

import (
	"image/color"
	"math"

	"fyne.io/fyne/v2"
)

const (
	ColorCard                  fyne.ThemeColorName = "kit.card"
	ColorCardForeground        fyne.ThemeColorName = "kit.cardForeground"
	ColorPopover               fyne.ThemeColorName = "kit.popover"
	ColorPrimary               fyne.ThemeColorName = "kit.primary"
	ColorPrimaryForeground     fyne.ThemeColorName = "kit.primaryForeground"
	ColorSecondary             fyne.ThemeColorName = "kit.secondary"
	ColorSecondaryForeground   fyne.ThemeColorName = "kit.secondaryForeground"
	ColorMuted                 fyne.ThemeColorName = "kit.muted"
	ColorMutedForeground       fyne.ThemeColorName = "kit.mutedForeground"
	ColorAccent                fyne.ThemeColorName = "kit.accent"
	ColorAccentForeground      fyne.ThemeColorName = "kit.accentForeground"
	ColorDestructive           fyne.ThemeColorName = "kit.destructive"
	ColorDestructiveForeground fyne.ThemeColorName = "kit.destructiveForeground"
	ColorBorder                fyne.ThemeColorName = "kit.border"
	ColorInput                 fyne.ThemeColorName = "kit.input"
	ColorRing                  fyne.ThemeColorName = "kit.ring"
	ColorDim                   fyne.ThemeColorName = "kit.dim"
	ColorDimmer                fyne.ThemeColorName = "kit.dimmer"
	ColorBackdrop              fyne.ThemeColorName = "kit.backdrop"
)

type palette struct {
	background, foreground             color.NRGBA
	card, cardForeground               color.NRGBA
	popover                            color.NRGBA
	primary, primaryForeground         color.NRGBA
	secondary, secondaryForeground     color.NRGBA
	muted, mutedForeground             color.NRGBA
	accent, accentForeground           color.NRGBA
	destructive, destructiveForeground color.NRGBA
	border, input, ring, dim, dimmer   color.NRGBA
	backdrop                           color.NRGBA
}

var lightPalette = palette{
	background:            hsl(0, 0, 100),
	foreground:            hsl(0, 0, 7),
	card:                  hsl(45, 18, 96),
	cardForeground:        hsl(240, 10, 3.9),
	popover:               hsl(45, 18, 96),
	primary:               hsl(240, 5.9, 10),
	primaryForeground:     hsl(0, 0, 98),
	secondary:             hsl(40, 11, 89),
	secondaryForeground:   hsl(240, 5.9, 10),
	muted:                 hsl(40, 11, 89),
	mutedForeground:       hsl(0, 0, 38),
	accent:                hsl(40, 10, 94),
	accentForeground:      hsl(240, 5.9, 10),
	destructive:           hsl(0, 84.2, 60.2),
	destructiveForeground: hsl(0, 0, 98),
	border:                hsl(45, 5, 85),
	input:                 hsl(240, 5.9, 90),
	ring:                  hsl(240, 5.9, 10),
	dim:                   hex(0x878787),
	dimmer:                hex(0x606060),
	backdrop:              color.NRGBA{A: 0x4D},
}

var darkPalette = palette{
	background:            hsl(0, 0, 5),
	foreground:            hsl(0, 0, 98),
	card:                  hsl(0, 0, 7),
	cardForeground:        hsl(0, 0, 98),
	popover:               hsl(0, 0, 7),
	primary:               hsl(0, 0, 98),
	primaryForeground:     hsl(240, 5.9, 10),
	secondary:             hsl(0, 0, 7),
	secondaryForeground:   hsl(0, 0, 98),
	muted:                 hsl(0, 0, 11),
	mutedForeground:       hsl(0, 0, 38),
	accent:                hsl(0, 0, 11),
	accentForeground:      hsl(0, 0, 98),
	destructive:           hsl(359, 100, 61),
	destructiveForeground: hsl(0, 0, 100),
	border:                hsl(0, 0, 11),
	input:                 hsl(0, 0, 11),
	ring:                  hsl(240, 4.9, 83.9),
	dim:                   hex(0x878787),
	dimmer:                hex(0x606060),
	backdrop:              color.NRGBA{A: 0x99},
}

func (p palette) lookup(name fyne.ThemeColorName) (color.Color, bool) {
	switch name {
	case ColorCard:
		return p.card, true
	case ColorCardForeground:
		return p.cardForeground, true
	case ColorPopover:
		return p.popover, true
	case ColorPrimary:
		return p.primary, true
	case ColorPrimaryForeground:
		return p.primaryForeground, true
	case ColorSecondary:
		return p.secondary, true
	case ColorSecondaryForeground:
		return p.secondaryForeground, true
	case ColorMuted:
		return p.muted, true
	case ColorMutedForeground:
		return p.mutedForeground, true
	case ColorAccent:
		return p.accent, true
	case ColorAccentForeground:
		return p.accentForeground, true
	case ColorDestructive:
		return p.destructive, true
	case ColorDestructiveForeground:
		return p.destructiveForeground, true
	case ColorBorder:
		return p.border, true
	case ColorInput:
		return p.input, true
	case ColorRing:
		return p.ring, true
	case ColorDim:
		return p.dim, true
	case ColorDimmer:
		return p.dimmer, true
	case ColorBackdrop:
		return p.backdrop, true
	}
	return nil, false
}

func hsl(h, s, l float64) color.NRGBA {
	s, l = s/100, l/100
	c := (1 - math.Abs(2*l-1)) * s
	x := c * (1 - math.Abs(math.Mod(h/60, 2)-1))
	m := l - c/2

	var r, g, b float64
	switch {
	case h < 60:
		r, g, b = c, x, 0
	case h < 120:
		r, g, b = x, c, 0
	case h < 180:
		r, g, b = 0, c, x
	case h < 240:
		r, g, b = 0, x, c
	case h < 300:
		r, g, b = x, 0, c
	default:
		r, g, b = c, 0, x
	}

	return color.NRGBA{R: channel(r + m), G: channel(g + m), B: channel(b + m), A: 0xFF}
}

func channel(v float64) uint8 {
	return uint8(math.Round(v * 255))
}

func hex(v uint32) color.NRGBA {
	return color.NRGBA{R: uint8(v >> 16), G: uint8(v >> 8), B: uint8(v), A: 0xFF}
}

func withAlpha(c color.Color, alpha float64) color.NRGBA {
	n := color.NRGBAModel.Convert(c).(color.NRGBA)
	n.A = uint8(math.Round(float64(n.A) * alpha))
	return n
}
