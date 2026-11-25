package assets

import (
	"net/http"
	"net/http/httptest"
	"testing"
	"testing/fstest"
)

func servedPath(t *testing.T, requested string) string {
	t.Helper()
	files := fstest.MapFS{
		"index.html":        {Data: []byte("<html>")},
		"assets/index.js":   {Data: []byte("js")},
		"assets/app.v1.css": {Data: []byte("css")},
	}
	var got string
	next := http.HandlerFunc(func(_ http.ResponseWriter, r *http.Request) { got = r.URL.Path })
	SPA(files, next).ServeHTTP(httptest.NewRecorder(), httptest.NewRequest(http.MethodGet, requested, nil))
	return got
}

func TestSPA(t *testing.T) {
	cases := map[string]struct{ requested, want string }{
		"root":                {"/", "/"},
		"existing file":       {"/assets/index.js", "/assets/index.js"},
		"file with dots":      {"/assets/app.v1.css", "/assets/app.v1.css"},
		"client route":        {"/projects/folio", "/"},
		"route with dot":      {"/tickets/FOL-1.2", "/"},
		"missing asset":       {"/assets/gone.js", "/assets/gone.js"},
		"wails runtime route": {"/wails/runtime", "/wails/runtime"},
	}
	for name, c := range cases {
		t.Run(name, func(t *testing.T) {
			if got := servedPath(t, c.requested); got != c.want {
				t.Fatalf("SPA(%q) served %q, want %q", c.requested, got, c.want)
			}
		})
	}
}
