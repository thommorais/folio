package services_test

import (
	"context"
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
	"folio/folio-core/services"
)

type feedbackFixture struct {
	repo     *fakeFeedback
	issues   *fakeIssues
	svc      *services.FeedbackService
	owner    ports.Actor
	editor   ports.Actor
	viewer   ports.Actor
	stranger ports.Actor
}

func newFeedbackFixture(t *testing.T) *feedbackFixture {
	t.Helper()
	projects := newFakeProjects()
	projects.items["p001"] = domain.Project{ID: "p001", Slug: "api", Name: "API", Members: []domain.Member{
		{UserID: "u-owner", Role: domain.RoleOwner},
		{UserID: "u-editor", Role: domain.RoleEditor},
		{UserID: "u-viewer", Role: domain.RoleViewer},
	}}
	sites := &fakeSites{items: map[string]domain.ProjectSite{
		"app.acme.test": {ID: "s001", ProjectID: "p001", Host: "app.acme.test"},
	}}
	repo := &fakeFeedback{}
	guard := services.NewProjectGuard(projects)
	clock := &fakeClock{now: testNow}
	issues := newFakeIssues()
	issueSvc := services.NewIssueService(issues, newFakePlans(), newFakeEntries(), guard, clock, &seqIDs{prefix: "is"}, nopLogger{})
	svc := services.NewFeedbackService(repo, sites, issueSvc, guard, clock, &seqIDs{prefix: "fb"}, nopLogger{})
	return &feedbackFixture{
		repo: repo, issues: issues, svc: svc,
		owner:    ports.Actor{UserID: "u-owner"},
		editor:   ports.Actor{UserID: "u-editor"},
		viewer:   ports.Actor{UserID: "u-viewer"},
		stranger: ports.Actor{UserID: "u-stranger"},
	}
}

func draftThread(widgetID string) domain.FeedbackThread {
	return domain.FeedbackThread{
		WidgetID: widgetID,
		Host:     "https://APP.acme.test:8443/settings",
		Anchor:   domain.FeedbackAnchor{XPath: "/html/body", OffsetX: 0.5, OffsetY: 0.5, Page: "/settings"},
		Messages: []domain.FeedbackMessage{{WidgetID: widgetID + "-m1", Content: "The save button is hidden.", CreatedMs: 10}},
	}
}

func TestAViewerCreatesAThreadAndTheServiceStampsIt(t *testing.T) {
	f := newFeedbackFixture(t)
	draft := draftThread("t1")
	draft.ProjectID = "p999"
	draft.Author = "u-someone"
	draft.Status = domain.FeedbackDismissed
	draft.IssueID = "is999"
	draft.Messages[0].Author = "u-someone"

	got, err := f.svc.CreateFeedbackThread(context.Background(), f.viewer, draft)
	if err != nil {
		t.Fatal(err)
	}

	if got.ID == "" || got.ProjectID != "p001" || got.Host != "app.acme.test" || got.Author != "u-viewer" ||
		got.Status != domain.FeedbackOpen || got.IssueID != "" || got.CreatedMs != 10 {
		t.Fatalf("thread %+v", got)
	}
	m := got.Messages[0]
	if m.ID == "" || m.ThreadID != got.ID || m.ProjectID != "p001" || m.Author != "u-viewer" {
		t.Fatalf("message %+v", m)
	}
}

func TestAThreadFromAnUnknownHostIsRefused(t *testing.T) {
	f := newFeedbackFixture(t)
	draft := draftThread("t1")
	draft.Host = "elsewhere.test"

	_, err := f.svc.CreateFeedbackThread(context.Background(), f.viewer, draft)

	var invalid domain.ValidationError
	if !errors.As(err, &invalid) || invalid.Field != "host" {
		t.Fatalf("err %v", err)
	}
}

func TestAStrangerCannotWriteOrReadFeedback(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	if _, err := f.svc.CreateFeedbackThread(ctx, f.owner, draftThread("t1")); err != nil {
		t.Fatal(err)
	}

	if _, err := f.svc.CreateFeedbackThread(ctx, f.stranger, draftThread("t2")); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("create: %v", err)
	}
	if _, err := f.svc.LoadFeedback(ctx, f.stranger, "app.acme.test", "/settings"); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("load: %v", err)
	}
	if _, err := f.svc.SetFeedbackThreadResolved(ctx, f.stranger, "t1", true); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("resolve: %v", err)
	}
	if err := f.svc.DeleteFeedbackThread(ctx, f.stranger, "t1"); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("delete: %v", err)
	}
	if _, err := f.svc.AddFeedbackMessage(ctx, f.stranger, "t1", domain.FeedbackMessage{WidgetID: "m9", Content: "hi", CreatedMs: 1}); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("message: %v", err)
	}
}

