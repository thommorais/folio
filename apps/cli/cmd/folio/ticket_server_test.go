package main

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

type request struct {
	method string
	path   string
	query  string
	body   map[string]any
}

func ticketServer(t *testing.T, project string) *[]request {
	t.Helper()

	var got []request
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		req := request{method: r.Method, path: r.URL.Path, query: r.URL.RawQuery}
		if raw, _ := io.ReadAll(r.Body); len(raw) > 0 {
			_ = json.Unmarshal(raw, &req.body)
		}
		got = append(got, req)

		switch r.Method {
		case http.MethodPost:
			w.WriteHeader(http.StatusCreated)
			_, _ = w.Write([]byte(`{"id":"m1","project_id":"pr1","kind":"ticket","title":"Plan it","wayfinder":"map","tags":[],"depends_on":[]}`))
		default:
			_, _ = w.Write([]byte(`{"id":"tk1","project_id":"pr1","slug":"wayfinder-view","kind":"ticket","title":"Wayfinder view","status":"open","tags":[],"depends_on":[]}`))
		}
	}))
	t.Cleanup(server.Close)

	t.Setenv("FOLIO_URL", server.URL)
	t.Setenv("FOLIO_TOKEN", "tok")
	t.Setenv("FOLIO_PROJECT", project)

	return &got
}
