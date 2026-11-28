package pb_test

import (
	"errors"
	"testing"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
)

func aStoredThread(s scenario, widgetID, page string) domain.FeedbackThread {
	project := domain.ProjectID(s.project.Id)
	return domain.FeedbackThread{
		ProjectID: project, WidgetID: widgetID, Host: "app.acme.test",
		Anchor: domain.FeedbackAnchor{XPath: "/html/body", OffsetX: 0.25, OffsetY: 0.75, Page: page},
		Status: domain.FeedbackOpen, Author: domain.UserID(s.viewer.Id), CreatedMs: 10,
		Messages: []domain.FeedbackMessage{{
			ProjectID: project, WidgetID: widgetID + "-m1", Author: domain.UserID(s.viewer.Id),
			Content: "The save button is hidden.", CreatedMs: 10,
		}},
	}
}

func TestProjectSitesResolveByHost(t *testing.T) {
	s := setup(t)
	newRecord(t, s.app, pb.ColProjectSites, map[string]any{"project": s.project.Id, "host": "app.acme.test"})
	sites := pb.NewProjectSiteRepository(s.app)

	site, err := sites.ByHost(t.Context(), "app.acme.test")
	if err != nil || site.ProjectID != domain.ProjectID(s.project.Id) || site.Host != "app.acme.test" || site.ID == "" {
		t.Fatalf("site %+v err %v", site, err)
	}
	if _, err := sites.ByHost(t.Context(), "elsewhere.test"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("unknown host: %v", err)
	}
}

func TestAThreadRoundTripsWithItsMessages(t *testing.T) {
	s := setup(t)
	repo := pb.NewFeedbackRepository(s.app)

	created, err := repo.CreateThread(t.Context(), aStoredThread(s, "t1", "/settings"))
	if err != nil {
		t.Fatal(err)
	}
	if _, err := repo.CreateThread(t.Context(), aStoredThread(s, "t2", "/pricing")); err != nil {
		t.Fatal(err)
	}

	got, err := repo.ThreadByWidgetID(t.Context(), "t1")
	if err != nil {
		t.Fatal(err)
	}
	if got.ID != created.ID || got.Anchor != created.Anchor || got.Host != "app.acme.test" || got.Status != domain.FeedbackOpen ||
		got.Author != domain.UserID(s.viewer.Id) || got.CreatedMs != 10 || len(got.Messages) != 1 {
		t.Fatalf("thread %+v", got)
	}
	m := got.Messages[0]
	if m.ID == "" || m.ThreadID != got.ID || m.WidgetID != "t1-m1" || m.Content != "The save button is hidden." || m.Author != domain.UserID(s.viewer.Id) {
		t.Fatalf("message %+v", m)
	}

	listed, err := repo.ListThreads(t.Context(), domain.ProjectID(s.project.Id), "app.acme.test", "/settings")
	if err != nil || len(listed) != 1 || listed[0].WidgetID != "t1" || len(listed[0].Messages) != 1 {
		t.Fatalf("listed %+v err %v", listed, err)
	}
}

func TestATakenWidgetIDIsAConflict(t *testing.T) {
	s := setup(t)
	repo := pb.NewFeedbackRepository(s.app)
	if _, err := repo.CreateThread(t.Context(), aStoredThread(s, "t1", "/settings")); err != nil {
		t.Fatal(err)
	}

	if _, err := repo.CreateThread(t.Context(), aStoredThread(s, "t1", "/settings")); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("thread: %v", err)
	}
	reused := aStoredThread(s, "t2", "/settings")
	reused.Messages[0].WidgetID = "t1-m1"
	if _, err := repo.CreateThread(t.Context(), reused); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("message: %v", err)
	}
	if _, err := repo.ThreadByWidgetID(t.Context(), "t2"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("a thread with a conflicting message was saved: %v", err)
	}
}

func TestThreadUpdatesMessagesAndDeletes(t *testing.T) {
	s := setup(t)
	repo := pb.NewFeedbackRepository(s.app)
	thread, err := repo.CreateThread(t.Context(), aStoredThread(s, "t1", "/settings"))
	if err != nil {
		t.Fatal(err)
	}

	thread.Status = domain.FeedbackResolved
	thread.Anchor.XPath = "/html/body/footer"
	thread.UpdatedMs = 99
	updated, err := repo.UpdateThread(t.Context(), thread)
	if err != nil || updated.Status != domain.FeedbackResolved || updated.Anchor.XPath != "/html/body/footer" || updated.UpdatedMs != 99 || len(updated.Messages) != 1 {
		t.Fatalf("updated %+v err %v", updated, err)
	}

	m, err := repo.AddMessage(t.Context(), domain.FeedbackMessage{
		ProjectID: thread.ProjectID, ThreadID: thread.ID, WidgetID: "m2", Author: domain.UserID(s.owner.Id), Content: "Fixed.", CreatedMs: 20,
	})
	if err != nil || m.ID == "" {
		t.Fatalf("message %+v err %v", m, err)
	}
	if _, err := repo.AddMessage(t.Context(), domain.FeedbackMessage{
		ProjectID: thread.ProjectID, ThreadID: thread.ID, WidgetID: "m2", Content: "Again.", CreatedMs: 21,
	}); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("taken message id: %v", err)
	}
	if err := repo.DeleteMessage(t.Context(), m.ID); err != nil {
		t.Fatal(err)
	}

	if err := repo.DeleteThread(t.Context(), thread.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := repo.ThreadByWidgetID(t.Context(), "t1"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("thread: %v", err)
	}
	left, err := s.app.FindAllRecords(pb.ColFeedbackMessages)
	if err != nil || len(left) != 0 {
		t.Fatalf("messages left %d err %v", len(left), err)
	}
}

