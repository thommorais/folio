package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
)

func overlayKey(previous func(*fyne.KeyEvent) bool, close func()) func(*fyne.KeyEvent) bool {
	return func(key *fyne.KeyEvent) bool {
		if key.Name == fyne.KeyEscape {
			close()
			return true
		}
		return previous != nil && previous(key)
	}
}

func bindOverlayKeys(object fyne.CanvasObject, close func()) {
	switch object := object.(type) {
	case *Input:
		object.OnKey = overlayKey(object.OnKey, close)
	case *Select:
		object.OnKey = overlayKey(object.OnKey, close)
	case *Button:
		object.OnKey = overlayKey(object.OnKey, close)
	case *fyne.Container:
		for _, child := range object.Objects {
			bindOverlayKeys(child, close)
		}
	case *container.Scroll:
		bindOverlayKeys(object.Content, close)
	case *container.ThemeOverride:
		bindOverlayKeys(object.Content, close)
	case *Surface:
		bindOverlayKeys(object.Content, close)
	case *SearchInput:
		bindOverlayKeys(object.Entry, close)
		if object.Trailing != nil {
			bindOverlayKeys(object.Trailing, close)
		}
	}
}