func TestLoadReturnsTheThreadsOfOnePage(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	other := draftThread("t2")
	other.Anchor.Page = "/pricing"
	for _, d := range []domain.FeedbackThread{draftThread("t1"), other} {
		if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, d); err != nil {
			t.Fatal(err)
		}
	}

	page, err := f.svc.LoadFeedback(ctx, f.viewer, "https://app.acme.test/", "/settings")

	if err != nil || len(page.Threads) != 1 || page.Threads[0].WidgetID != "t1" {
		t.Fatalf("page %+v err %v", page, err)
	}
}

func TestResolveMoveAndReopen(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, draftThread("t1")); err != nil {
		t.Fatal(err)
	}

	resolved, err := f.svc.SetFeedbackThreadResolved(ctx, f.viewer, "t1", true)
	if err != nil || resolved.Status != domain.FeedbackResolved || resolved.UpdatedMs != testNow.UnixMilli() {
		t.Fatalf("resolved %+v err %v", resolved, err)
	}
	reopened, err := f.svc.SetFeedbackThreadResolved(ctx, f.viewer, "t1", false)
	if err != nil || reopened.Status != domain.FeedbackOpen {
		t.Fatalf("reopened %+v err %v", reopened, err)
	}

	anchor := domain.FeedbackAnchor{XPath: "/html/body/footer", OffsetX: 0.1, OffsetY: 0.9, Page: "/settings"}
	moved, err := f.svc.MoveFeedbackThread(ctx, f.viewer, "t1", anchor)
	if err != nil || moved.Anchor != anchor || len(moved.Messages) != 1 {
		t.Fatalf("moved %+v err %v", moved, err)
	}
	if _, err := f.svc.MoveFeedbackThread(ctx, f.viewer, "t1", domain.FeedbackAnchor{Page: "/settings"}); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("bad anchor: %v", err)
	}
	if _, err := f.svc.SetFeedbackThreadResolved(ctx, f.viewer, "missing", true); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("missing: %v", err)
	}
}

func TestMessagesAreStampedAndStayInTheirThread(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	for _, id := range []string{"t1", "t2"} {
		if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, draftThread(id)); err != nil {
			t.Fatal(err)
		}
	}

	m, err := f.svc.AddFeedbackMessage(ctx, f.owner, "t1", domain.FeedbackMessage{WidgetID: "m2", Author: "u-someone", Content: "Fixed on staging.", CreatedMs: 20})
	if err != nil || m.Author != "u-owner" || m.ProjectID != "p001" || m.ID == "" {
		t.Fatalf("message %+v err %v", m, err)
	}
	if _, err := f.svc.AddFeedbackMessage(ctx, f.owner, "t1", domain.FeedbackMessage{WidgetID: "m3", CreatedMs: 20}); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("empty message: %v", err)
	}

	if err := f.svc.DeleteFeedbackMessage(ctx, f.viewer, "t2", "m2"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("delete from the wrong thread: %v", err)
	}
	if err := f.svc.DeleteFeedbackMessage(ctx, f.viewer, "t1", "m2"); err != nil {
		t.Fatal(err)
	}
	thread, _ := f.repo.ThreadByWidgetID(ctx, "t1")
	if len(thread.Messages) != 1 {
		t.Fatalf("messages %+v", thread.Messages)
	}
}

func TestDeletingAThreadRemovesIt(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, draftThread("t1")); err != nil {
		t.Fatal(err)
	}

	if err := f.svc.DeleteFeedbackThread(ctx, f.viewer, "t1"); err != nil {
		t.Fatal(err)
	}
	if _, err := f.repo.ThreadByWidgetID(ctx, "t1"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("thread still there: %v", err)
	}
}

func draftDoc(widgetID string) domain.FeedbackDoc {
	return domain.FeedbackDoc{
		WidgetID:  widgetID,
		Host:      "app.acme.test",
		Anchor:    domain.FeedbackAnchor{XPath: "/html/body/h1", OffsetX: 0.5, OffsetY: 0.5, Page: "/settings"},
		Content:   "Settings title",
		CreatedMs: 30,
	}
}

func TestAViewerCreatesADocAndTheServiceStampsIt(t *testing.T) {
	f := newFeedbackFixture(t)
	draft := draftDoc("d1")
	draft.ProjectID = "p999"
	draft.Author = "u-someone"
	draft.Status = domain.FeedbackDismissed
	draft.Corrections = []domain.FeedbackCorrection{{WidgetID: "c0", Content: "smuggled", Status: domain.CorrectionAccepted, CreatedMs: 1}}

	got, err := f.svc.CreateFeedbackDoc(context.Background(), f.viewer, draft)

	if err != nil || got.ID == "" || got.ProjectID != "p001" || got.Author != "u-viewer" || got.Status != domain.FeedbackOpen || len(got.Corrections) != 0 {
		t.Fatalf("doc %+v err %v", got, err)
	}
	if _, err := f.svc.CreateFeedbackDoc(context.Background(), f.stranger, draftDoc("d2")); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("stranger: %v", err)
	}
}

