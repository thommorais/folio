package desktop

import (
	"embed"
	"io/fs"
)

//go:embed icon.png
var Icon []byte

//go:embed skills
var skills embed.FS

//go:embed all:frontend/dist
var frontend embed.FS

func Skills() fs.FS {
	sub, _ := fs.Sub(skills, "skills")
	return sub
}

func Frontend() fs.FS {
	sub, _ := fs.Sub(frontend, "frontend/dist")
	return sub
}
