package desktop

import (
	"embed"
	"io/fs"

	"fyne.io/fyne/v2"
)

//go:embed icon.png
var iconPNG []byte

var Icon = fyne.NewStaticResource("icon.png", iconPNG)

//go:embed skills
var skills embed.FS

func Skills() fs.FS {
	sub, _ := fs.Sub(skills, "skills")
	return sub
}
