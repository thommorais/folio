package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
)

type nestedScroll struct {
	*container.Scroll
}

func NewHScroll(content fyne.CanvasObject) *nestedScroll {
	return newNestedScroll(content, container.ScrollHorizontalOnly)
}

func NewVScroll(content fyne.CanvasObject) *nestedScroll {
	return newNestedScroll(content, container.ScrollVerticalOnly)
}

func newNestedScroll(content fyne.CanvasObject, direction container.ScrollDirection) *nestedScroll {
	s := &nestedScroll{Scroll: &container.Scroll{Content: content, Direction: direction}}
	s.ExtendBaseWidget(s)
	return s
}

func (s *nestedScroll) Scrolled(event *fyne.ScrollEvent) {
	dx, dy := s.consume(event.Scrolled.DX, event.Scrolled.DY)
	if dx != 0 || dy != 0 {
		own := *event
		own.Scrolled = fyne.NewDelta(dx, dy)
		s.Scroll.Scrolled(&own)
	}
	rest := fyne.NewDelta(event.Scrolled.DX-dx, event.Scrolled.DY-dy)
	if rest.DX == 0 && rest.DY == 0 {
		return
	}
	if parent := s.parent(); parent != nil {
		next := *event
		next.Scrolled = rest
		parent.Scrolled(&next)
	}
}

func (s *nestedScroll) consume(dx, dy float32) (float32, float32) {
	room := s.Content.MinSize().Subtract(s.Size())
	horizontal := s.Direction == container.ScrollHorizontalOnly || s.Direction == container.ScrollBoth
	vertical := s.Direction == container.ScrollVerticalOnly || s.Direction == container.ScrollBoth
	return consumable(horizontal, dx, s.Offset.X, room.Width), consumable(vertical, dy, s.Offset.Y, room.Height)
}

func consumable(enabled bool, delta, offset, room float32) float32 {
	if !enabled {
		return 0
	}
	return min(offset, max(delta, offset-max(room, 0)))
}

func (s *nestedScroll) parent() fyne.Scrollable {
	c := fyne.CurrentApp().Driver().CanvasForObject(s)
	if c == nil {
		return nil
	}
	root := c.Content()
	if overlay := c.Overlays().Top(); overlay != nil {
		root = overlay
	}
	if path, ok := scrollPath(root, s, nil); ok {
		if len(path) == 0 {
			return nil
		}
		return path[len(path)-1]
	}
	if outer := verticalScrollIn(root); outer != nil && outer != s.Scroll {
		return outer
	}
	return nil
}

func scrollPath(object, target fyne.CanvasObject, path []fyne.Scrollable) ([]fyne.Scrollable, bool) {
	if object == target {
		return path, true
	}
	scroll, children := scrollChildren(object)
	if scroll != nil {
		path = append(path, scroll)
	}
	for _, child := range children {
		if found, ok := scrollPath(child, target, path); ok {
			return found, true
		}
	}
	return nil, false
}

func verticalScrollIn(object fyne.CanvasObject) *container.Scroll {
	switch object := object.(type) {
	case *container.Scroll:
		if object.Direction == container.ScrollVerticalOnly || object.Direction == container.ScrollBoth {
			return object
		}
	case *nestedScroll:
		if object.Direction == container.ScrollVerticalOnly || object.Direction == container.ScrollBoth {
			return object.Scroll
		}
	}
	_, children := scrollChildren(object)
	for _, child := range children {
		if scroll := verticalScrollIn(child); scroll != nil {
			return scroll
		}
	}
	return nil
}

func scrollChildren(object fyne.CanvasObject) (fyne.Scrollable, []fyne.CanvasObject) {
	switch object := object.(type) {
	case *Shell:
		if object.scroll != nil {
			return nil, []fyne.CanvasObject{object.scroll}
		}
	case *nestedScroll:
		return object, []fyne.CanvasObject{object.Content}
	case *container.Scroll:
		return object, []fyne.CanvasObject{object.Content}
	case *fyne.Container:
		return nil, object.Objects
	case *container.ThemeOverride:
		return nil, []fyne.CanvasObject{object.Content}
	case *panel:
		return nil, []fyne.CanvasObject{object.content}
	case *Surface:
		return nil, []fyne.CanvasObject{object.Content}
	case *ListRow:
		return nil, []fyne.CanvasObject{object.Content}
	case *DashedBox:
		return nil, []fyne.CanvasObject{object.Content}
	}
	return nil, nil
}
