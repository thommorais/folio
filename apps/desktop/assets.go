package desktop

import (
	"embed"
	"io/fs"
)

//go:embed icon.png
var Icon []byte

//go:embed all:frontend/dist
var frontend embed.FS

func Frontend() fs.FS {
	sub, _ := fs.Sub(frontend, "frontend/dist")
	return sub
}
