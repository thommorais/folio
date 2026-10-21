package ui

import (
	"time"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
)

const tickDuration = 6 * time.Second

type ticker struct {
	widget.BaseWidget
	insights []insight
	onLink   func(insight)

	index   int
	elapsed time.Duration
	last    time.Time
	paused  bool
	line    *fyne.Container
	meters  []*kit.Meter
	anim    *fyne.Animation
}

func newTicker(insights []insight, onLink func(insight)) *ticker {
	t := &ticker{insights: insights, onLink: onLink, line: kit.Row(0)}
	t.ExtendBaseWidget(t)
	t.show(0)
	return t
}

func (t *ticker) MouseIn(*desktop.MouseEvent)    { t.paused = true }
func (t *ticker) MouseMoved(*desktop.MouseEvent) {}
func (t *ticker) MouseOut()                      { t.paused = false }

func (t *ticker) show(index int) {
	t.index = index
	t.elapsed = 0
	t.last = time.Now()

	current := t.insights[index]
	parts := []fyne.CanvasObject{}
	if current.before != "" {
		parts = append(parts, kit.NewText(current.before, kit.TextDim))
	}
	if current.link != "" {
		if current.client != "" {
			link := kit.NewLink(current.link, kit.TextDim, func() { t.onLink(current) })
			link.Underline = true
			parts = append(parts, link)
		} else {
			parts = append(parts, kit.NewText(current.link, kit.TextDim))
		}
	}
	if current.after != "" {
		parts = append(parts, kit.NewText(current.after, kit.TextDim))
	}
	t.line.Objects = parts
	t.line.Refresh()

	for i, m := range t.meters {
		if i != index {
			m.SetValue(0)
		}
	}
}

func (t *ticker) tick(float32) {
	now := time.Now()
	if !t.paused {
		t.elapsed += now.Sub(t.last)
	}
	t.last = now

	progress := float32(t.elapsed) / float32(tickDuration)
	if progress >= 1 {
		t.show((t.index + 1) % len(t.insights))
		progress = 0
	}
	if t.index < len(t.meters) {
		t.meters[t.index].SetValue(progress)
	}
}

func (t *ticker) Start() {
	if len(t.insights) <= 1 {
		return
	}
	t.anim = fyne.NewAnimation(time.Second, t.tick)
	t.anim.RepeatCount = fyne.AnimationRepeatForever
	t.anim.Curve = fyne.AnimationLinear
	t.anim.Start()
}

func (t *ticker) Stop() {
	if t.anim != nil {
		t.anim.Stop()
	}
}

func (t *ticker) CreateRenderer() fyne.WidgetRenderer {
	text := kit.Fixed(0, 40, container.NewCenter(t.line))
	if len(t.insights) <= 1 {
		return widget.NewSimpleRenderer(kit.Inset(kit.Insets{Top: 12}, text))
	}

	bars := kit.Row(6)
	for i := range t.insights {
		m := kit.NewMeter(16)
		t.meters = append(t.meters, m)
		bars.Add(&meterButton{meter: m, onSelect: func() { t.show(i) }})
	}
	for _, b := range bars.Objects {
		b.(*meterButton).ExtendBaseWidget(b.(*meterButton))
	}
	return widget.NewSimpleRenderer(kit.Inset(kit.Insets{Top: 12}, kit.Column(kit.SpaceSmall+4, text, container.NewCenter(bars))))
}

type meterButton struct {
	widget.BaseWidget
	meter    *kit.Meter
	onSelect func()
}

func (b *meterButton) Tapped(*fyne.PointEvent)        { b.onSelect() }
func (b *meterButton) MouseIn(*desktop.MouseEvent)    { b.onSelect() }
func (b *meterButton) MouseMoved(*desktop.MouseEvent) {}
func (b *meterButton) MouseOut()                      {}
func (b *meterButton) Cursor() desktop.Cursor         { return desktop.PointerCursor }

func (b *meterButton) CreateRenderer() fyne.WidgetRenderer {
	return widget.NewSimpleRenderer(kit.Inset(kit.Symmetric(kit.SpaceSmall, 0), b.meter))
}