func TestLoadReturnsTheDocsOfOnePage(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	other := draftDoc("d2")
	other.Anchor.Page = "/pricing"
	for _, d := range []domain.FeedbackDoc{draftDoc("d1"), other} {
		if _, err := f.svc.CreateFeedbackDoc(ctx, f.viewer, d); err != nil {
			t.Fatal(err)
		}
	}

	page, err := f.svc.LoadFeedback(ctx, f.viewer, "app.acme.test", "/settings")

	if err != nil || len(page.Docs) != 1 || page.Docs[0].WidgetID != "d1" {
		t.Fatalf("page %+v err %v", page, err)
	}
}

func TestDocsMoveAndCorrectionsFollowTheirLifecycle(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	if _, err := f.svc.CreateFeedbackDoc(ctx, f.viewer, draftDoc("d1")); err != nil {
		t.Fatal(err)
	}
	if _, err := f.svc.CreateFeedbackDoc(ctx, f.viewer, draftDoc("d2")); err != nil {
		t.Fatal(err)
	}

	anchor := domain.FeedbackAnchor{XPath: "/html/body/h2", OffsetX: 0.2, OffsetY: 0.2, Page: "/settings"}
	if moved, err := f.svc.MoveFeedbackDoc(ctx, f.viewer, "d1", anchor); err != nil || moved.Anchor != anchor {
		t.Fatalf("moved %+v err %v", moved, err)
	}

	c, err := f.svc.AddFeedbackCorrection(ctx, f.viewer, "d1", domain.FeedbackCorrection{WidgetID: "c1", Content: "Account settings", Status: domain.CorrectionAccepted, CreatedMs: 40})
	if err != nil || c.Status != domain.CorrectionPending || c.Author != "u-viewer" || c.DocID == "" || c.ProjectID != "p001" {
		t.Fatalf("correction %+v err %v", c, err)
	}
	accepted, err := f.svc.SetFeedbackCorrectionStatus(ctx, f.owner, "d1", "c1", domain.CorrectionAccepted)
	if err != nil || accepted.Status != domain.CorrectionAccepted || accepted.UpdatedMs != testNow.UnixMilli() {
		t.Fatalf("accepted %+v err %v", accepted, err)
	}
	if _, err := f.svc.SetFeedbackCorrectionStatus(ctx, f.owner, "d1", "c1", "rejected"); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("unknown status: %v", err)
	}
	if err := f.svc.DeleteFeedbackCorrection(ctx, f.viewer, "d2", "c1"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("delete from the wrong doc: %v", err)
	}
	if err := f.svc.DeleteFeedbackCorrection(ctx, f.viewer, "d1", "c1"); err != nil {
		t.Fatal(err)
	}
	if err := f.svc.DeleteFeedbackDoc(ctx, f.viewer, "d1"); err != nil {
		t.Fatal(err)
	}
	if _, err := f.repo.DocByWidgetID(ctx, "d1"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("doc still there: %v", err)
	}
}

func TestOwnersManageSitesAndAnyRoleListsThem(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()

	site, err := f.svc.AddProjectSite(ctx, f.owner, "p001", "https://Staging.Acme.test:8443/")
	if err != nil || site.Host != "staging.acme.test" || site.ProjectID != "p001" || site.ID == "" {
		t.Fatalf("site %+v err %v", site, err)
	}
	if _, err := f.svc.AddProjectSite(ctx, f.viewer, "p001", "other.acme.test"); !errors.Is(err, domain.ErrForbidden) {
		t.Fatalf("viewer add: %v", err)
	}
	if _, err := f.svc.AddProjectSite(ctx, f.owner, "p001", "app.acme.test"); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("taken host: %v", err)
	}
	if _, err := f.svc.AddProjectSite(ctx, f.owner, "p001", "bad host"); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("bad host: %v", err)
	}

	sites, err := f.svc.ListProjectSites(ctx, f.viewer, "p001")
	if err != nil || len(sites) != 2 {
		t.Fatalf("sites %+v err %v", sites, err)
	}
	if _, err := f.svc.ListProjectSites(ctx, f.stranger, "p001"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("stranger list: %v", err)
	}

	if err := f.svc.RemoveProjectSite(ctx, f.viewer, "p001", "staging.acme.test"); !errors.Is(err, domain.ErrForbidden) {
		t.Fatalf("viewer remove: %v", err)
	}
	if err := f.svc.RemoveProjectSite(ctx, f.owner, "p001", "STAGING.acme.test"); err != nil {
		t.Fatal(err)
	}
	if err := f.svc.RemoveProjectSite(ctx, f.owner, "p001", "staging.acme.test"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("removed twice: %v", err)
	}
}

