package pb_test

import (
	"testing"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/adapters/pb"
)

type feedbackCast struct {
	site, thread, message, doc, correction *core.Record
}

func castFeedback(t *testing.T, s scenario) feedbackCast {
	t.Helper()
	c := feedbackCast{}
	c.site = newRecord(t, s.app, pb.ColProjectSites, map[string]any{"project": s.project.Id, "host": "app.acme.test"})
	c.thread = newRecord(t, s.app, pb.ColFeedbackThreads, map[string]any{
		"project": s.project.Id, "host": "app.acme.test", "page": "/settings", "widget_id": "t1",
		"anchor": map[string]any{"x": 0.5}, "status": "open", "author": s.viewer.Id, "created_ms": 1,
	})
	c.message = newRecord(t, s.app, pb.ColFeedbackMessages, map[string]any{
		"project": s.project.Id, "thread": c.thread.Id, "widget_id": "m1", "author": s.viewer.Id,
		"content": "The save button is hidden.", "created_ms": 1,
	})
	c.doc = newRecord(t, s.app, pb.ColFeedbackDocs, map[string]any{
		"project": s.project.Id, "host": "app.acme.test", "page": "/pricing", "widget_id": "d1",
		"anchor": map[string]any{"x": 0.1}, "status": "open", "author": s.viewer.Id,
		"content": "Pricing copy", "created_ms": 1,
	})
	c.correction = newRecord(t, s.app, pb.ColFeedbackCorrections, map[string]any{
		"project": s.project.Id, "doc": c.doc.Id, "widget_id": "c1", "author": s.viewer.Id,
		"content": "Say per seat.", "status": "pending", "created_ms": 1,
	})
	return c
}

func canDelete(t *testing.T, app core.App, record, user *core.Record) bool {
	t.Helper()

	ok, err := app.CanAccessRecord(record, info(user, "DELETE"), record.Collection().DeleteRule)
	if err != nil {
		t.Fatalf("delete rule on %s: %v", record.Collection().Name, err)
	}
	return ok
}

func TestAnyProjectRoleReadsAndWritesFeedback(t *testing.T) {
	s := setup(t)
	c := castFeedback(t, s)

	for _, tc := range []struct {
		name  string
		user  *core.Record
		allow bool
	}{
		{"owner", s.owner, true},
		{"editor", s.editor, true},
		{"viewer", s.viewer, true},
		{"stranger", s.stranger, false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			for _, record := range []*core.Record{c.thread, c.message, c.doc, c.correction} {
				name := record.Collection().Name
				if got := canView(t, s.app, record, tc.user); got != tc.allow {
					t.Errorf("read %s = %v, want %v", name, got, tc.allow)
				}
				if got := canUpdate(t, s.app, record, tc.user); got != tc.allow {
					t.Errorf("update %s = %v, want %v", name, got, tc.allow)
				}
				if got := canDelete(t, s.app, record, tc.user); got != tc.allow {
					t.Errorf("delete %s = %v, want %v", name, got, tc.allow)
				}
			}
		})
	}
}

func TestFeedbackIsCreatedWithTheReadRule(t *testing.T) {
	app := newApp(t)

	for _, name := range []string{pb.ColFeedbackThreads, pb.ColFeedbackMessages, pb.ColFeedbackDocs, pb.ColFeedbackCorrections} {
		c, err := app.FindCollectionByNameOrId(name)
		if err != nil {
			t.Fatal(err)
		}
		if c.CreateRule == nil || c.ListRule == nil || *c.CreateRule != *c.ListRule {
			t.Errorf("%s: create rule %v, want the read rule %v", name, c.CreateRule, c.ListRule)
		}
	}
}

func TestEveryRoleSeesTheSitesAndOnlyOwnersChangeThem(t *testing.T) {
	s := setup(t)
	c := castFeedback(t, s)

	for _, tc := range []struct {
		name         string
		user         *core.Record
		read, change bool
	}{
		{"owner", s.owner, true, true},
		{"editor", s.editor, true, false},
		{"viewer", s.viewer, true, false},
		{"stranger", s.stranger, false, false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if got := canView(t, s.app, c.site, tc.user); got != tc.read {
				t.Errorf("read site = %v, want %v", got, tc.read)
			}
			if got := canUpdate(t, s.app, c.site, tc.user); got != tc.change {
				t.Errorf("update site = %v, want %v", got, tc.change)
			}
			if got := canDelete(t, s.app, c.site, tc.user); got != tc.change {
				t.Errorf("delete site = %v, want %v", got, tc.change)
			}
		})
	}

	sites, err := s.app.FindCollectionByNameOrId(pb.ColProjectSites)
	if err != nil {
		t.Fatal(err)
	}
	if sites.CreateRule == nil || *sites.CreateRule != *sites.UpdateRule {
		t.Errorf("site create rule %v, want the owner rule %v", sites.CreateRule, sites.UpdateRule)
	}
}

func TestAHostBelongsToOneProject(t *testing.T) {
	s := setup(t)
	castFeedback(t, s)
	other := newRecord(t, s.app, pb.ColProjects, map[string]any{"slug": "billing", "name": "Billing", "domain": s.domain.Id})

	sites, err := s.app.FindCollectionByNameOrId(pb.ColProjectSites)
	if err != nil {
		t.Fatal(err)
	}
	r := core.NewRecord(sites)
	r.Set("project", other.Id)
	r.Set("host", "app.acme.test")
	if err := s.app.Save(r); err == nil {
		t.Fatal("a second project took a host that another project owns")
	}
}

func TestAWidgetIDIsUnique(t *testing.T) {
	s := setup(t)
	c := castFeedback(t, s)

	threads, err := s.app.FindCollectionByNameOrId(pb.ColFeedbackThreads)
	if err != nil {
		t.Fatal(err)
	}
	r := core.NewRecord(threads)
	for _, field := range []string{"project", "host", "page", "widget_id", "anchor", "status", "created_ms"} {
		r.Set(field, c.thread.Get(field))
	}
	if err := s.app.Save(r); err == nil {
		t.Fatal("a second thread took a widget id that another thread holds")
	}
}

func TestFeedbackStatusesAndTheTicketLink(t *testing.T) {
	s := setup(t)
	c := castFeedback(t, s)

	for _, status := range []string{"resolved", "dismissed", "open"} {
		c.thread.Set("status", status)
		c.thread.Set("issue", s.ticket.Id)
		if err := s.app.Save(c.thread); err != nil {
			t.Fatalf("status %s: %v", status, err)
		}
	}
	c.thread.Set("status", "archived")
	if err := s.app.Save(c.thread); err == nil {
		t.Fatal("a thread took an unknown status")
	}

	if err := s.app.Delete(s.ticket); err != nil {
		t.Fatal(err)
	}
	if _, err := s.app.FindRecordById(pb.ColFeedbackThreads, c.thread.Id); err != nil {
		t.Fatalf("deleting the ticket deleted the thread: %v", err)
	}
}
