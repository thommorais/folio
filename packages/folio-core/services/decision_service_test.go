package services_test

import (
	"errors"
	"testing"

	"folio/folio-core/domain"
	"folio/folio-core/ports"
	"folio/folio-core/services"
)

type decisionFixture struct {
	repo    *fakeDecisions
	svc     *services.DecisionService
	owner   ports.Actor
	editor  ports.Actor
	viewer  ports.Actor
	outside ports.Actor
	project domain.ProjectID
}

func newDecisionFixture(t *testing.T) *decisionFixture {
	t.Helper()
	projects := newFakeProjects()
	projects.items["p001"] = domain.Project{ID: "p001", Slug: "api", Name: "API", Members: []domain.Member{
		{UserID: "u-owner", Role: domain.RoleOwner},
		{UserID: "u-editor", Role: domain.RoleEditor},
		{UserID: "u-viewer", Role: domain.RoleViewer},
	}}
	repo := newFakeDecisions()
	guard := services.NewProjectGuard(projects)
	return &decisionFixture{
		repo:    repo,
		svc:     services.NewDecisionService(repo, guard, &fakeClock{now: testNow}, &seqIDs{prefix: "dc"}, nopLogger{}),
		owner:   ports.Actor{UserID: "u-owner"},
		editor:  ports.Actor{UserID: "u-editor"},
		viewer:  ports.Actor{UserID: "u-viewer"},
		outside: ports.Actor{UserID: "u-stranger"},
		project: "p001",
	}
}

func (f *decisionFixture) seed(t *testing.T, slug string, by domain.UserID, status domain.DecisionStatus) domain.Decision {
	t.Helper()
	d, err := f.repo.Create(t.Context(), domain.Decision{
		ID: domain.DecisionID("seed-" + slug), ProjectID: f.project, Slug: slug, Status: status, CreatedBy: by,
		Content: domain.DecisionContent{
			Title:   "Tree or graph",
			Options: []domain.DecisionOption{{Key: "a", Text: "Tree"}, {Key: "b", Text: "Graph"}},
			Chosen:  "b", Outcome: "Graph", Why: "Edges show blockers.",
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	return d
}

func TestMembersReadDecisionsAndStrangersSeeNothing(t *testing.T) {
	f := newDecisionFixture(t)
	ctx := t.Context()
	d := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionProposed)

	list, err := f.svc.ListDecisions(ctx, f.viewer, f.project, domain.DecisionFilter{})
	if err != nil || len(list) != 1 {
		t.Fatalf("list = %+v, %v", list, err)
	}
	got, err := f.svc.GetDecision(ctx, f.viewer, f.project, d.Number)
	if err != nil || got.ID != d.ID {
		t.Fatalf("get = %+v, %v", got, err)
	}
	history, err := f.svc.DecisionHistory(ctx, f.viewer, f.project, d.Number)
	if err != nil || len(history) != 1 {
		t.Fatalf("history = %+v, %v", history, err)
	}
	if _, err := f.svc.ListDecisions(ctx, f.outside, f.project, domain.DecisionFilter{}); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("stranger list: %v", err)
	}
	if _, err := f.svc.GetDecision(ctx, f.outside, f.project, d.Number); !errors.Is(err, domain.ErrNotFound) {
		t.Errorf("stranger get: %v", err)
	}
}

func TestAWriterRevisesAProposedDecision(t *testing.T) {
	f := newDecisionFixture(t)
	ctx := t.Context()
	d := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionProposed)

	content := d.Content
	content.Why = "Blockers cross branches."
	revised, err := f.svc.ReviseDecision(ctx, f.editor, f.project, d.Number, content)
	if err != nil {
		t.Fatal(err)
	}
	if revised.Version != 2 || revised.Content.Why != content.Why {
		t.Fatalf("revised = %+v", revised)
	}
	history, _ := f.svc.DecisionHistory(ctx, f.owner, f.project, d.Number)
	if len(history) != 2 || history[1].Author != "u-editor" {
		t.Fatalf("history = %+v", history)
	}
	if _, err := f.svc.ReviseDecision(ctx, f.viewer, f.project, d.Number, content); !errors.Is(err, domain.ErrForbidden) {
		t.Errorf("viewer revise: %v", err)
	}
}

