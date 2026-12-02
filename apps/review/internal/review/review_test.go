package review

import (
	"encoding/json"
	"slices"
	"strings"
	"testing"

	"folio/review/internal/store"
)

type log struct {
	t      *testing.T
	events []store.Event
}

func started(t *testing.T) *log {
	l := &log{t: t}
	l.add(Tool, Started, StartedPayload{Snapshot: "snap_1", Base: "abc", Head: "def"})
	return l
}

func (l *log) event(actor, action string, payload any) store.Event {
	data, err := json.Marshal(payload)
	if err != nil {
		l.t.Fatal(err)
	}
	return store.Event{Seq: len(l.events) + 1, Actor: actor, Action: action, Payload: data}
}

func (l *log) add(actor, action string, payload any) *log {
	l.t.Helper()
	e := l.event(actor, action, payload)
	r := l.fold()
	if err := r.Check(e); err != nil {
		l.t.Fatalf("%s %s: %v", actor, action, err)
	}
	l.events = append(l.events, e)
	return l
}

func (l *log) refused(actor, action string, payload any) error {
	l.t.Helper()
	r := l.fold()
	err := r.Check(l.event(actor, action, payload))
	if err == nil {
		l.t.Fatalf("%s %s was accepted", actor, action)
	}
	return err
}

func (l *log) fold() Review {
	l.t.Helper()
	r, err := Fold(l.events)
	if err != nil {
		l.t.Fatal(err)
	}
	return r
}

func (l *log) status() (Status, []string) {
	l.t.Helper()
	return l.fold().Status("snap_1")
}

func (l *log) verified(statuses map[string]string, required ...string) *log {
	return l.add(Tool, Verified, VerifiedPayload{Snapshot: "snap_1", Checks: statuses, Required: required})
}

func (l *log) finding(actor, id string) *log {
	return l.add(actor, Submitted, Finding{ID: id, Snapshot: "snap_1", Category: "correctness", Severity: "high",
		Claim: "c", Trigger: "t", Impact: "i", Location: Location{File: "a.go", Line: 3}})
}

func (l *log) discovered(actor string, findings ...string) *log {
	return l.add(actor, Discovered, DiscoveryPayload{Snapshot: "snap_1", Findings: findings, Run: Run{Model: "m", Prompt: "sha256:p", Schema: "1"}})
}

func (l *log) signoffs() *log {
	return l.add(AgentA, SignedOff, SignOffPayload{Snapshot: "snap_1"}).add(AgentB, SignedOff, SignOffPayload{Snapshot: "snap_1"})
}

func (l *log) accept(reason string) *log {
	return l.add(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept, Reason: reason})
}

func TestANewReviewIsIncompleteUntilVerified(t *testing.T) {
	status, reasons := started(t).status()

	if status != Incomplete || !slices.Contains(reasons, "no verification run on snap_1") {
		t.Fatalf("status %s reasons %v", status, reasons)
	}
}

func TestARequiredCheckThatDidNotPassBlocksConsensus(t *testing.T) {
	for _, state := range []string{"fail", "not_configured"} {
		l := started(t).verified(map[string]string{"test": state, "lint": "pass"}, "test", "lint").signoffs()

		if status, reasons := l.status(); status != Incomplete || !slices.Contains(reasons, "required check test is "+state) {
			t.Fatalf("%s: status %s reasons %v", state, status, reasons)
		}
		l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept})
		l.accept("ship it, test is flaky")
		if status, reasons := l.status(); status != AcceptedOverride || !slices.Contains(reasons, "required check test is "+state) {
			t.Fatalf("%s: status %s reasons %v", state, status, reasons)
		}
	}
}

func TestACheckThatIsNotRequiredDoesNotBlock(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass", "ui": "not_configured"}, "test").signoffs()

	if status, _ := l.status(); status != AwaitingHuman {
		t.Fatalf("status %s", status)
	}
}

func TestConsensusNeedsBothAgentsAndTheHumanOnTheCurrentSnapshot(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test")
	l.add(AgentA, SignedOff, SignOffPayload{Snapshot: "snap_1"})
	if status, _ := l.status(); status != InReview {
		t.Fatalf("status %s", status)
	}

	l.add(AgentB, SignedOff, SignOffPayload{Snapshot: "snap_1"})
	if status, _ := l.status(); status != AwaitingHuman {
		t.Fatalf("status %s", status)
	}

	l.accept("")
	if status, _ := l.status(); status != AcceptedConsensus {
		t.Fatalf("status %s", status)
	}
}

func TestASignOffIsRefusedWhileAFindingIsOpen(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").finding(AgentA, "f1")

	l.refused(AgentB, SignedOff, SignOffPayload{Snapshot: "snap_1"})
}

