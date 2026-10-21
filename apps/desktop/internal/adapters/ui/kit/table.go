package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/widget"
)

type TableColumn struct {
	Title string
	Width float32
}

func NewTable(columns []TableColumn, rows func() int, value func(row, col int) string) *widget.Table {
	cell := func(variant TextVariant) fyne.CanvasObject {
		return Inset(Symmetric(SpaceMedium-SpaceXSmall, SpaceMedium-SpaceXSmall), NewTruncatedText("", variant))
	}
	textOf := func(o fyne.CanvasObject) *Text {
		return o.(*fyne.Container).Objects[0].(*Text)
	}

	table := widget.NewTableWithHeaders(
		func() (int, int) { return rows(), len(columns) },
		func() fyne.CanvasObject { return cell(TextBody) },
		func(id widget.TableCellID, o fyne.CanvasObject) {
			textOf(o).SetText(value(id.Row, id.Col))
		},
	)
	table.ShowHeaderColumn = false
	table.CreateHeader = func() fyne.CanvasObject { return cell(TextDim) }
	table.UpdateHeader = func(id widget.TableCellID, o fyne.CanvasObject) {
		if id.Col >= 0 && id.Col < len(columns) {
			textOf(o).SetText(columns[id.Col].Title)
		}
	}
	for i, c := range columns {
		table.SetColumnWidth(i, c.Width)
	}
	return table
}
