package assets

import (
	"io/fs"
	"net/http"
	"strings"
)

var passthroughPrefixes = []string{"/assets/", "/wails/"}

func SPA(files fs.FS, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if isClientRoute(files, r.URL.Path) {
			r = r.Clone(r.Context())
			r.URL.Path = "/"
			r.URL.RawPath = ""
		}
		next.ServeHTTP(w, r)
	})
}

func isClientRoute(files fs.FS, path string) bool {
	if path == "/" || path == "" {
		return false
	}
	for _, prefix := range passthroughPrefixes {
		if strings.HasPrefix(path, prefix) {
			return false
		}
	}
	_, err := fs.Stat(files, strings.TrimPrefix(path, "/"))
	return err != nil
}
