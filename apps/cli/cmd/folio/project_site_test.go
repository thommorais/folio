package main

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

func siteServer(t *testing.T) *[]request {
	t.Helper()

	var got []request
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		req := request{method: r.Method, path: r.URL.Path}
		if raw, _ := io.ReadAll(r.Body); len(raw) > 0 {
			_ = json.Unmarshal(raw, &req.body)
		}
		got = append(got, req)
		switch r.Method {
		case http.MethodGet:
			_, _ = w.Write([]byte(`{"sites":[{"id":"s1","project_id":"p1","host":"app.acme.test"}]}`))
		case http.MethodPost:
			w.WriteHeader(http.StatusCreated)
			_, _ = w.Write([]byte(`{"id":"s2","project_id":"p1","host":"stg.acme.test"}`))
		default:
			w.WriteHeader(http.StatusNoContent)
		}
	}))
	t.Cleanup(server.Close)
	t.Cleanup(func() { flagProject = "" })

	t.Setenv("FOLIO_URL", server.URL)
	t.Setenv("FOLIO_TOKEN", "tok")
	return &got
}

func TestProjectSiteCommandsCallTheSitesAPI(t *testing.T) {
	got := siteServer(t)
	path := "/api/folio/projects/acme/web/site/sites"

	for _, args := range [][]string{
		{"site", "add", "stg.acme.test", "-p", "acme/web/site"},
		{"site", "list", "-p", "acme/web/site"},
		{"site", "remove", "stg.acme.test", "-p", "acme/web/site"},
	} {
		if err := runProject(t, args...); err != nil {
			t.Fatalf("%v: %v", args, err)
		}
	}

	want := []request{
		{method: http.MethodPost, path: path},
		{method: http.MethodGet, path: path},
		{method: http.MethodDelete, path: path + "/stg.acme.test"},
	}
	if len(*got) != len(want) {
		t.Fatalf("requests %+v", *got)
	}
	for i, w := range want {
		if (*got)[i].method != w.method || (*got)[i].path != w.path {
			t.Errorf("request %d = %s %s, want %s %s", i, (*got)[i].method, (*got)[i].path, w.method, w.path)
		}
	}
	if (*got)[0].body["host"] != "stg.acme.test" {
		t.Errorf("add body %+v", (*got)[0].body)
	}
}

func TestProjectSiteAddNeedsAHost(t *testing.T) {
	siteServer(t)
	if err := runProject(t, "site", "add", "-p", "acme/web/site"); err == nil {
		t.Fatal("add without a host succeeded")
	}
}
