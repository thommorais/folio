package folio_test

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"

	"ganigeorgiev.com/pocketbase/pocketbase/apis"
	"ganigeorgiev.com/pocketbase/pocketbase/core"

	folio "folio/folio-core"
	"folio/folio-core/adapters/httpapi"
	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

type decisionJSON struct {
	ID           string                 `json:"id"`
	Number       int                    `json:"number"`
	Ref          string                 `json:"ref"`
	Slug         string                 `json:"slug"`
	Status       string                 `json:"status"`
	Version      int                    `json:"version"`
	Supersedes   string                 `json:"supersedes"`
	SupersededBy string                 `json:"superseded_by"`
	DecidedAt    string                 `json:"decided_at"`
	CreatedBy    string                 `json:"created_by"`
	Content      domain.DecisionContent `json:"content"`
}

func TestDecisionsRunOverTheAPI(t *testing.T) {
	dir, err := os.MkdirTemp("", "folio-decisions")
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

	owner := record(t, app, pb.ColUsers, map[string]any{"email": "owner@test.local", "password": "password12345", "verified": true})
	client := record(t, app, pb.ColClients, map[string]any{"slug": "acme", "name": "Acme"})
	dom := record(t, app, pb.ColDomains, map[string]any{"client": client.Id, "slug": "web", "name": "Web"})
	project := record(t, app, pb.ColProjects, map[string]any{"slug": "redesign", "name": "Redesign", "domain": dom.Id})
	record(t, app, pb.ColMembers, map[string]any{"domain": dom.Id, "project": project.Id, "user": owner.Id, "role": "owner"})
	record(t, app, pb.ColProjectGrants, map[string]any{"project": project.Id, "user": owner.Id, "role": "owner"})

	seeded, err := pb.NewDecisionRepository(app).Create(t.Context(), domain.Decision{
		ProjectID: domain.ProjectID(project.Id), Slug: "tree-or-graph", Status: domain.DecisionProposed,
		CreatedBy: domain.UserID(owner.Id),
		Content: domain.DecisionContent{
			Title:   "Tree or graph",
			Options: []domain.DecisionOption{{Key: "a", Text: "Tree"}, {Key: "b", Text: "Graph"}},
			Chosen:  "b", Outcome: "Graph",
		},
	})
	if err != nil {
		t.Fatal(err)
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
	token, err := owner.NewAuthToken()
	if err != nil {
		t.Fatal(err)
	}

	do := func(method, path, body string) *httptest.ResponseRecorder {
		t.Helper()
		req := httptest.NewRequest(method, path, strings.NewReader(body))
		req.Header.Set("Content-Type", "application/json")
		req.Header.Set("Authorization", token)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)
		return rec
	}
	decode := func(res *httptest.ResponseRecorder, into any) {
		t.Helper()
		if err := json.Unmarshal(res.Body.Bytes(), into); err != nil {
			t.Fatalf("decode %s: %v", res.Body, err)
		}
	}
	base := "/api/folio/projects/acme%2Fweb%2Fredesign/decisions"

	var list struct {
		Decisions []decisionJSON `json:"decisions"`
	}
	res := do(http.MethodGet, base+"?status=proposed", "")
	if res.Code != http.StatusOK {
		t.Fatalf("list = %d %s", res.Code, res.Body)
	}
	decode(res, &list)
	if len(list.Decisions) != 1 || list.Decisions[0].Ref != "ADR-0001" || list.Decisions[0].ID != string(seeded.ID) {
		t.Fatalf("list = %+v", list)
	}

	var none struct {
		Decisions []decisionJSON `json:"decisions"`
	}
	decode(do(http.MethodGet, base+"?interview=nointerview0001", ""), &none)
	if len(none.Decisions) != 0 {
		t.Fatalf("by an unknown interview = %+v", none)
	}

	if res := do(http.MethodGet, base+"/x", ""); res.Code != http.StatusBadRequest {
		t.Fatalf("a bad number = %d, want 400", res.Code)
	}
	if res := do(http.MethodGet, base+"/9", ""); res.Code != http.StatusNotFound {
		t.Fatalf("an unknown number = %d, want 404", res.Code)
	}

	content := seeded.Content
	content.Why = "Edges show blockers."
	body, _ := json.Marshal(map[string]any{"content": content})
	var revised decisionJSON
	res = do(http.MethodPatch, base+"/1", string(body))
	if res.Code != http.StatusOK {
		t.Fatalf("revise = %d %s", res.Code, res.Body)
	}
	decode(res, &revised)
	if revised.Version != 2 || revised.Content.Why != "Edges show blockers." {
		t.Fatalf("revised = %+v", revised)
	}

	var accepted decisionJSON
	res = do(http.MethodPost, base+"/1/status", `{"status":"accepted"}`)
	if res.Code != http.StatusOK {
		t.Fatalf("accept = %d %s", res.Code, res.Body)
	}
	decode(res, &accepted)
	if accepted.Status != "accepted" || accepted.DecidedAt == "" {
		t.Fatalf("accepted = %+v", accepted)
	}

	res = do(http.MethodPatch, base+"/1", string(body))
	if res.Code != http.StatusConflict || !strings.Contains(res.Body.String(), "supersede it") {
		t.Fatalf("revise after accept = %d %s", res.Code, res.Body)
	}

	var replacement decisionJSON
	res = do(http.MethodPost, base+"/1/supersede", "")
	if res.Code != http.StatusCreated {
		t.Fatalf("supersede = %d %s", res.Code, res.Body)
	}
	decode(res, &replacement)
	if replacement.Number != 2 || replacement.Supersedes != string(seeded.ID) || replacement.Status != "proposed" {
		t.Fatalf("replacement = %+v", replacement)
	}
	if res := do(http.MethodPost, base+"/2/status", `{"status":"accepted"}`); res.Code != http.StatusOK {
		t.Fatalf("accept replacement = %d %s", res.Code, res.Body)
	}

	var old decisionJSON
	decode(do(http.MethodGet, base+"/1", ""), &old)
	if old.Status != "superseded" || old.SupersededBy != replacement.ID {
		t.Fatalf("old = %+v", old)
	}

	var versions struct {
		Versions []struct {
			Version int    `json:"version"`
			Status  string `json:"status"`
			Author  string `json:"author"`
			At      string `json:"at"`
		} `json:"versions"`
	}
	res = do(http.MethodGet, base+"/1/versions", "")
	if res.Code != http.StatusOK {
		t.Fatalf("versions = %d %s", res.Code, res.Body)
	}
	decode(res, &versions)
	if len(versions.Versions) != 4 || versions.Versions[3].Status != "superseded" || versions.Versions[0].At == "" {
		t.Fatalf("versions = %+v", versions)
	}
}
