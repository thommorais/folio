package guide

import (
	"embed"
	"fmt"
	"io/fs"
	"slices"
	"strings"
)

//go:embed *.md
var files embed.FS

const mainGuide = "guide"

func Get(reference string) (string, error) {
	name := reference
	if name == "" {
		name = mainGuide
	}
	data, err := fs.ReadFile(files, name+".md")
	if err != nil || name == mainGuide && reference != "" {
		return "", fmt.Errorf("no reference %q: want one of %s", reference, strings.Join(References(), ", "))
	}
	return string(data), nil
}

func References() []string {
	entries, _ := fs.ReadDir(files, ".")
	var names []string
	for _, e := range entries {
		name := strings.TrimSuffix(e.Name(), ".md")
		if name != mainGuide {
			names = append(names, name)
		}
	}
	slices.Sort(names)
	return names
}
