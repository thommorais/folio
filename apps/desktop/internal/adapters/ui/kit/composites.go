package kit

import (
	"fyne.io/fyne/v2"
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

func LeadingRow(gap float32, objects ...fyne.CanvasObject) *fyne.Container {
	return FillRow(gap, 0, objects...)
}