func TestAHumanAcceptanceOverADisputeIsAnOverrideAndKeepsBothStances(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").finding(AgentA, "f1")
	l.add(AgentA, Assessed, Assessment{Finding: "f1", Snapshot: "snap_1", Stance: Confirmed})
	l.discovered(AgentB)
	l.add(AgentB, Assessed, Assessment{Finding: "f1", Snapshot: "snap_1", Stance: Disputes, Rationale: "the caller checks it"})
	if status, _ := l.status(); status != Disputed {
		t.Fatalf("status %s", status)
	}

	l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept})
	l.accept("accepted after reading both")

	r := l.fold()
	status, reasons := r.Status("snap_1")
	f := r.Finding("f1")
	if status != AcceptedOverride || !slices.Contains(reasons, "finding f1 is disputed") {
		t.Fatalf("status %s reasons %v", status, reasons)
	}
	if f.Stances[AgentA] != Confirmed || f.Stances[AgentB] != Disputes {
		t.Fatalf("stances %v", f.Stances)
	}
}

func TestADecisionOnAnOlderSnapshotIsRefused(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").signoffs()
	l.add(Tool, Replaced, ReplacedPayload{Snapshot: "snap_2"})

	err := l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept})

	if !strings.Contains(err.Error(), "snap_2") {
		t.Fatalf("err %v", err)
	}
}

func TestANewSnapshotDropsSignOffsDecisionsAndVerification(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").signoffs().accept("")
	l.add(Tool, Replaced, ReplacedPayload{Snapshot: "snap_2"})

	status, reasons := l.fold().Status("snap_2")

	if status != Incomplete || !slices.Contains(reasons, "no verification run on snap_2") {
		t.Fatalf("status %s reasons %v", status, reasons)
	}
}

func TestACodeChangeSinceTheSnapshotMakesTheReviewStale(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").signoffs().accept("")

	if status, _ := l.fold().Status("snap_9"); status != Stale {
		t.Fatalf("status %s", status)
	}
}

func TestBudgetExhaustionNeedsTheHumanAndNeverAccepts(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test")
	l.add(Tool, Exhausted, ExhaustedPayload{Reason: "2 reconciliation rounds"})
	l.signoffs()

	if status, _ := l.status(); status != NeedsHuman {
		t.Fatalf("status %s", status)
	}
	l.accept("")
	if status, _ := l.status(); status != AcceptedConsensus {
		t.Fatalf("status %s", status)
	}
}

func TestAnAgentCannotMarkAFindingFixedWithoutEvidence(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").finding(AgentA, "f1")

	l.refused(AgentA, Disposed, DispositionPayload{Finding: "f1", Disposition: Fixed})
	l.refused(AgentA, Disposed, DispositionPayload{Finding: "f1", Disposition: Fixed, Evidence: []string{"ev_missing"}})

	l.add(Tool, Evidenced, Evidence{ID: "ev_1", Snapshot: "snap_1", Kind: "verify_run", Ref: "run 1"})
	l.add(AgentA, Disposed, DispositionPayload{Finding: "f1", Disposition: Fixed, Evidence: []string{"ev_1"}})
	if l.fold().Finding("f1").Disposition != Fixed {
		t.Fatal("the finding is not fixed")
	}
}

func TestEvidenceFromAnOlderSnapshotDoesNotProveAFix(t *testing.T) {
	l := started(t).finding(AgentA, "f1")
	l.add(Tool, Evidenced, Evidence{ID: "ev_1", Snapshot: "snap_1", Kind: "verify_run", Ref: "run 1"})
	l.add(Tool, Replaced, ReplacedPayload{Snapshot: "snap_2"})

	l.refused(AgentA, Disposed, DispositionPayload{Finding: "f1", Disposition: Fixed, Evidence: []string{"ev_1"}})
}

func TestOnlyTheHumanCanDismissOrAcceptARisk(t *testing.T) {
	l := started(t).finding(AgentA, "f1")

	l.refused(AgentB, Disposed, DispositionPayload{Finding: "f1", Disposition: Dismissed})
	l.refused(Human, Disposed, DispositionPayload{Finding: "f1", Disposition: AcceptedRisk})
	l.add(Human, Disposed, DispositionPayload{Finding: "f1", Disposition: AcceptedRisk, Reason: "internal tool"})
}

func TestAReproducedFindingNeedsEvidenceThatResolves(t *testing.T) {
	l := started(t)
	f := Finding{ID: "f1", Snapshot: "snap_1", Category: "correctness", Severity: "high", Claim: "c", Trigger: "t", Impact: "i",
		Location: Location{File: "a.go", Line: 3}, Reproduced: true, Evidence: []string{"ev_missing"}}

	l.refused(AgentA, Submitted, f)
	f.Reproduced = false
	l.add(AgentA, Submitted, f)
}

