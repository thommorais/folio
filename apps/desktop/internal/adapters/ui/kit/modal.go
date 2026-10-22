package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
)

type Modal struct {
	OnClose  func()
	canvas   fyne.Canvas
	overlay  *fyne.Container
	previous fyne.Focusable
}

func ShowModal(c fyne.Canvas, content fyne.CanvasObject, width, height float32) *Modal {
	m := &Modal{canvas: c, previous: c.Focused()}
	bindOverlayKeys(content, m.Hide)
	backdrop := &backdrop{onTapped: m.Hide, opacity: 1}
	backdrop.ExtendBaseWidget(backdrop)
	panel := &panel{content: content, fill: ColorPopover}
	panel.ExtendBaseWidget(panel)
	m.overlay = container.New(&modalLayout{width: width, height: height}, backdrop, panel)
	c.Overlays().Add(m.overlay)
	m.overlay.Resize(c.Size())
	c.FocusNext()
	return m
}

func (m *Modal) Hide() {
	if m.overlay == nil {
		return
	}
	m.canvas.Overlays().Remove(m.overlay)
	m.overlay = nil
	if m.previous != nil {
		m.canvas.Focus(m.previous)
	} else {
		m.canvas.Unfocus()
	}
	if m.OnClose != nil {
		m.OnClose()
	}
}

type modalLayout struct{ width, height float32 }

func (l *modalLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	objects[0].Move(fyne.NewPos(0, 0))
	objects[0].Resize(size)
	width, height := min(l.width, max(0, size.Width-32)), min(l.height, max(0, size.Height-48))
	objects[1].Move(fyne.NewPos((size.Width-width)/2, (size.Height-height)/2))
	objects[1].Resize(fyne.NewSize(width, height))
}
func (*modalLayout) MinSize([]fyne.CanvasObject) fyne.Size { return fyne.NewSize(0, 0) }
