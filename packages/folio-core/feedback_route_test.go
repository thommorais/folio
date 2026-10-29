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
)

type feedbackAPI struct {
	t     *testing.T
	mux   http.Handler
	owner string
}

func (a feedbackAPI) do(token, method, path, body string) *httptest.ResponseRecorder {
	a.t.Helper()
	req := httptest.NewRequest(method, path, strings.NewReader(body))
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Authorization", token)
	rec := httptest.NewRecorder()
	a.mux.ServeHTTP(rec, req)
	return rec
}

func newFeedbackAPI(t *testing.T) (feedbackAPI, string, string) {
	t.Helper()
	dir, err := os.MkdirTemp("", "folio-feedback")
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
	viewer := record(t, app, pb.ColUsers, map[string]any{"email": "viewer@test.local", "password": "password12345", "verified": true})
	stranger := record(t, app, pb.ColUsers, map[string]any{"email": "stranger@test.local", "password": "password12345", "verified": true})
	client := record(t, app, pb.ColClients, map[string]any{"slug": "acme", "name": "Acme"})
	dom := record(t, app, pb.ColDomains, map[string]any{"client": client.Id, "slug": "web", "name": "Web"})
	project := record(t, app, pb.ColProjects, map[string]any{"slug": "redesign", "name": "Redesign", "domain": dom.Id})
	record(t, app, pb.ColProjectGrants, map[string]any{"project": project.Id, "user": owner.Id, "role": "owner"})
	record(t, app, pb.ColProjectGrants, map[string]any{"project": project.Id, "user": viewer.Id, "role": "viewer"})
	record(t, app, pb.ColProjectSites, map[string]any{"project": project.Id, "host": "app.acme.test"})

	router, err := apis.NewRouter(app)
	if err != nil {
		t.Fatal(err)
	}
	httpapi.New(folio.New(app, nil).Deps()).Mount(&core.ServeEvent{App: app, Router: router})
	mux, err := router.BuildMux()
	if err != nil {
		t.Fatal(err)
	}
	viewerToken, err := viewer.NewAuthToken()
	if err != nil {
		t.Fatal(err)
	}
	strangerToken, err := stranger.NewAuthToken()
	if err != nil {
		t.Fatal(err)
	}
	ownerToken, err := owner.NewAuthToken()
	if err != nil {
		t.Fatal(err)
	}
	return feedbackAPI{t: t, mux: mux, owner: ownerToken}, viewerToken, strangerToken
}

type threadView struct {
	ID     string `json:"id"`
	Anchor struct {
		XPath       string             `json:"xpath"`
		OffsetRatio map[string]float64 `json:"offsetRatio"`
		Page        string             `json:"page"`
	} `json:"anchor"`
	Messages []struct {
		ID        string `json:"id"`
		Author    string `json:"author"`
		Content   string `json:"content"`
		Timestamp int64  `json:"timestamp"`
	} `json:"messages"`
	Resolved  bool   `json:"resolved"`
	Status    string `json:"status"`
	CreatedAt int64  `json:"createdAt"`
}

type docView struct {
	ID          string `json:"id"`
	Content     string `json:"content"`
	Corrections []struct {
		ID     string `json:"id"`
		Status string `json:"status"`
	} `json:"corrections"`
}

func decodeInto(t *testing.T, res *httptest.ResponseRecorder, into any) {
	t.Helper()
	if err := json.Unmarshal(res.Body.Bytes(), into); err != nil {
		t.Fatalf("decode %s: %v", res.Body, err)
	}
}