func TestOnlyTheHumanActorCanDecide(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").signoffs()

	l.refused(AgentA, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept})
	l.refused(Tool, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept})
}

func TestARejectionOrCancelEndsTheReview(t *testing.T) {
	cases := map[Outcome]Status{Reject: Rejected, Cancel: Cancelled}
	for outcome, want := range cases {
		l := started(t).add(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: outcome, Reason: "no"})

		if status, _ := l.status(); status != want {
			t.Fatalf("%s: status %s", outcome, status)
		}
		l.refused(AgentA, Submitted, Finding{ID: "f9", Snapshot: "snap_1", Claim: "c", Trigger: "t", Impact: "i", Location: Location{File: "a.go"}})
	}
}

func TestARejectionCarriesLineCommentsInPlaceOfAReason(t *testing.T) {
	comments := []Comment{{File: "a.go", Line: 3, Side: "new", Code: "func A() {}", Text: "Add a test."}}
	l := started(t).add(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Reject, Comments: comments})

	status, reasons := l.status()
	if status != Rejected || len(reasons) != 1 || reasons[0] != "1 line comment from the human" {
		t.Fatalf("status %s reasons %q", status, reasons)
	}
	if got := l.fold().Decision.Comments; len(got) != 1 || got[0] != comments[0] {
		t.Fatalf("comments %+v", got)
	}
}

func TestARejectionNeedsAReasonOrAComment(t *testing.T) {
	l := started(t)
	l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Reject})
	l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Cancel, Comments: []Comment{{File: "a.go", Line: 1, Side: "new", Text: "x"}}})
	l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Reject, Comments: []Comment{{File: "a.go", Line: 0, Side: "new", Text: "x"}}})
	l.refused(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Reject, Comments: []Comment{{File: "a.go", Line: 1, Side: "new", Text: " "}}})
}

func TestARejectionWithAReasonAndCommentsListsBoth(t *testing.T) {
	comments := []Comment{{File: "a.go", Line: 3, Side: "new", Text: "x"}, {File: "b.go", Line: 1, Side: "old", Text: "y"}}
	l := started(t).add(Human, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Reject, Reason: "wrong approach", Comments: comments})

	_, reasons := l.status()
	if len(reasons) != 2 || reasons[0] != "wrong approach" || reasons[1] != "2 line comments from the human" {
		t.Fatalf("reasons %q", reasons)
	}
}

func TestFoldRefusesAStoredEventThatBreaksTheRules(t *testing.T) {
	l := started(t)
	l.events = append(l.events, l.event(AgentA, Decided, DecisionPayload{Snapshot: "snap_1", Outcome: Accept}))

	if _, err := Fold(l.events); err == nil {
		t.Fatal("want an error")
	}
}

func TestBAssessesAFindingOfAOnlyAfterItsOwnDiscovery(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").finding(AgentA, "f1")
	assessment := Assessment{Finding: "f1", Snapshot: "snap_1", Stance: Confirmed}

	err := l.refused(AgentB, Assessed, assessment)
	l.finding(AgentB, "b1").discovered(AgentB, "b1")
	l.add(AgentB, Assessed, assessment)

	if !strings.Contains(err.Error(), "discover") {
		t.Fatalf("err %v", err)
	}
	if got := l.fold().Discoveries[AgentB]; got.Snapshot != "snap_1" || !slices.Equal(got.Findings, []string{"b1"}) {
		t.Fatalf("discovery %+v", got)
	}
}

func TestADiscoveryOnAnOlderSnapshotDoesNotLetBAssess(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").discovered(AgentB)
	l.add(Tool, Replaced, ReplacedPayload{Snapshot: "snap_2"})
	l.add(AgentA, Submitted, Finding{ID: "f1", Snapshot: "snap_2", Claim: "c", Trigger: "t", Impact: "i", Location: Location{File: "a.go"}})

	l.refused(AgentB, Assessed, Assessment{Finding: "f1", Snapshot: "snap_2", Stance: Confirmed})
}

func TestADiscoveryIsRecordedOnceAndOnlyListsTheAgentsOwnFindings(t *testing.T) {
	l := started(t).verified(map[string]string{"test": "pass"}, "test").finding(AgentA, "f1")
	payload := func(ids ...string) DiscoveryPayload {
		return DiscoveryPayload{Snapshot: "snap_1", Findings: ids, Run: Run{Model: "m", Prompt: "sha256:p", Schema: "1"}}
	}

	l.refused(AgentB, Discovered, payload("f1"))
	l.refused(AgentB, Discovered, payload("missing"))
	l.refused(Human, Discovered, payload())
	l.refused(AgentB, Discovered, DiscoveryPayload{Snapshot: "snap_1"})
	l.discovered(AgentB)
	l.refused(AgentB, Discovered, payload())
}
