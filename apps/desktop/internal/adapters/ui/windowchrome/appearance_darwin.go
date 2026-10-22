//go:build darwin && cgo

package windowchrome

/*
#cgo LDFLAGS: -framework AppKit
#include <stdint.h>

void folioWindowAppearance(uintptr_t window, int dark, double red, double green, double blue, double alpha);
*/
import "C"

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/driver"
)

func Apply(window fyne.Window, dark bool, background color.Color) {
	native, ok := window.(driver.NativeWindow)
	if !ok {
		return
	}
	fill := color.NRGBAModel.Convert(background).(color.NRGBA)
	appearance := 0
	if dark {
		appearance = 1
	}
	native.RunNative(func(context any) {
		mac, ok := context.(driver.MacWindowContext)
		if !ok || mac.NSWindow == 0 {
			return
		}
		C.folioWindowAppearance(C.uintptr_t(mac.NSWindow), C.int(appearance),
			C.double(fill.R)/255, C.double(fill.G)/255, C.double(fill.B)/255, C.double(fill.A)/255)
	})
}