func TestTheWidgetRunsThreadsOverTheAPI(t *testing.T) {
	api, viewer, _ := newFeedbackAPI(t)
	load := "/api/folio/feedback?host=https%3A%2F%2Fapp.acme.test&page=%2Fsettings"

	res := api.do(viewer, http.MethodPost, "/api/folio/feedback/threads",
		`{"id":"t1","host":"app.acme.test","createdAt":10,"anchor":{"xpath":"/html/body","offsetRatio":{"x":0.5,"y":0.25},"page":"/settings"},`+
			`"messages":[{"id":"m1","content":"The save button is hidden.","timestamp":10}]}`)
	if res.Code != http.StatusCreated {
		t.Fatalf("create thread = %d %s", res.Code, res.Body)
	}
	var created threadView
	decodeInto(t, res, &created)
	if created.ID != "t1" || created.Anchor.OffsetRatio["y"] != 0.25 || len(created.Messages) != 1 || created.Messages[0].Author == "" || created.Resolved {
		t.Fatalf("created %+v", created)
	}

	if res := api.do(viewer, http.MethodPatch, "/api/folio/feedback/threads/t1", `{"resolved":true}`); res.Code != http.StatusOK {
		t.Fatalf("resolve = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodPatch, "/api/folio/feedback/threads/t1",
		`{"anchor":{"xpath":"/html/body/footer","offsetRatio":{"x":0.1,"y":0.9},"page":"/settings"}}`); res.Code != http.StatusOK {
		t.Fatalf("move = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodPost, "/api/folio/feedback/threads/t1/messages", `{"id":"m2","content":"Fixed.","timestamp":20}`); res.Code != http.StatusCreated {
		t.Fatalf("message = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodDelete, "/api/folio/feedback/threads/t1/messages/m1", ""); res.Code != http.StatusNoContent {
		t.Fatalf("delete message = %d %s", res.Code, res.Body)
	}

	res = api.do(viewer, http.MethodGet, load, "")
	if res.Code != http.StatusOK {
		t.Fatalf("load = %d %s", res.Code, res.Body)
	}
	var page struct {
		Threads []threadView `json:"threads"`
		Docs    []docView    `json:"docs"`
	}
	decodeInto(t, res, &page)
	if len(page.Threads) != 1 || !page.Threads[0].Resolved || page.Threads[0].Status != "resolved" ||
		page.Threads[0].Anchor.XPath != "/html/body/footer" || len(page.Threads[0].Messages) != 1 || page.Threads[0].Messages[0].ID != "m2" {
		t.Fatalf("page %+v", page)
	}
	if page.Docs == nil {
		t.Fatal("docs is null, want an empty list")
	}

	if res := api.do(viewer, http.MethodDelete, "/api/folio/feedback/threads/t1", ""); res.Code != http.StatusNoContent {
		t.Fatalf("delete thread = %d %s", res.Code, res.Body)
	}
}

func TestTheWidgetRunsDocsOverTheAPI(t *testing.T) {
	api, viewer, _ := newFeedbackAPI(t)

	res := api.do(viewer, http.MethodPost, "/api/folio/feedback/docs",
		`{"id":"d1","host":"app.acme.test","createdAt":30,"content":"Settings","anchor":{"xpath":"/html/body/h1","offsetRatio":{"x":0.5,"y":0.5},"page":"/settings"}}`)
	if res.Code != http.StatusCreated {
		t.Fatalf("create doc = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodPost, "/api/folio/feedback/docs/d1/corrections", `{"id":"c1","content":"Account settings","timestamp":40}`); res.Code != http.StatusCreated {
		t.Fatalf("correction = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodPatch, "/api/folio/feedback/docs/d1/corrections/c1", `{"status":"accepted"}`); res.Code != http.StatusOK {
		t.Fatalf("accept = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodPatch, "/api/folio/feedback/docs/d1",
		`{"anchor":{"xpath":"/html/body/h2","offsetRatio":{"x":0.5,"y":0.5},"page":"/settings"}}`); res.Code != http.StatusOK {
		t.Fatalf("move doc = %d %s", res.Code, res.Body)
	}

	res = api.do(viewer, http.MethodGet, "/api/folio/feedback?host=app.acme.test&page=%2Fsettings", "")
	var page struct {
		Docs []docView `json:"docs"`
	}
	decodeInto(t, res, &page)
	if len(page.Docs) != 1 || page.Docs[0].ID != "d1" || len(page.Docs[0].Corrections) != 1 || page.Docs[0].Corrections[0].Status != "accepted" {
		t.Fatalf("page %s", res.Body)
	}

	if res := api.do(viewer, http.MethodDelete, "/api/folio/feedback/docs/d1/corrections/c1", ""); res.Code != http.StatusNoContent {
		t.Fatalf("delete correction = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodDelete, "/api/folio/feedback/docs/d1", ""); res.Code != http.StatusNoContent {
		t.Fatalf("delete doc = %d %s", res.Code, res.Body)
	}
}

func TestFeedbackRefusesAnUnknownHostAndAStranger(t *testing.T) {
	api, viewer, stranger := newFeedbackAPI(t)
	thread := `{"id":"t1","host":"%s","createdAt":10,"anchor":{"xpath":"/html/body","offsetRatio":{"x":0.5,"y":0.5},"page":"/"},` +
		`"messages":[{"id":"m1","content":"hi","timestamp":10}]}`

	res := api.do(viewer, http.MethodPost, "/api/folio/feedback/threads", strings.Replace(thread, "%s", "elsewhere.test", 1))
	var body struct {
		Message string `json:"message"`
	}
	decodeInto(t, res, &body)
	if res.Code != http.StatusBadRequest || !strings.Contains(body.Message, "not registered to a project") {
		t.Fatalf("unknown host = %d %s", res.Code, res.Body)
	}

	if res := api.do(stranger, http.MethodPost, "/api/folio/feedback/threads", strings.Replace(thread, "%s", "app.acme.test", 1)); res.Code != http.StatusNotFound {
		t.Fatalf("stranger = %d %s", res.Code, res.Body)
	}
	if res := api.do("", http.MethodGet, "/api/folio/feedback?host=app.acme.test&page=%2F", ""); res.Code != http.StatusUnauthorized {
		t.Fatalf("anonymous = %d %s", res.Code, res.Body)
	}
}

func TestOwnersManageSitesOverTheAPI(t *testing.T) {
	api, viewer, _ := newFeedbackAPI(t)
	owner := api.owner
	path := "/api/folio/projects/acme%2Fweb%2Fredesign/sites"

	res := api.do(owner, http.MethodPost, path, `{"host":"https://Staging.Acme.test/"}`)
	if res.Code != http.StatusCreated || !strings.Contains(res.Body.String(), `"host":"staging.acme.test"`) {
		t.Fatalf("add = %d %s", res.Code, res.Body)
	}
	if res := api.do(owner, http.MethodPost, path, `{"host":"app.acme.test"}`); res.Code != http.StatusConflict {
		t.Fatalf("taken = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodPost, path, `{"host":"other.acme.test"}`); res.Code != http.StatusForbidden {
		t.Fatalf("viewer add = %d %s", res.Code, res.Body)
	}

	res = api.do(viewer, http.MethodGet, path, "")
	var listed struct {
		Sites []struct {
			Host string `json:"host"`
		} `json:"sites"`
	}
	decodeInto(t, res, &listed)
	if res.Code != http.StatusOK || len(listed.Sites) != 2 || listed.Sites[0].Host != "app.acme.test" {
		t.Fatalf("list = %d %s", res.Code, res.Body)
	}

	if res := api.do(owner, http.MethodDelete, path+"/staging.acme.test", ""); res.Code != http.StatusNoContent {
		t.Fatalf("remove = %d %s", res.Code, res.Body)
	}
}

func TestTheFeedbackTabListsDismissesAndMakesTickets(t *testing.T) {
	api, viewer, _ := newFeedbackAPI(t)
	owner := api.owner
	for _, id := range []string{"t1", "t2"} {
		res := api.do(viewer, http.MethodPost, "/api/folio/feedback/threads",
			`{"id":"`+id+`","host":"app.acme.test","createdAt":10,"anchor":{"xpath":"/html/body","offsetRatio":{"x":0.5,"y":0.5},"page":"/settings"},`+
				`"messages":[{"id":"`+id+`-m1","content":"The save button is hidden.","timestamp":10}]}`)
		if res.Code != http.StatusCreated {
			t.Fatalf("create %s = %d %s", id, res.Code, res.Body)
		}
	}
	project := "/api/folio/projects/acme%2Fweb%2Fredesign/feedback"

	if res := api.do(viewer, http.MethodPost, "/api/folio/feedback/threads/t2/dismiss", ""); res.Code != http.StatusForbidden {
		t.Fatalf("viewer dismiss = %d %s", res.Code, res.Body)
	}
	if res := api.do(owner, http.MethodPost, "/api/folio/feedback/threads/t2/dismiss", ""); res.Code != http.StatusOK {
		t.Fatalf("dismiss = %d %s", res.Code, res.Body)
	}
	res := api.do(owner, http.MethodPost, "/api/folio/feedback/threads/t1/ticket", "")
	if res.Code != http.StatusCreated {
		t.Fatalf("ticket = %d %s", res.Code, res.Body)
	}
	var issue struct {
		ID    string `json:"id"`
		Slug  string `json:"slug"`
		Title string `json:"title"`
	}
	decodeInto(t, res, &issue)
	if issue.ID == "" || issue.Slug == "" || issue.Title != "The save button is hidden." {
		t.Fatalf("issue %s", res.Body)
	}
	if res := api.do(owner, http.MethodPost, "/api/folio/feedback/threads/t1/ticket", ""); res.Code != http.StatusConflict {
		t.Fatalf("second ticket = %d %s", res.Code, res.Body)
	}

	res = api.do(viewer, http.MethodGet, project, "")
	var page struct {
		Threads []struct {
			ID      string `json:"id"`
			Host    string `json:"host"`
			IssueID string `json:"issueId"`
		} `json:"threads"`
		Docs []docView `json:"docs"`
	}
	decodeInto(t, res, &page)
	if res.Code != http.StatusOK || len(page.Threads) != 1 || page.Threads[0].ID != "t1" || page.Threads[0].Host != "app.acme.test" || page.Threads[0].IssueID != issue.ID {
		t.Fatalf("list = %d %s", res.Code, res.Body)
	}
	if res := api.do(viewer, http.MethodGet, project+"?dismissed=1", ""); !strings.Contains(res.Body.String(), `"id":"t2"`) {
		t.Fatalf("list with dismissed = %d %s", res.Code, res.Body)
	}
}

func TestTheWidgetListsTheMembersOfASite(t *testing.T) {
	api, viewer, stranger := newFeedbackAPI(t)

	res := api.do(viewer, http.MethodGet, "/api/folio/feedback/members?host=app.acme.test", "")
	var body struct {
		Members []struct {
			ID   string `json:"id"`
			Name string `json:"name"`
		} `json:"members"`
	}
	decodeInto(t, res, &body)
	if res.Code != http.StatusOK || len(body.Members) != 2 {
		t.Fatalf("members = %d %s", res.Code, res.Body)
	}
	names := map[string]bool{}
	for _, m := range body.Members {
		if m.ID == "" {
			t.Fatalf("member without id: %s", res.Body)
		}
		names[m.Name] = true
	}
	if !names["owner@test.local"] || !names["viewer@test.local"] {
		t.Fatalf("names %s", res.Body)
	}

	if res := api.do(stranger, http.MethodGet, "/api/folio/feedback/members?host=app.acme.test", ""); res.Code != http.StatusNotFound {
		t.Fatalf("stranger = %d %s", res.Code, res.Body)
	}
}
