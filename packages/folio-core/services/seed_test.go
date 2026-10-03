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
	cycles := newFakeCycles()
	guard := services.NewProjectGuard(projects)
	clock := &fakeClock{now: testNow}

	issueSvc := services.NewIssueService(issues, plans, entries, cycles, guard, clock, &seqIDs{prefix: "is"}, nopLogger{})
	uc := services.SeedUseCases{
		Projects: services.NewProjectService(projects, newFakeDomains(), guard, clock, &seqIDs{prefix: "pr"}, nopLogger{}),
		Plans:    services.NewPlanService(plans, issues, issueSvc, guard, clock, &seqIDs{prefix: "pl"}, nopLogger{}),
		Issues:   issueSvc,
		Entries:  services.NewEntryService(entries, issues, plans, newFakeCycles(), guard, clock, &seqIDs{prefix: "e"}, nopLogger{}),
		Cycles:   services.NewCycleService(cycles, issues, guard, clock, &seqIDs{prefix: "cy"}, nopLogger{}),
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
	if report.Projects == 0 || report.Tickets == 0 || report.Cycles == 0 {
		t.Fatalf("report = %+v", report)
	}

	if _, err := services.Seed(t.Context(), uc, actor); err != nil {
		t.Fatalf("a second run must be a no-op, got %v", err)
	}

	project, err := uc.Projects.GetProject(t.Context(), actor, "folio")
	if err != nil {
		t.Fatal(err)
	}
	work, err := uc.Issues.GetIssueBySlug(t.Context(), actor, project.ID, "make-the-work-legible")
	if err != nil {
		t.Fatal(err)
	}
	if work.Wayfinder != "" {
		t.Fatalf("the work ticket is not itself a map, got wayfinder %q", work.Wayfinder)
	}
	current, err := uc.Cycles.CurrentCycle(t.Context(), actor, work.ID)
	if err != nil {
		t.Fatal(err)
	}
	if current.Ordinal != 2 || current.MapID == "" {
		t.Fatalf("cycle 2 should be planned by a map, got %+v", current)
	}
	theMap, err := uc.Issues.GetIssue(t.Context(), actor, current.MapID)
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
		if step.Kind != domain.IssueTodo || step.ParentID != work.ID {
			t.Errorf("%s is build work: want a todo under the work ticket, got kind %s under %s", slug, step.Kind, step.ParentID)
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
	project, err := uc.Projects.GetProject(t.Context(), actor, services.ScenariosSlug)
	if err != nil {
		t.Fatal(err)
	}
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
		if _, err := s.uc.Issues.SetIssueStatus(t.Context(), s.actor, s.issue("ticket-with-an-open-cycle").ID, domain.IssueDone); err == nil {
			t.Error("a ticket with an unresolved cycle must not close")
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
		for _, title := range []string{"Archived ticket with todos under it", "Archived decision", "Archived loose todo"} {
			if contains(live, title) || !contains(archived, title) {
				t.Errorf("%q should be archived only", title)
			}
		}
	})

	t.Run("plan hold", func(t *testing.T) {
		work := s.issue("work-planned-by-two-maps")
		current, err := s.uc.Cycles.CurrentCycle(t.Context(), s.actor, work.ID)
		if err != nil {
			t.Fatal(err)
		}
		if current.Phase != domain.PhasePlan || current.MapID != s.issue("second-map-with-open-decisions").ID {
			t.Fatalf("cycle = %+v, want one in plan held by the second map", current)
		}
		if _, err := s.uc.Cycles.AdvancePhase(t.Context(), s.actor, current.ID, domain.PhaseDo); err == nil {
			t.Error("open decisions must hold the plan")
		}
		if got := s.issue("first-map-cleared"); got.Status != domain.IssueDone {
			t.Errorf("the cleared map is %q, want done once its cycle left plan", got.Status)
		}
	})

	t.Run("a map done early still has open decisions", func(t *testing.T) {
		early := s.issue("map-marked-done-early")
		if early.Status != domain.IssueDone {
			t.Fatalf("status = %q", early.Status)
		}
		brief, err := s.uc.Issues.GetIssueBrief(t.Context(), s.actor, early.ID, ports.BriefOptions{})
		if err != nil {
			t.Fatal(err)
		}
		open := 0
		for _, child := range brief.Children {
			if !child.Status.IsTerminal() {
				open++
			}
		}
		if open != 2 {
			t.Errorf("open decisions = %d, want 2", open)
		}
	})

	t.Run("hierarchy", func(t *testing.T) {
		brief, err := s.uc.Issues.GetIssueBrief(t.Context(), s.actor, s.issue("ticket-with-sub-tickets").ID, ports.BriefOptions{})
		if err != nil {
			t.Fatal(err)
		}
		if len(brief.Children) != 3 {
			t.Errorf("sub-ticket children = %d, want 2 tickets and a todo", len(brief.Children))
		}
		if got := s.issue("grandchild-ticket"); got.ParentID != s.issue("sub-ticket-open").ID {
			t.Errorf("the grandchild sits under %q", got.ParentID)
		}
		if got := s.issue("orphan-decision-unanswered"); got.ParentID != "" {
			t.Errorf("the orphan decision has parent %q", got.ParentID)
		}
	})

	t.Run("loose and nested todos", func(t *testing.T) {
		live := s.titles(domain.ArchiveLive)
		for _, title := range []string{"Loose todo", "Loose todo with nested todos", "Nested todo, open", "Todo blocked by another todo", "Todo in a plan with a parent todo as well"} {
			if !contains(live, title) {
				t.Errorf("todo %q is missing", title)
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
