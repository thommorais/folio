package folio_test

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"testing"

	"ganigeorgiev.com/pocketbase/pocketbase/apis"
	"ganigeorgiev.com/pocketbase/pocketbase/core"

	folio "folio/folio-core"
	"folio/folio-core/adapters/httpapi"
	"folio/folio-core/adapters/pb"
)

func TestProjectViewCarriesTheCallersRole(t *testing.T) {
	dir, err := os.MkdirTemp("", "folio-role")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	app := core.NewBaseApp(core.BaseAppConfig{DataDir: dir})
	if err := app.Bootstrap(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = app.ResetBootstrapState() })
	if err := app.RunAllMigrations(); err != nil {
		t.Fatal(err)
	}
	if err := folio.Migrate(app); err != nil {
		t.Fatal(err)
	}

	client := record(t, app, pb.ColClients, map[string]any{"slug": "acme", "name": "Acme"})
	dom := record(t, app, pb.ColDomains, map[string]any{"client": client.Id, "slug": "web", "name": "Web"})
	project := record(t, app, pb.ColProjects, map[string]any{"slug": "redesign", "name": "Redesign", "domain": dom.Id})

	people := map[string]string{"owner": "owner", "editor": "editor", "viewer": "viewer"}
	tokens := map[string]string{}
	for name, role := range people {
		user := record(t, app, pb.ColUsers, map[string]any{"email": name + "@test.local", "password": "password12345", "verified": true})
		record(t, app, pb.ColMembers, map[string]any{"domain": dom.Id, "project": project.Id, "user": user.Id, "role": role})
		record(t, app, pb.ColProjectGrants, map[string]any{"project": project.Id, "user": user.Id, "role": role})
		token, err := user.NewAuthToken()
		if err != nil {
			t.Fatal(err)
		}
		tokens[name] = token
	}

	router, err := apis.NewRouter(app)
	if err != nil {
		t.Fatal(err)
	}
	httpapi.New(folio.New(app, nil).Deps()).Mount(&core.ServeEvent{App: app, Router: router})
	mux, err := router.BuildMux()
	if err != nil {
		t.Fatal(err)
	}

	get := func(who, path string) *httptest.ResponseRecorder {
		t.Helper()
		req := httptest.NewRequest(http.MethodGet, path, nil)
		req.Header.Set("Authorization", tokens[who])
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)
		if rec.Code != http.StatusOK {
			t.Fatalf("GET %s as %s = %d %s", path, who, rec.Code, rec.Body)
		}
		return rec
	}

	for _, who := range []string{"owner", "editor", "viewer"} {
		var one struct {
			Role string `json:"role"`
		}
		if err := json.Unmarshal(get(who, "/api/folio/projects/acme%2Fweb%2Fredesign").Body.Bytes(), &one); err != nil {
			t.Fatal(err)
		}
		if one.Role != people[who] {
			t.Errorf("get as %s: role = %q, want %q", who, one.Role, people[who])
		}

		var list struct {
			Projects []struct {
				Role string `json:"role"`
			} `json:"projects"`
		}
		if err := json.Unmarshal(get(who, "/api/folio/projects").Body.Bytes(), &list); err != nil {
			t.Fatal(err)
		}
		if len(list.Projects) != 1 || list.Projects[0].Role != people[who] {
			t.Errorf("list as %s: %+v, want one project with role %q", who, list.Projects, people[who])
		}
	}
}
