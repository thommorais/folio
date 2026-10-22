package kit

import (
	"math"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/widget"
)

type horizontalScroll struct {
	*container.Scroll
}

type clippedContent struct {
	widget.BaseWidget
	content fyne.CanvasObject
}

func newClippedContent(content fyne.CanvasObject) *clippedContent {
	c := &clippedContent{content: content}
	c.ExtendBaseWidget(c)
	return c
}

func (c *clippedContent) CreateRenderer() fyne.WidgetRenderer {
	return &clipRenderer{WidgetRenderer: widget.NewSimpleRenderer(c.content)}
}

type clipRenderer struct{ fyne.WidgetRenderer }

func (*clipRenderer) IsClip() {}

func newHorizontalScroll(content fyne.CanvasObject) *horizontalScroll {
	s := &horizontalScroll{Scroll: &container.Scroll{Content: content, Direction: container.ScrollHorizontalOnly}}
	s.ExtendBaseWidget(s)
	return s
}

func (s *horizontalScroll) Scrolled(event *fyne.ScrollEvent) {
	if math.Abs(float64(event.Scrolled.DY)) > math.Abs(float64(event.Scrolled.DX)) {
		if c := fyne.CurrentApp().Driver().CanvasForObject(s); c != nil {
			root := c.Content()
			if overlay := c.Overlays().Top(); overlay != nil {
				root = overlay
			}
			if parent := verticalScrollIn(root); parent != nil {
				parent.Scrolled(event)
				return
			}
		}
	}
	s.Scroll.Scrolled(event)
}

func verticalScrollIn(object fyne.CanvasObject) *container.Scroll {
	var children []fyne.CanvasObject
	switch object := object.(type) {
	case *Shell:
		return object.scroll
	case *container.Scroll:
		if object.Direction == container.ScrollVerticalOnly || object.Direction == container.ScrollBoth {
			return object
		}
	case *fyne.Container:
		children = object.Objects
	case *container.ThemeOverride:
		children = []fyne.CanvasObject{object.Content}
	case *panel:
		children = []fyne.CanvasObject{object.content}
	case *Surface:
		children = []fyne.CanvasObject{object.Content}
	}
	for _, child := range children {
		if scroll := verticalScrollIn(child); scroll != nil {
			return scroll
		}
	}
	return nil
}
