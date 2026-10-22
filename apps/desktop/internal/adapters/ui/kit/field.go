package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/widget"
)

type focusTarget struct {
	widget.BaseWidget
	content fyne.CanvasObject
	input   fyne.CanvasObject
}

func LabelFor(content, input fyne.CanvasObject) fyne.CanvasObject {
	label := &focusTarget{content: content, input: input}
	label.ExtendBaseWidget(label)
	return label
}

func (l *focusTarget) Tapped(*fyne.PointEvent) {
	if target := focusableIn(l.input); target != nil {
		if c := fyne.CurrentApp().Driver().CanvasForObject(l); c != nil {
			c.Focus(target)
		}
	}
}

func (*focusTarget) Cursor() desktop.Cursor { return desktop.TextCursor }

func (l *focusTarget) CreateRenderer() fyne.WidgetRenderer {
	return widget.NewSimpleRenderer(l.content)
}

func focusableIn(object fyne.CanvasObject) fyne.Focusable {
	if disabled, ok := object.(fyne.Disableable); ok && disabled.Disabled() {
		return nil
	}
	if target, ok := object.(fyne.Focusable); ok {
		return target
	}
	var children []fyne.CanvasObject
	switch object := object.(type) {
	case *fyne.Container:
		children = object.Objects
	case *container.ThemeOverride:
		children = []fyne.CanvasObject{object.Content}
	case *Surface:
		children = []fyne.CanvasObject{object.Content}
	}
	for _, child := range children {
		if target := focusableIn(child); target != nil {
			return target
		}
	}
	return nil
}
