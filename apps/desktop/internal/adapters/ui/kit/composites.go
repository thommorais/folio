package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
)

func NewStatCard(value, label, detail string) *Card {
	return NewCard(Column(SpaceSmall,
		NewText(value, TextDisplay),
		Column(SpaceXSmall,
			NewText(label, TextTitle),
			NewTruncatedText(detail, TextSmall),
		),
	))
}

func NewRecordCard(title, meta, subtitle string, trailing fyne.CanvasObject) *Card {
	top := LeadingRow(SpaceMedium, NewTruncatedText(title, TextTitle), NewText(meta, TextSmall))

	bottomObjects := []fyne.CanvasObject{NewTruncatedText(subtitle, TextBody)}
	if trailing != nil {
		bottomObjects = append(bottomObjects, trailing)
	}
	bottom := LeadingRow(SpaceMedium, bottomObjects...)

	card := NewCard(Column(SpaceMedium, top, bottom))
	card.Padding = 20
	return card
}

type leadingFillLayout struct{ gap float32 }

func LeadingRow(gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return container.New(&leadingFillLayout{gap: gap}, objects...)
}

func (l *leadingFillLayout) Layout(objects []fyne.CanvasObject, size fyne.Size) {
	shown := visible(objects)
	if len(shown) == 0 {
		return
	}

	right := size.Width
	for i := len(shown) - 1; i > 0; i-- {
		m := shown[i].MinSize()
		right -= m.Width
		shown[i].Move(fyne.NewPos(right, (size.Height-m.Height)/2))
		shown[i].Resize(m)
		right -= l.gap
	}
	lead := shown[0].MinSize()
	shown[0].Move(fyne.NewPos(0, (size.Height-lead.Height)/2))
	shown[0].Resize(fyne.NewSize(max(0, right), lead.Height))
}

func (l *leadingFillLayout) MinSize(objects []fyne.CanvasObject) fyne.Size {
	var s fyne.Size
	for i, o := range visible(objects) {
		m := o.MinSize()
		if i > 0 {
			s.Width += l.gap
		}
		s = fyne.NewSize(s.Width+m.Width, max(s.Height, m.Height))
	}
	return s
}
