package kit

import (
	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type Icon struct {
	widget.BaseWidget
	Name  IconName
	Color fyne.ThemeColorName
	Side  float32
}

func NewIcon(name IconName) *Icon {
	i := &Icon{Name: name, Color: theme.ColorNameForeground, Side: SizeIcon}
	i.ExtendBaseWidget(i)
	return i
}

func (i *Icon) CreateRenderer() fyne.WidgetRenderer {
	img := canvas.NewImageFromResource(nil)
	img.FillMode = canvas.ImageFillContain
	r := &iconRenderer{icon: i, img: img}
	r.Refresh()
	return r
}

type iconRenderer struct {
	icon *Icon
	img  *canvas.Image
}

func (r *iconRenderer) Layout(size fyne.Size) {
	side := min(size.Width, size.Height, r.icon.Side)
	r.img.Resize(fyne.NewSquareSize(side))
	r.img.Move(fyne.NewPos((size.Width-side)/2, (size.Height-side)/2))
}

func (r *iconRenderer) MinSize() fyne.Size { return fyne.NewSquareSize(r.icon.Side) }

func (r *iconRenderer) Refresh() {
	r.img.Resource = IconResource(r.icon.Name, theme.Color(r.icon.Color))
	r.img.Refresh()
}

func (r *iconRenderer) Objects() []fyne.CanvasObject { return []fyne.CanvasObject{r.img} }
func (r *iconRenderer) Destroy()                     {}