func TestReviseRefusesAnAcceptedDecision(t *testing.T) {
	f := newDecisionFixture(t)
	d := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionAccepted)
	if _, err := f.svc.ReviseDecision(t.Context(), f.owner, f.project, d.Number, d.Content); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("err %v", err)
	}
}

func TestOnlyTheCreatorDecides(t *testing.T) {
	f := newDecisionFixture(t)
	ctx := t.Context()
	d := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionProposed)

	if _, err := f.svc.DecideDecision(ctx, f.editor, f.project, d.Number, domain.DecisionAccepted); !errors.Is(err, domain.ErrForbidden) {
		t.Fatalf("editor accept: %v", err)
	}
	accepted, err := f.svc.DecideDecision(ctx, f.owner, f.project, d.Number, domain.DecisionAccepted)
	if err != nil {
		t.Fatal(err)
	}
	if accepted.Status != domain.DecisionAccepted || accepted.DecidedAt == nil || !accepted.DecidedAt.Equal(testNow) {
		t.Fatalf("accepted = %+v", accepted)
	}
}

func TestACreatorWhoLostWriteAccessCannotDecide(t *testing.T) {
	f := newDecisionFixture(t)
	d := f.seed(t, "tree-or-graph", "u-viewer", domain.DecisionProposed)
	if _, err := f.svc.DecideDecision(t.Context(), f.viewer, f.project, d.Number, domain.DecisionAccepted); !errors.Is(err, domain.ErrForbidden) {
		t.Fatalf("err %v", err)
	}
}

func TestSupersedeProposesACopyOwnedByTheCaller(t *testing.T) {
	f := newDecisionFixture(t)
	ctx := t.Context()
	old := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionAccepted)

	replacement, err := f.svc.SupersedeDecision(ctx, f.editor, f.project, old.Number)
	if err != nil {
		t.Fatal(err)
	}
	if replacement.Status != domain.DecisionProposed || replacement.Supersedes != old.ID || replacement.CreatedBy != "u-editor" ||
		replacement.Number != 2 || replacement.Slug != "tree-or-graph-2" || replacement.Content.Outcome != "Graph" {
		t.Fatalf("replacement = %+v", replacement)
	}
	still, _ := f.svc.GetDecision(ctx, f.owner, f.project, old.Number)
	if still.Status != domain.DecisionAccepted {
		t.Fatalf("a proposed replacement changed the old decision: %+v", still)
	}
}

func TestSupersedeNeedsAnAcceptedDecision(t *testing.T) {
	f := newDecisionFixture(t)
	d := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionProposed)
	if _, err := f.svc.SupersedeDecision(t.Context(), f.owner, f.project, d.Number); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("err %v", err)
	}
}

func TestAcceptingAReplacementSupersedesTheOldDecision(t *testing.T) {
	f := newDecisionFixture(t)
	ctx := t.Context()
	old := f.seed(t, "tree-or-graph", "u-owner", domain.DecisionAccepted)
	replacement, err := f.svc.SupersedeDecision(ctx, f.editor, f.project, old.Number)
	if err != nil {
		t.Fatal(err)
	}

	accepted, err := f.svc.DecideDecision(ctx, f.editor, f.project, replacement.Number, domain.DecisionAccepted)
	if err != nil {
		t.Fatal(err)
	}
	if accepted.Status != domain.DecisionAccepted {
		t.Fatalf("accepted = %+v", accepted)
	}
	gone, _ := f.svc.GetDecision(ctx, f.owner, f.project, old.Number)
	if gone.Status != domain.DecisionSuperseded || gone.SupersededBy != replacement.ID {
		t.Fatalf("old = %+v", gone)
	}
	history, _ := f.svc.DecisionHistory(ctx, f.owner, f.project, old.Number)
	if last := history[len(history)-1]; last.Status != domain.DecisionSuperseded || last.Author != "u-editor" {
		t.Fatalf("old history = %+v", history)
	}
}

func TestAnUnknownNumberIsNotFound(t *testing.T) {
	f := newDecisionFixture(t)
	if _, err := f.svc.GetDecision(t.Context(), f.owner, f.project, 42); !errors.Is(err, domain.ErrNotFound) {
		t.Fatalf("err %v", err)
	}
}
