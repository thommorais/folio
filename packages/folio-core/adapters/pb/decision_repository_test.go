package pb_test

import (
	"errors"
	"testing"
	"time"

	"ganigeorgiev.com/pocketbase/pocketbase/core"

	"folio/folio-core/adapters/pb"
	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

func aStoredDecision(s scenario, slug string) domain.Decision {
	return domain.Decision{
		ProjectID: domain.ProjectID(s.project.Id),
		Slug:      slug,
		Status:    domain.DecisionProposed,
		CreatedBy: domain.UserID(s.owner.Id),
		Content: domain.DecisionContent{
			Title:   "Store ADRs in their own collection",
			Context: "Grilling answers are lost inside one resolution doc.",
			Options: []domain.DecisionOption{
				{Key: "a", Text: "New collection", Pros: []string{"typed status"}, Cons: []string{"one more schema"}},
				{Key: "b", Text: "Entry kind", Pros: []string{"no schema"}, Cons: []string{"untyped meta"}},
			},
			Chosen:  "a",
			Outcome: "New collection",
			Why:     "Status and supersede links need real fields.",
		},
	}
}

func createDecision(t *testing.T, repo *pb.DecisionRepository, d domain.Decision) domain.Decision {
	t.Helper()
	created, err := repo.Create(t.Context(), d)
	if err != nil {
		t.Fatalf("create %s: %v", d.Slug, err)
	}
	return created
}

func TestDecisionCreateNumbersPerProjectAndKeepsVersionOne(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)

	first := createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	second := createDecision(t, repo, aStoredDecision(s, "use-madr"))

	if first.Number != 1 || second.Number != 2 || first.Version != 1 {
		t.Fatalf("first = %d v%d, second = %d", first.Number, first.Version, second.Number)
	}
	got, err := repo.GetByID(t.Context(), first.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got.Content.Title != "Store ADRs in their own collection" || len(got.Content.Options) != 2 ||
		got.Content.Options[0].Pros[0] != "typed status" || got.Content.Chosen != "a" ||
		got.Status != domain.DecisionProposed || got.CreatedBy != domain.UserID(s.owner.Id) {
		t.Fatalf("got = %+v", got)
	}

	versions, err := repo.Versions(t.Context(), first.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(versions) != 1 || versions[0].Version != 1 || versions[0].Author != domain.UserID(s.owner.Id) ||
		versions[0].Content.Outcome != "New collection" || versions[0].CreatedAt.IsZero() {
		t.Fatalf("versions = %+v", versions)
	}
}

func TestDecisionNumbersAreSeparatePerProject(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	other := newRecord(t, s.app, pb.ColProjects, map[string]any{"slug": "billing", "name": "Billing", "domain": s.domain.Id})

	createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	d := aStoredDecision(s, "store-adrs")
	d.ProjectID = domain.ProjectID(other.Id)
	if got := createDecision(t, repo, d); got.Number != 1 {
		t.Fatalf("number in the other project = %d", got.Number)
	}
}

func TestDecisionSlugIsUniquePerProject(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	if _, err := repo.Create(t.Context(), aStoredDecision(s, "store-adrs")); err == nil {
		t.Fatal("a second decision with the same slug was saved")
	}
}

func TestDecisionUpdateAppendsAVersion(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	created := createDecision(t, repo, aStoredDecision(s, "store-adrs"))

	content := created.Content
	content.Why = "Approvals need a status field."
	now := time.Date(2026, 11, 20, 10, 0, 0, 0, time.UTC)
	revised, v2, err := rules.ReviseDecision(created, content, domain.UserID(s.editor.Id), now)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := repo.Update(t.Context(), revised, v2); err != nil {
		t.Fatal(err)
	}
	accepted, v3, err := rules.DecideDecision(revised, domain.DecisionAccepted, domain.UserID(s.owner.Id), now.Add(time.Hour))
	if err != nil {
		t.Fatal(err)
	}
	if _, err := repo.Update(t.Context(), accepted, v3); err != nil {
		t.Fatal(err)
	}

	got, err := repo.GetByNumber(t.Context(), created.ProjectID, created.Number)
	if err != nil {
		t.Fatal(err)
	}
	if got.Status != domain.DecisionAccepted || got.Version != 3 || got.Content.Why != content.Why ||
		got.DecidedAt == nil || !got.DecidedAt.Equal(now.Add(time.Hour)) {
		t.Fatalf("got = %+v", got)
	}

	versions, err := repo.Versions(t.Context(), created.ID)
	if err != nil {
		t.Fatal(err)
	}
	if len(versions) != 3 || versions[0].Content.Why != created.Content.Why ||
		versions[1].Content.Why != content.Why || versions[1].Author != domain.UserID(s.editor.Id) ||
		versions[2].Status != domain.DecisionAccepted || !versions[2].CreatedAt.Equal(now.Add(time.Hour)) {
		t.Fatalf("versions = %+v", versions)
	}
}

func TestDecisionUpdateRefusesAStaleVersion(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	created := createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	now := time.Date(2026, 11, 20, 10, 0, 0, 0, time.UTC)

	first, v2, err := rules.ReviseDecision(created, created.Content, domain.UserID(s.owner.Id), now)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := repo.Update(t.Context(), first, v2); err != nil {
		t.Fatal(err)
	}
	stale, staleV, err := rules.ReviseDecision(created, created.Content, domain.UserID(s.editor.Id), now)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := repo.Update(t.Context(), stale, staleV); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("err %v", err)
	}
}

func TestDecisionSupersedeSavesBothInOneStep(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	owner := domain.UserID(s.owner.Id)
	now := time.Date(2026, 11, 20, 10, 0, 0, 0, time.UTC)

	old := createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	old, v, err := rules.DecideDecision(old, domain.DecisionAccepted, owner, now)
	if err != nil {
		t.Fatal(err)
	}
	if old, err = repo.Update(t.Context(), old, v); err != nil {
		t.Fatal(err)
	}

	next := aStoredDecision(s, "store-adrs-as-entries")
	next.Supersedes = old.ID
	next = createDecision(t, repo, next)
	next, nv, err := rules.DecideDecision(next, domain.DecisionAccepted, owner, now)
	if err != nil {
		t.Fatal(err)
	}
	gone, ov, err := rules.SupersedeDecision(old, next, owner, now)
	if err != nil {
		t.Fatal(err)
	}
	if err := repo.Supersede(t.Context(), next, nv, gone, ov); err != nil {
		t.Fatal(err)
	}

	gotOld, _ := repo.GetByID(t.Context(), old.ID)
	gotNext, _ := repo.GetByID(t.Context(), next.ID)
	if gotOld.Status != domain.DecisionSuperseded || gotOld.SupersededBy != next.ID {
		t.Errorf("old = %+v", gotOld)
	}
	if gotNext.Status != domain.DecisionAccepted || gotNext.Supersedes != old.ID {
		t.Errorf("next = %+v", gotNext)
	}
}

func TestDecisionSupersedeRollsBackOnAStaleOld(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	owner := domain.UserID(s.owner.Id)
	now := time.Date(2026, 11, 20, 10, 0, 0, 0, time.UTC)

	old := createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	accepted, v, _ := rules.DecideDecision(old, domain.DecisionAccepted, owner, now)
	if _, err := repo.Update(t.Context(), accepted, v); err != nil {
		t.Fatal(err)
	}
	next := aStoredDecision(s, "store-adrs-as-entries")
	next.Supersedes = old.ID
	next = createDecision(t, repo, next)
	nextAccepted, nv, _ := rules.DecideDecision(next, domain.DecisionAccepted, owner, now)

	stale := accepted
	stale.Version = 1
	gone, ov, _ := rules.SupersedeDecision(stale, nextAccepted, owner, now)
	if err := repo.Supersede(t.Context(), nextAccepted, nv, gone, ov); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("err %v", err)
	}
	if got, _ := repo.GetByID(t.Context(), next.ID); got.Status != domain.DecisionProposed {
		t.Fatalf("replacement was accepted without superseding: %+v", got)
	}
}

