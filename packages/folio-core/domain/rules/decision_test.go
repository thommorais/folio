package rules_test

import (
	"errors"
	"strings"
	"testing"
	"time"

	"folio/folio-core/domain"
	"folio/folio-core/domain/rules"
)

func aDecision() domain.Decision {
	return domain.Decision{
		ID:        "d1",
		ProjectID: "p1",
		Number:    7,
		Slug:      "store-adrs-in-a-collection",
		Status:    domain.DecisionProposed,
		Version:   1,
		CreatedBy: "u1",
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

func fieldOf(err error) string {
	var invalid domain.ValidationError
	if errors.As(err, &invalid) {
		return invalid.Field
	}
	return ""
}

func TestAValidDecisionPasses(t *testing.T) {
	if err := rules.ValidateDecision(aDecision()); err != nil {
		t.Fatal(err)
	}
}

func TestADecisionWithoutOptionsPasses(t *testing.T) {
	d := aDecision()
	d.Content.Options = nil
	d.Content.Chosen = ""
	if err := rules.ValidateDecision(d); err != nil {
		t.Fatal(err)
	}
}

func TestAnInvalidDecisionNamesTheField(t *testing.T) {
	long := strings.Repeat("x", rules.ExploreItemMaxLen+1)
	for field, change := range map[string]func(*domain.Decision){
		"slug":            func(d *domain.Decision) { d.Slug = "Not A Slug" },
		"number":          func(d *domain.Decision) { d.Number = 0 },
		"status":          func(d *domain.Decision) { d.Status = "maybe" },
		"version":         func(d *domain.Decision) { d.Version = 0 },
		"title":           func(d *domain.Decision) { d.Content.Title = " " },
		"outcome":         func(d *domain.Decision) { d.Content.Outcome = "" },
		"options":         func(d *domain.Decision) { d.Content.Options = d.Content.Options[:1] },
		"chosen":          func(d *domain.Decision) { d.Content.Chosen = "c" },
		"options.pros":    func(d *domain.Decision) { d.Content.Options[0].Pros = []string{long} },
		"superseded_by":   func(d *domain.Decision) { d.Status = domain.DecisionSuperseded },
		"supersedes":      func(d *domain.Decision) { d.Supersedes = d.ID },
		"drivers":         func(d *domain.Decision) { d.Content.Drivers = []string{" "} },
		"options.key":     func(d *domain.Decision) { d.Content.Options[1].Key = "a" },
		"options.text":    func(d *domain.Decision) { d.Content.Options[1].Text = "" },
		"links":           func(d *domain.Decision) { d.Content.Links = []string{strings.Repeat("l", rules.LinkMaxLen+1)} },
		"superseded_by.2": func(d *domain.Decision) { d.SupersededBy = "d9" },
	} {
		d := aDecision()
		d.Content.Options = append([]domain.DecisionOption(nil), d.Content.Options...)
		change(&d)
		err := rules.ValidateDecision(d)
		want := strings.TrimSuffix(field, ".2")
		if !errors.Is(err, domain.ErrValidation) || !strings.HasPrefix(fieldOf(err), want) {
			t.Errorf("%s: err %v", field, err)
		}
	}
}

func TestDecisionTransitions(t *testing.T) {
	allowed := map[domain.DecisionStatus][]domain.DecisionStatus{
		domain.DecisionProposed: {domain.DecisionAccepted, domain.DecisionRejected},
		domain.DecisionAccepted: {domain.DecisionDeprecated, domain.DecisionSuperseded},
	}
	all := []domain.DecisionStatus{
		domain.DecisionProposed, domain.DecisionAccepted, domain.DecisionRejected,
		domain.DecisionDeprecated, domain.DecisionSuperseded,
	}
	for _, from := range all {
		for _, to := range all {
			ok := false
			for _, a := range allowed[from] {
				ok = ok || a == to
			}
			err := rules.CanTransitionDecision(from, to)
			if ok && err != nil {
				t.Errorf("%s -> %s refused: %v", from, to, err)
			}
			if !ok && !errors.Is(err, domain.ErrValidation) {
				t.Errorf("%s -> %s allowed", from, to)
			}
		}
	}
}

func TestOnlyAProposedDecisionCanBeRevised(t *testing.T) {
	d := aDecision()
	if err := rules.CheckDecisionRevisable(d); err != nil {
		t.Fatal(err)
	}
	for _, s := range []domain.DecisionStatus{
		domain.DecisionAccepted, domain.DecisionRejected, domain.DecisionDeprecated, domain.DecisionSuperseded,
	} {
		d.Status = s
		if err := rules.CheckDecisionRevisable(d); !errors.Is(err, domain.ErrConflict) {
			t.Errorf("%s: err %v", s, err)
		}
	}
}

func TestReviseBumpsTheVersionAndSnapshotsTheResult(t *testing.T) {
	d := aDecision()
	now := time.Date(2026, 11, 20, 10, 0, 0, 0, time.UTC)
	content := d.Content
	content.Why = "Approvals need a status field."

	next, version, err := rules.ReviseDecision(d, content, "u2", now)
	if err != nil {
		t.Fatal(err)
	}
	if next.Version != 2 || next.Content.Why != content.Why || !next.UpdatedAt.Equal(now) {
		t.Errorf("next = %+v", next)
	}
	if version.DecisionID != d.ID || version.Version != 2 || version.Author != "u2" ||
		version.Status != domain.DecisionProposed || version.Content.Why != content.Why || !version.CreatedAt.Equal(now) {
		t.Errorf("version = %+v", version)
	}
	if d.Content.Why == content.Why {
		t.Error("the input decision changed")
	}
}

func TestReviseRefusesAnAcceptedDecision(t *testing.T) {
	d := aDecision()
	d.Status = domain.DecisionAccepted
	if _, _, err := rules.ReviseDecision(d, d.Content, "u2", time.Now()); !errors.Is(err, domain.ErrConflict) {
		t.Fatalf("err %v", err)
	}
}

func TestReviseValidatesTheNewContent(t *testing.T) {
	d := aDecision()
	content := d.Content
	content.Outcome = ""
	if _, _, err := rules.ReviseDecision(d, content, "u2", time.Now()); fieldOf(err) != "outcome" {
		t.Fatalf("err %v", err)
	}
}

func TestDecideRecordsTheDateAndASnapshot(t *testing.T) {
	d := aDecision()
	now := time.Date(2026, 11, 21, 9, 0, 0, 0, time.UTC)
	next, version, err := rules.DecideDecision(d, domain.DecisionAccepted, "u1", now)
	if err != nil {
		t.Fatal(err)
	}
	if next.Status != domain.DecisionAccepted || next.Version != 2 || next.DecidedAt == nil || !next.DecidedAt.Equal(now) {
		t.Errorf("next = %+v", next)
	}
	if version.Status != domain.DecisionAccepted || version.Version != 2 || version.Author != "u1" {
		t.Errorf("version = %+v", version)
	}
}

func TestOnlyTheCreatorChangesTheStatus(t *testing.T) {
	d := aDecision()
	for _, to := range []domain.DecisionStatus{domain.DecisionAccepted, domain.DecisionRejected} {
		if _, _, err := rules.DecideDecision(d, to, "u2", time.Now()); !errors.Is(err, domain.ErrForbidden) {
			t.Errorf("%s by u2: err %v", to, err)
		}
	}
	d.Status = domain.DecisionAccepted
	if _, _, err := rules.DecideDecision(d, domain.DecisionDeprecated, "u2", time.Now()); !errors.Is(err, domain.ErrForbidden) {
		t.Errorf("deprecate by u2: err %v", err)
	}
}

func TestDecideRefusesAnIllegalTransition(t *testing.T) {
	d := aDecision()
	if _, _, err := rules.DecideDecision(d, domain.DecisionDeprecated, "u1", time.Now()); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("err %v", err)
	}
}

func TestDecideRefusesSupersededDirectly(t *testing.T) {
	d := aDecision()
	d.Status = domain.DecisionAccepted
	if _, _, err := rules.DecideDecision(d, domain.DecisionSuperseded, "u1", time.Now()); !errors.Is(err, domain.ErrValidation) {
		t.Fatalf("err %v", err)
	}
}

func TestAcceptingAReplacementSupersedesTheOldDecision(t *testing.T) {
	old := aDecision()
	old.Status = domain.DecisionAccepted
	old.Version = 2
	next := aDecision()
	next.ID, next.Number, next.Supersedes = "d2", 8, old.ID
	now := time.Date(2026, 11, 22, 9, 0, 0, 0, time.UTC)

	gotOld, version, err := rules.SupersedeDecision(old, next, "u3", now)
	if err != nil {
		t.Fatal(err)
	}
	if gotOld.Status != domain.DecisionSuperseded || gotOld.SupersededBy != next.ID || gotOld.Version != 3 {
		t.Errorf("old = %+v", gotOld)
	}
	if version.Status != domain.DecisionSuperseded || version.Version != 3 {
		t.Errorf("version = %+v", version)
	}
	if err := rules.ValidateDecision(gotOld); err != nil {
		t.Errorf("superseded decision invalid: %v", err)
	}
}

func TestSupersedeChecksTheLink(t *testing.T) {
	old := aDecision()
	old.Status = domain.DecisionAccepted
	next := aDecision()
	next.ID, next.Number, next.Supersedes = "d2", 8, old.ID

	for name, change := range map[string]func(old, next *domain.Decision){
		"old not accepted": func(old, _ *domain.Decision) { old.Status = domain.DecisionProposed },
		"other project":    func(_, next *domain.Decision) { next.ProjectID = "p2" },
		"not linked":       func(_, next *domain.Decision) { next.Supersedes = "d9" },
	} {
		o, n := old, next
		change(&o, &n)
		if _, _, err := rules.SupersedeDecision(o, n, "u3", time.Now()); !errors.Is(err, domain.ErrValidation) {
			t.Errorf("%s: err %v", name, err)
		}
	}
}

func TestDecisionRefAndFileName(t *testing.T) {
	d := aDecision()
	if got := rules.DecisionRef(d.Number); got != "ADR-0007" {
		t.Errorf("ref = %q", got)
	}
	if got := rules.DecisionFileName(d); got != "0007-store-adrs-in-a-collection.md" {
		t.Errorf("file = %q", got)
	}
	d.Number = 12345
	if got := rules.DecisionRef(d.Number); got != "ADR-12345" {
		t.Errorf("ref = %q", got)
	}
}