func TestTheProjectListShowsEveryPageNewestFirstWithoutDismissed(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	older, newer := draftThread("t1"), draftThread("t2")
	newer.Anchor.Page = "/pricing"
	newer.Messages[0].CreatedMs = 50
	for _, d := range []domain.FeedbackThread{older, newer, draftThread("t3")} {
		if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, d); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := f.svc.CreateFeedbackDoc(ctx, f.viewer, draftDoc("d1")); err != nil {
		t.Fatal(err)
	}
	if _, err := f.svc.DismissFeedbackThread(ctx, f.editor, "t3"); err != nil {
		t.Fatal(err)
	}

	page, err := f.svc.ListProjectFeedback(ctx, f.viewer, "p001", false)
	if err != nil || len(page.Threads) != 2 || page.Threads[0].WidgetID != "t2" || len(page.Docs) != 1 {
		t.Fatalf("page %+v err %v", page, err)
	}
	all, err := f.svc.ListProjectFeedback(ctx, f.viewer, "p001", true)
	if err != nil || len(all.Threads) != 3 {
		t.Fatalf("all %+v err %v", all, err)
	}
	if _, err := f.svc.ListProjectFeedback(ctx, f.stranger, "p001", false); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("stranger: %v", err)
	}
}

func TestEditorsDismissFeedback(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, draftThread("t1")); err != nil {
		t.Fatal(err)
	}
	if _, err := f.svc.CreateFeedbackDoc(ctx, f.viewer, draftDoc("d1")); err != nil {
		t.Fatal(err)
	}

	if _, err := f.svc.DismissFeedbackThread(ctx, f.viewer, "t1"); !errors.Is(err, domain.ErrForbidden) {
		t.Fatalf("viewer: %v", err)
	}
	thread, err := f.svc.DismissFeedbackThread(ctx, f.editor, "t1")
	if err != nil || thread.Status != domain.FeedbackDismissed {
		t.Fatalf("thread %+v err %v", thread, err)
	}
	doc, err := f.svc.DismissFeedbackDoc(ctx, f.editor, "d1")
	if err != nil || doc.Status != domain.FeedbackDismissed {
		t.Fatalf("doc %+v err %v", doc, err)
	}
}

func TestEditorsTurnFeedbackIntoOneTicket(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()
	if _, err := f.svc.CreateFeedbackThread(ctx, f.viewer, draftThread("t1")); err != nil {
		t.Fatal(err)
	}
	if _, err := f.svc.CreateFeedbackDoc(ctx, f.viewer, draftDoc("d1")); err != nil {
		t.Fatal(err)
	}

	if _, err := f.svc.CreateTicketFromThread(ctx, f.viewer, "t1"); !errors.Is(err, domain.ErrForbidden) {
		t.Fatalf("viewer: %v", err)
	}
	issue, err := f.svc.CreateTicketFromThread(ctx, f.editor, "t1")
	if err != nil || issue.ProjectID != "p001" || issue.Title != "The save button is hidden." || issue.Kind != domain.IssueTicket {
		t.Fatalf("issue %+v err %v", issue, err)
	}
	thread, _ := f.repo.ThreadByWidgetID(ctx, "t1")
	if thread.IssueID != issue.ID {
		t.Fatalf("thread links %q, want %q", thread.IssueID, issue.ID)
	}
	if _, err := f.svc.CreateTicketFromThread(ctx, f.editor, "t1"); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("second ticket: %v", err)
	}

	docIssue, err := f.svc.CreateTicketFromDoc(ctx, f.editor, "d1")
	if err != nil || docIssue.Title != "Settings title" {
		t.Fatalf("doc issue %+v err %v", docIssue, err)
	}
	if doc, _ := f.repo.DocByWidgetID(ctx, "d1"); doc.IssueID != docIssue.ID {
		t.Fatalf("doc links %q", doc.IssueID)
	}
}

func TestAnyRoleListsTheMembersOfTheSiteProject(t *testing.T) {
	f := newFeedbackFixture(t)
	ctx := context.Background()

	members, err := f.svc.ListFeedbackMembers(ctx, f.viewer, "https://APP.acme.test/settings")

	if err != nil || len(members) != 3 || members[0].UserID != "u-owner" {
		t.Fatalf("members %+v err %v", members, err)
	}
	if _, err := f.svc.ListFeedbackMembers(ctx, f.stranger, "app.acme.test"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("stranger err %v", err)
	}
	if _, err := f.svc.ListFeedbackMembers(ctx, f.viewer, "unknown.acme.test"); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("unknown host err %v", err)
	}
}
