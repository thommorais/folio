package services_test

import (
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
	"folio/folio-core/services"
)

func newSeedUseCases() services.SeedUseCases {
	projects := newFakeProjects()
	issues := newFakeIssues()
	plans := newFakePlans()
	entries := newFakeEntries()
	guard := services.NewProjectGuard(projects)
	clock := &fakeClock{now: testNow}

	issueSvc := services.NewIssueService(issues, plans, entries, guard, clock, &seqIDs{prefix: "is"}, nopLogger{})
	uc := services.SeedUseCases{
		Projects: services.NewProjectService(projects, newFakeDomains(), newFakeClients(), guard, clock, &seqIDs{prefix: "pr"}, nopLogger{}),
		Plans:    services.NewPlanService(plans, issues, issueSvc, guard, clock, &seqIDs{prefix: "pl"}, nopLogger{}),
		Issues:   issueSvc,
		Entries:  services.NewEntryService(entries, issues, plans, guard, clock, &seqIDs{prefix: "e"}, nopLogger{}),
	}
	return uc
}

func TestSeedWritesTheDemoAndReruns(t *testing.T) {
	uc := newSeedUseCases()
	actor := ports.Actor{UserID: "u-owner"}

	report, err := services.Seed(t.Context(), uc, actor)
	if err != nil {
		t.Fatal(err)
	}
	if report.Projects == 0 || report.Tickets == 0 {
		t.Fatalf("report = %+v", report)
	}

	if _, err := services.Seed(t.Context(), uc, actor); err != nil {
		t.Fatalf("a second run must be a no-op, got %v", err)
	}

	project := seededProject(t, uc, actor, "folio")
	work, err := uc.Issues.GetIssueBySlug(t.Context(), actor, project.ID, "make-the-work-legible")
	if err != nil {
		t.Fatal(err)
	}
	if work.Wayfinder != "" {
		t.Fatalf("the work ticket is not itself a map, got wayfinder %q", work.Wayfinder)
	}
	theMap, err := uc.Issues.GetIssueBySlug(t.Context(), actor, project.ID, "plan-the-graph-view")
	if err != nil {
		t.Fatal(err)
	}
	if theMap.Wayfinder != domain.WayfinderMap || theMap.ParentID != work.ID {
		t.Fatalf("map = %+v, want a map under the work ticket", theMap)
	}

	for _, slug := range []string{"draw-the-edges", "ship-the-wayfinder-view"} {
		step, err := uc.Issues.GetIssueBySlug(t.Context(), actor, project.ID, slug)
		if err != nil {
			t.Fatal(err)
		}
		if step.Kind != domain.IssueTicket || step.ParentID != work.ID {
			t.Errorf("%s is build work: want a ticket under the work ticket, got kind %s under %s", slug, step.Kind, step.ParentID)
		}
	}
}

type scenarios struct {
	t       *testing.T
	uc      services.SeedUseCases
	actor   ports.Actor
	project domain.ProjectID
}

func seedScenarioProject(t *testing.T) *scenarios {
	t.Helper()
	uc := newSeedUseCases()
	actor := ports.Actor{UserID: "u-owner"}
	if _, err := services.Seed(t.Context(), uc, actor); err != nil {
		t.Fatal(err)
	}
	project := seededProject(t, uc, actor, services.ScenariosSlug)
	return &scenarios{t: t, uc: uc, actor: actor, project: project.ID}
}

func (s *scenarios) issue(slug string) domain.Issue {
	s.t.Helper()
	issue, err := s.uc.Issues.GetIssueBySlug(s.t.Context(), s.actor, s.project, slug)
	if err != nil {
		s.t.Fatalf("scenario %q is missing: %v", slug, err)
	}
	return issue
}

func (s *scenarios) titles(view domain.ArchiveView) []string {
	s.t.Helper()
	issues, err := s.uc.Issues.ListIssues(s.t.Context(), s.actor, s.project, domain.IssueFilter{Archive: view, Limit: services.MaxPageSize})
	if err != nil {
		s.t.Fatal(err)
	}
	out := make([]string, 0, len(issues))
	for _, i := range issues {
		out = append(out, i.Title)
	}
	return out
}

func contains(list []string, want string) bool {
	for _, got := range list {
		if got == want {
			return true
		}
	}
	return false
}

