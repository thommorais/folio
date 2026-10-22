package kit

import (
	"strings"

	"fyne.io/fyne/v2"
)

func NewSummary(markdown string, lines int, size fyne.ThemeSizeName, meta fyne.CanvasObject) fyne.CanvasObject {
	var parts []fyne.CanvasObject
	if strings.TrimSpace(markdown) != "" {
		parts = append(parts, NewPreview(markdown, lines, size))
	}
	if meta != nil {
		parts = append(parts, meta)
	}
	return Column(4, parts...)
}

func MetaLine(parts ...fyne.CanvasObject) fyne.CanvasObject {
	items := make([]fyne.CanvasObject, 0, len(parts)*2)
	for i, p := range parts {
		if i > 0 {
			dot := NewText("·", TextSmall)
			dot.Color = ColorDimmer
			items = append(items, dot)
		}
		items = append(items, p)
	}
	return Wrap(SpaceSmall, items...)
}
