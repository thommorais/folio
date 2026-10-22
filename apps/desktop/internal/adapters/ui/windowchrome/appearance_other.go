//go:build !darwin || !cgo

package windowchrome

import (
	"image/color"

	"fyne.io/fyne/v2"
)

func Apply(fyne.Window, bool, color.Color) {}