func TestScenariosCoverEverySituation(t *testing.T) {
	s := seedScenarioProject(t)

	t.Run("status locks and gates", func(t *testing.T) {
		if got := s.issue("cancelled-ticket"); got.Status != domain.IssueCancelled {
			t.Errorf("cancelled ticket has status %q", got.Status)
		}
		if _, err := s.uc.Issues.SetIssueStatus(t.Context(), s.actor, s.issue("cancelled-ticket").ID, domain.IssueOpen); err == nil {
			t.Error("a cancelled ticket must not reopen")
		}
		if _, err := s.uc.Issues.SetIssueStatus(t.Context(), s.actor, s.issue("ticket-with-sub-tickets").ID, domain.IssueDone); err == nil {
			t.Error("a ticket with an open sub-ticket must not close")
		}
		if _, err := s.uc.Issues.SetIssueStatus(t.Context(), s.actor, s.issue("open-research-takeable").ID, domain.IssueDone); err == nil {
			t.Error("a decision with no answer must not close")
		}
		if _, err := s.uc.Issues.SetIssueStatus(t.Context(), s.actor, s.issue("second-map-with-open-decisions").ID, domain.IssueDone); err == nil {
			t.Error("a map with open decisions must not be set done")
		}
	})

	t.Run("blocking", func(t *testing.T) {
		if !s.issue("ticket-blocked-by-an-open-ticket").Blocked {
			t.Error("a ticket depending on an open ticket should read blocked")
		}
		if s.issue("ticket-with-the-blocked-status").Blocked {
			t.Error("the blocked status is not the derived flag")
		}
		if s.issue("prototype-blocked-by-the-grilling").Blocked == false {
			t.Error("a decision depending on an open decision should read blocked")
		}
	})

	t.Run("archived records leave the default view", func(t *testing.T) {
		live, archived := s.titles(domain.ArchiveLive), s.titles(domain.ArchiveOnly)
		for _, title := range []string{"Archived ticket with tickets under it", "Archived decision", "Archived loose ticket"} {
			if contains(live, title) || !contains(archived, title) {
				t.Errorf("%q should be archived only", title)
			}
		}
	})

	t.Run("a cleared map is done and a held map is not", func(t *testing.T) {
		if got := s.issue("first-map-cleared"); got.Status != domain.IssueDone {
			t.Errorf("the cleared map is %q, want done", got.Status)
		}
		if got := s.issue("second-map-with-open-decisions"); got.Status.IsTerminal() {
			t.Errorf("the held map is %q, want it open", got.Status)
		}
	})

	t.Run("hierarchy", func(t *testing.T) {
		brief, err := s.uc.Issues.GetIssueBrief(t.Context(), s.actor, s.issue("ticket-with-sub-tickets").ID, ports.BriefOptions{})
		if err != nil {
			t.Fatal(err)
		}
		if len(brief.Children) != 3 {
			t.Errorf("sub-ticket children = %d, want 3 tickets", len(brief.Children))
		}
		if got := s.issue("grandchild-ticket"); got.ParentID != s.issue("sub-ticket-open").ID {
			t.Errorf("the grandchild sits under %q", got.ParentID)
		}
		if got := s.issue("orphan-decision-unanswered"); got.ParentID != "" {
			t.Errorf("the orphan decision has parent %q", got.ParentID)
		}
	})

	t.Run("loose and nested tickets", func(t *testing.T) {
		live := s.titles(domain.ArchiveLive)
		for _, title := range []string{"Loose ticket", "Loose ticket with nested tickets", "Nested ticket, open", "Ticket blocked by a loose ticket", "Ticket in a plan with a parent ticket as well"} {
			if !contains(live, title) {
				t.Errorf("ticket %q is missing", title)
			}
		}
	})

	t.Run("plans in every state", func(t *testing.T) {
		plans, err := s.uc.Plans.ListPlans(t.Context(), s.actor, s.project, nil)
		if err != nil {
			t.Fatal(err)
		}
		seen := map[domain.PlanStatus]bool{}
		for _, p := range plans {
			seen[p.Status] = true
		}
		for _, status := range []domain.PlanStatus{domain.PlanDraft, domain.PlanActive, domain.PlanDone, domain.PlanAbandoned} {
			if !seen[status] {
				t.Errorf("no plan is %s", status)
			}
		}
	})
}

func seededProject(t *testing.T, uc services.SeedUseCases, actor ports.Actor, slug string) domain.Project {
	t.Helper()

	projects, err := uc.Projects.ListProjects(t.Context(), actor, true)
	if err != nil {
		t.Fatal(err)
	}
	for _, p := range projects {
		if p.Slug == slug {
			return p
		}
	}
	t.Fatalf("no seeded project %q", slug)
	return domain.Project{}
}

func TestSeedReportsTheScenariosProject(t *testing.T) {
	uc := newSeedUseCases()
	actor := ports.Actor{UserID: "u-owner"}

	report, err := services.Seed(t.Context(), uc, actor)
	if err != nil {
		t.Fatal(err)
	}
	if want := seededProject(t, uc, actor, services.ScenariosSlug).ID; report.ScenariosProject != want {
		t.Fatalf("scenarios project = %q, want %q", report.ScenariosProject, want)
	}
}