func TestDecisionListFiltersAndOrdersByNumber(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	owner := domain.UserID(s.owner.Id)

	a := createDecision(t, repo, aStoredDecision(s, "store-adrs"))
	b := aStoredDecision(s, "use-madr")
	b.Content.Title = "Use MADR"
	b = createDecision(t, repo, b)
	accepted, v, _ := rules.DecideDecision(a, domain.DecisionAccepted, owner, time.Now())
	if _, err := repo.Update(t.Context(), accepted, v); err != nil {
		t.Fatal(err)
	}

	all, err := repo.List(t.Context(), a.ProjectID, domain.DecisionFilter{})
	if err != nil {
		t.Fatal(err)
	}
	if len(all) != 2 || all[0].ID != a.ID || all[1].ID != b.ID {
		t.Fatalf("all = %+v", all)
	}
	proposed, _ := repo.List(t.Context(), a.ProjectID, domain.DecisionFilter{Status: domain.DecisionProposed})
	if len(proposed) != 1 || proposed[0].ID != b.ID {
		t.Fatalf("proposed = %+v", proposed)
	}
	found, _ := repo.List(t.Context(), a.ProjectID, domain.DecisionFilter{Search: "madr"})
	if len(found) != 1 || found[0].ID != b.ID {
		t.Fatalf("search = %+v", found)
	}
}

func TestDecisionsAreReadOnlyOverREST(t *testing.T) {
	s := setup(t)
	repo := pb.NewDecisionRepository(s.app)
	d := createDecision(t, repo, aStoredDecision(s, "store-adrs"))

	for _, name := range []string{pb.ColDecisions, pb.ColDecisionVersions} {
		var rec *core.Record
		var err error
		if name == pb.ColDecisions {
			rec, err = s.app.FindRecordById(name, string(d.ID))
		} else {
			rec, err = s.app.FindFirstRecordByData(name, "decision", string(d.ID))
		}
		if err != nil {
			t.Fatal(err)
		}
		if !canView(t, s.app, rec, s.viewer) {
			t.Errorf("%s: a viewer cannot read", name)
		}
		if canView(t, s.app, rec, s.stranger) {
			t.Errorf("%s: a stranger can read", name)
		}
		c := rec.Collection()
		if c.CreateRule != nil || c.UpdateRule != nil || c.DeleteRule != nil {
			t.Errorf("%s: writable over REST", name)
		}
	}
}
