package client

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestProjectSites(t *testing.T) {
	type call struct{ method, path, body string }
	var calls []call
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		raw, _ := io.ReadAll(r.Body)
		calls = append(calls, call{r.Method, r.URL.EscapedPath(), string(raw)})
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
	defer server.Close()
	c := New(server.URL, "tok")

	sites, err := c.ListSites("acme/web/site")
	if err != nil || len(sites) != 1 || sites[0].Host != "app.acme.test" || sites[0].ProjectID != "p1" {
		t.Fatalf("sites %+v err %v", sites, err)
	}
	site, err := c.AddSite("acme/web/site", "https://stg.acme.test")
	if err != nil || site.ID != "s2" {
		t.Fatalf("site %+v err %v", site, err)
	}
	if err := c.RemoveSite("acme/web/site", "stg.acme.test"); err != nil {
		t.Fatal(err)
	}

	var body struct {
		Host string `json:"host"`
	}
	_ = json.Unmarshal([]byte(calls[1].body), &body)
	want := []call{
		{http.MethodGet, "/api/folio/projects/acme%2Fweb%2Fsite/sites", ""},
		{http.MethodPost, "/api/folio/projects/acme%2Fweb%2Fsite/sites", calls[1].body},
		{http.MethodDelete, "/api/folio/projects/acme%2Fweb%2Fsite/sites/stg.acme.test", ""},
	}
	for i := range want {
		if calls[i].method != want[i].method || calls[i].path != want[i].path {
			t.Errorf("call %d = %s %s, want %s %s", i, calls[i].method, calls[i].path, want[i].method, want[i].path)
		}
	}
	if body.Host != "https://stg.acme.test" {
		t.Errorf("body %q", calls[1].body)
	}
}
