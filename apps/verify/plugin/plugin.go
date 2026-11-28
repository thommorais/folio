package plugin

import "embed"

//go:embed all:.claude-plugin all:hooks all:skills
var Files embed.FS