func TestADocRoundTripsWithItsCorrections(t *testing.T) {
	s := setup(t)
	repo := pb.NewFeedbackRepository(s.app)
	project := domain.ProjectID(s.project.Id)
	doc, err := repo.CreateDoc(t.Context(), domain.FeedbackDoc{
		ProjectID: project, WidgetID: "d1", Host: "app.acme.test",
		Anchor: domain.FeedbackAnchor{XPath: "/html/body/h1", OffsetX: 0.5, OffsetY: 0.5, Page: "/settings"},
		Status: domain.FeedbackOpen, Author: domain.UserID(s.viewer.Id), Content: "Settings", CreatedMs: 30,
	})
	if err != nil {
		t.Fatal(err)
	}

	c, err := repo.AddCorrection(t.Context(), domain.FeedbackCorrection{
		ProjectID: project, DocID: doc.ID, WidgetID: "c1", Author: domain.UserID(s.viewer.Id),
		Content: "Account settings", Status: domain.CorrectionPending, CreatedMs: 40,
	})
	if err != nil {
		t.Fatal(err)
	}
	c.Status = domain.CorrectionAccepted
	c.UpdatedMs = 50
	if _, err := repo.UpdateCorrection(t.Context(), c); err != nil {
		t.Fatal(err)
	}

	got, err := repo.DocByWidgetID(t.Context(), "d1")
	if err != nil || got.Content != "Settings" || len(got.Corrections) != 1 ||
		got.Corrections[0].Status != domain.CorrectionAccepted || got.Corrections[0].UpdatedMs != 50 {
		t.Fatalf("doc %+v err %v", got, err)
	}
	listed, err := repo.ListDocs(t.Context(), project, "app.acme.test", "/settings")
	if err != nil || len(listed) != 1 {
		t.Fatalf("listed %+v err %v", listed, err)
	}

	got.Anchor.XPath = "/html/body/h2"
	if moved, err := repo.UpdateDoc(t.Context(), got); err != nil || moved.Anchor.XPath != "/html/body/h2" || len(moved.Corrections) != 1 {
		t.Fatalf("moved %+v err %v", moved, err)
	}
	if err := repo.DeleteCorrection(t.Context(), c.ID); err != nil {
		t.Fatal(err)
	}
	if err := repo.DeleteDoc(t.Context(), doc.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := repo.DocByWidgetID(t.Context(), "d1"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("doc: %v", err)
	}
}

func TestProjectSitesAreListedCreatedAndDeleted(t *testing.T) {
	s := setup(t)
	sites := pb.NewProjectSiteRepository(s.app)
	project := domain.ProjectID(s.project.Id)

	for _, host := range []string{"stg.acme.test", "app.acme.test"} {
		if _, err := sites.Create(t.Context(), domain.ProjectSite{ProjectID: project, Host: host}); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := sites.Create(t.Context(), domain.ProjectSite{ProjectID: project, Host: "app.acme.test"}); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("taken host: %v", err)
	}

	listed, err := sites.ListByProject(t.Context(), project)
	if err != nil || len(listed) != 2 || listed[0].Host != "app.acme.test" {
		t.Fatalf("listed %+v err %v", listed, err)
	}
	if err := sites.Delete(t.Context(), listed[0].ID); err != nil {
		t.Fatal(err)
	}
	if _, err := sites.ByHost(t.Context(), "app.acme.test"); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("deleted site: %v", err)
	}
}

func TestTheProjectListsAreNewestFirstAndCanHideDismissed(t *testing.T) {
	s := setup(t)
	repo := pb.NewFeedbackRepository(s.app)
	project := domain.ProjectID(s.project.Id)
	for i, id := range []string{"t1", "t2", "t3"} {
		th := aStoredThread(s, id, "/p"+id)
		th.CreatedMs = int64(10 + i)
		th.Messages[0].CreatedMs = th.CreatedMs
		if id == "t3" {
			th.Status = domain.FeedbackDismissed
		}
		if _, err := repo.CreateThread(t.Context(), th); err != nil {
			t.Fatal(err)
		}
	}
	for i, id := range []string{"d1", "d2"} {
		status := domain.FeedbackOpen
		if id == "d2" {
			status = domain.FeedbackDismissed
		}
		if _, err := repo.CreateDoc(t.Context(), domain.FeedbackDoc{
			ProjectID: project, WidgetID: id, Host: "app.acme.test", Status: status, Content: "c", CreatedMs: int64(20 + i),
			Anchor: domain.FeedbackAnchor{XPath: "/x", OffsetX: 0.5, OffsetY: 0.5, Page: "/"},
		}); err != nil {
			t.Fatal(err)
		}
	}

	threads, err := repo.ListProjectThreads(t.Context(), project, false)
	if err != nil || len(threads) != 2 || threads[0].WidgetID != "t2" || len(threads[0].Messages) != 1 {
		t.Fatalf("threads %+v err %v", threads, err)
	}
	all, err := repo.ListProjectThreads(t.Context(), project, true)
	if err != nil || len(all) != 3 || all[0].WidgetID != "t3" {
		t.Fatalf("all %+v err %v", all, err)
	}
	docs, err := repo.ListProjectDocs(t.Context(), project, false)
	if err != nil || len(docs) != 1 || docs[0].WidgetID != "d1" {
		t.Fatalf("docs %+v err %v", docs, err)
	}
}
