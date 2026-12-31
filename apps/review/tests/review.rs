use std::collections::BTreeMap;

use folio_review::review::*;
use folio_review::store::Event;
use serde::Serialize;
use serde_json::value::RawValue;

struct Log {
    events: Vec<Event>,
}

fn started() -> Log {
    let mut log = Log { events: Vec::new() };
    log.add(
        TOOL,
        STARTED,
        StartedPayload {
            snapshot: "snap_1".into(),
            base: "abc".into(),
            head: "def".into(),
            ..StartedPayload::default()
        },
    );
    log
}

fn checks(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, state)| (name.to_string(), state.to_string()))
        .collect()
}

fn finding(id: &str, snapshot: &str) -> Finding {
    Finding {
        id: id.into(),
        snapshot: snapshot.into(),
        category: "correctness".into(),
        severity: "high".into(),
        claim: "c".into(),
        trigger: "t".into(),
        impact: "i".into(),
        location: Location {
            file: "a.go".into(),
            line: 3,
            ..Location::default()
        },
        ..Finding::default()
    }
}

fn discovery(ids: &[&str]) -> DiscoveryPayload {
    DiscoveryPayload {
        snapshot: "snap_1".into(),
        findings: ids.iter().map(|id| id.to_string()).collect(),
        run: Run {
            model: "m".into(),
            prompt: "sha256:p".into(),
            schema: "1".into(),
        },
    }
}

fn decision(outcome: Outcome, reason: &str, comments: Vec<Comment>) -> DecisionPayload {
    DecisionPayload {
        snapshot: "snap_1".into(),
        outcome,
        reason: reason.into(),
        comments,
        by: String::new(),
    }
}

fn comment(file: &str, line: u32, side: &str, text: &str) -> Comment {
    Comment {
        file: file.into(),
        line,
        side: side.into(),
        text: text.into(),
        ..Comment::default()
    }
}

fn snapshot(id: &str) -> SnapshotPayload {
    SnapshotPayload {
        snapshot: id.into(),
    }
}

impl Log {
    fn event(&self, actor: &str, action: &str, payload: impl Serialize) -> Event {
        Event {
            seq: self.events.len() as u64 + 1,
            actor: actor.into(),
            action: action.into(),
            payload: Some(RawValue::from_string(serde_json::to_string(&payload).unwrap()).unwrap()),
            ..Event::default()
        }
    }

    fn add(&mut self, actor: &str, action: &str, payload: impl Serialize) -> &mut Self {
        let event = self.event(actor, action, payload);
        if let Err(err) = self.fold().check(&event) {
            panic!("{actor} {action}: {err}");
        }
        self.events.push(event);
        self
    }

    fn refused(&self, actor: &str, action: &str, payload: impl Serialize) -> RuleError {
        match self.fold().check(&self.event(actor, action, payload)) {
            Ok(()) => panic!("{actor} {action} was accepted"),
            Err(err) => err,
        }
    }

    fn fold(&self) -> Review {
        Review::fold(&self.events).unwrap()
    }

    fn status(&self) -> (Status, Vec<String>) {
        self.fold().status("snap_1")
    }

    fn verified(&mut self, statuses: &[(&str, &str)], required: &[&str]) -> &mut Self {
        self.add(
            TOOL,
            VERIFIED,
            VerifiedPayload {
                snapshot: "snap_1".into(),
                checks: checks(statuses),
                required: required.iter().map(|name| name.to_string()).collect(),
                ..VerifiedPayload::default()
            },
        )
    }

    fn passing(&mut self) -> &mut Self {
        self.verified(&[("test", "pass")], &["test"])
    }

    fn finding(&mut self, actor: &str, id: &str) -> &mut Self {
        self.add(actor, SUBMITTED, finding(id, "snap_1"))
    }

    fn discovered(&mut self, actor: &str, ids: &[&str]) -> &mut Self {
        self.add(actor, DISCOVERED, discovery(ids))
    }

    fn signoffs(&mut self) -> &mut Self {
        self.add(AGENT_A, SIGNED_OFF, snapshot("snap_1")).add(
            AGENT_B,
            SIGNED_OFF,
            snapshot("snap_1"),
        )
    }

    fn accept(&mut self, reason: &str) -> &mut Self {
        self.add(HUMAN, DECIDED, decision(Outcome::Accept, reason, vec![]))
    }
}

fn has(reasons: &[String], want: &str) -> bool {
    reasons.iter().any(|reason| reason == want)
}

#[test]
fn a_new_review_is_incomplete_until_verified() {
    let (status, reasons) = started().status();

    assert_eq!(status, Status::Incomplete);
    assert!(
        has(&reasons, "no verification run on snap_1"),
        "{reasons:?}"
    );
}

#[test]
fn a_required_check_that_did_not_pass_blocks_consensus() {
    for state in ["fail", "not_configured"] {
        let mut log = started();
        log.verified(&[("test", state), ("lint", "pass")], &["test", "lint"])
            .signoffs();

        let (status, reasons) = log.status();
        assert_eq!(status, Status::Incomplete, "{state}");
        assert!(
            has(&reasons, &format!("required check test is {state}")),
            "{reasons:?}"
        );

        log.refused(HUMAN, DECIDED, decision(Outcome::Accept, "", vec![]));
        log.accept("ship it, test is flaky");
        let (status, reasons) = log.status();
        assert_eq!(status, Status::AcceptedOverride, "{state}");
        assert!(
            has(&reasons, &format!("required check test is {state}")),
            "{reasons:?}"
        );
    }
}

#[test]
fn a_missing_required_check_is_reported_as_missing() {
    let mut log = started();
    log.verified(&[], &["test"]);

    let (_, reasons) = log.status();

    assert!(
        has(&reasons, "required check test is missing"),
        "{reasons:?}"
    );
}

#[test]
fn a_check_that_is_not_required_does_not_block() {
    let mut log = started();
    log.verified(&[("test", "pass"), ("ui", "not_configured")], &["test"])
        .signoffs();

    assert_eq!(log.status().0, Status::AwaitingHuman);
}

#[test]
fn consensus_needs_both_agents_and_the_human_on_the_current_snapshot() {
    let mut log = started();
    log.passing().add(AGENT_A, SIGNED_OFF, snapshot("snap_1"));
    assert_eq!(log.status().0, Status::InReview);

    log.add(AGENT_B, SIGNED_OFF, snapshot("snap_1"));
    assert_eq!(log.status().0, Status::AwaitingHuman);

    log.accept("");
    assert_eq!(log.status().0, Status::AcceptedConsensus);
}

#[test]
fn a_sign_off_is_refused_while_a_finding_is_open() {
    let mut log = started();
    log.passing().finding(AGENT_A, "f1");

    log.refused(AGENT_B, SIGNED_OFF, snapshot("snap_1"));
}

#[test]
fn a_human_acceptance_over_a_dispute_is_an_override_and_keeps_both_stances() {
    let mut log = started();
    log.passing().finding(AGENT_A, "f1").add(
        AGENT_A,
        ASSESSED,
        Assessment {
            finding: "f1".into(),
            snapshot: "snap_1".into(),
            stance: Stance::Confirmed,
            ..Assessment::default()
        },
    );
    log.discovered(AGENT_B, &[]).add(
        AGENT_B,
        ASSESSED,
        Assessment {
            finding: "f1".into(),
            snapshot: "snap_1".into(),
            stance: Stance::Disputed,
            rationale: "the caller checks it".into(),
            ..Assessment::default()
        },
    );
    assert_eq!(log.status().0, Status::Disputed);

    log.refused(HUMAN, DECIDED, decision(Outcome::Accept, "", vec![]));
    log.accept("accepted after reading both");

    let review = log.fold();
    let (status, reasons) = review.status("snap_1");
    assert_eq!(status, Status::AcceptedOverride);
    assert!(has(&reasons, "finding f1 is disputed"), "{reasons:?}");
    let stances = &review.finding("f1").unwrap().stances;
    assert_eq!(stances[AGENT_A], Stance::Confirmed);
    assert_eq!(stances[AGENT_B], Stance::Disputed);
}

#[test]
fn a_decision_on_an_older_snapshot_is_refused() {
    let mut log = started();
    log.passing()
        .signoffs()
        .add(TOOL, REPLACED, snapshot("snap_2"));

    let err = log.refused(HUMAN, DECIDED, decision(Outcome::Accept, "", vec![]));

    assert!(err.to_string().contains("snap_2"), "{err}");
}

#[test]
fn a_new_snapshot_drops_sign_offs_decisions_and_verification() {
    let mut log = started();
    log.passing()
        .signoffs()
        .accept("")
        .add(TOOL, REPLACED, snapshot("snap_2"));

    let (status, reasons) = log.fold().status("snap_2");

    assert_eq!(status, Status::Incomplete);
    assert!(
        has(&reasons, "no verification run on snap_2"),
        "{reasons:?}"
    );
}

#[test]
fn a_code_change_since_the_snapshot_makes_the_review_stale() {
    let mut log = started();
    log.passing().signoffs().accept("");

    assert_eq!(log.fold().status("snap_9").0, Status::Stale);
}

#[test]
fn budget_exhaustion_needs_the_human_and_never_accepts() {
    let mut log = started();
    log.passing().add(
        TOOL,
        EXHAUSTED,
        ExhaustedPayload {
            reason: "2 reconciliation rounds".into(),
        },
    );
    log.signoffs();
    assert_eq!(log.status().0, Status::NeedsHuman);

    log.accept("");
    assert_eq!(log.status().0, Status::AcceptedConsensus);
}

fn fixed_by(evidence: &[&str]) -> DispositionPayload {
    DispositionPayload {
        finding: "f1".into(),
        disposition: Disposition::Fixed,
        evidence: evidence.iter().map(|id| id.to_string()).collect(),
        ..DispositionPayload::default()
    }
}

fn evidence(id: &str, snapshot: &str) -> Evidence {
    Evidence {
        id: id.into(),
        snapshot: snapshot.into(),
        kind: "verify_run".into(),
        reference: "run 1".into(),
    }
}

#[test]
fn an_agent_cannot_mark_a_finding_fixed_without_evidence() {
    let mut log = started();
    log.passing().finding(AGENT_A, "f1");

    log.refused(AGENT_A, DISPOSED, fixed_by(&[]));
    log.refused(AGENT_A, DISPOSED, fixed_by(&["ev_missing"]));

    log.add(TOOL, EVIDENCED, evidence("ev_1", "snap_1")).add(
        AGENT_A,
        DISPOSED,
        fixed_by(&["ev_1"]),
    );
    assert_eq!(
        log.fold().finding("f1").unwrap().disposition,
        Disposition::Fixed
    );
}

#[test]
fn evidence_from_an_older_snapshot_does_not_prove_a_fix() {
    let mut log = started();
    log.finding(AGENT_A, "f1")
        .add(TOOL, EVIDENCED, evidence("ev_1", "snap_1"))
        .add(TOOL, REPLACED, snapshot("snap_2"));

    log.refused(AGENT_A, DISPOSED, fixed_by(&["ev_1"]));
}

#[test]
fn only_the_human_can_dismiss_or_accept_a_risk() {
    let mut log = started();
    log.finding(AGENT_A, "f1");
    let disposition = |disposition, reason: &str| DispositionPayload {
        finding: "f1".into(),
        disposition,
        reason: reason.into(),
        ..DispositionPayload::default()
    };

    log.refused(AGENT_B, DISPOSED, disposition(Disposition::Dismissed, ""));
    log.refused(HUMAN, DISPOSED, disposition(Disposition::AcceptedRisk, ""));
    log.add(
        HUMAN,
        DISPOSED,
        disposition(Disposition::AcceptedRisk, "internal tool"),
    );
}

#[test]
fn a_reproduced_finding_needs_evidence_that_resolves() {
    let mut log = started();
    let mut reproduced = Finding {
        reproduced: true,
        evidence: vec!["ev_missing".into()],
        ..finding("f1", "snap_1")
    };

    log.refused(AGENT_A, SUBMITTED, &reproduced);
    reproduced.reproduced = false;
    log.add(AGENT_A, SUBMITTED, &reproduced);
}

#[test]
fn only_the_human_actor_can_decide() {
    let mut log = started();
    log.passing().signoffs();

    log.refused(AGENT_A, DECIDED, decision(Outcome::Accept, "", vec![]));
    log.refused(TOOL, DECIDED, decision(Outcome::Accept, "", vec![]));
}

#[test]
fn a_rejection_or_cancel_ends_the_review() {
    for (outcome, want) in [
        (Outcome::Reject, Status::Rejected),
        (Outcome::Cancel, Status::Cancelled),
    ] {
        let mut log = started();
        log.add(HUMAN, DECIDED, decision(outcome, "no", vec![]));

        assert_eq!(log.status().0, want);
        log.refused(AGENT_A, SUBMITTED, finding("f9", "snap_1"));
    }
}

#[test]
fn a_rejection_carries_line_comments_in_place_of_a_reason() {
    let comments = vec![Comment {
        code: "func A() {}".into(),
        ..comment("a.go", 3, "new", "Add a test.")
    }];
    let mut log = started();
    log.add(
        HUMAN,
        DECIDED,
        decision(Outcome::Reject, "", comments.clone()),
    );

    let (status, reasons) = log.status();
    assert_eq!(status, Status::Rejected);
    assert_eq!(reasons, vec!["1 line comment from the human".to_string()]);
    assert_eq!(log.fold().decision.unwrap().comments, comments);
}

#[test]
fn a_rejection_needs_a_reason_or_a_comment() {
    let log = started();
    log.refused(HUMAN, DECIDED, decision(Outcome::Reject, "", vec![]));
    log.refused(
        HUMAN,
        DECIDED,
        decision(Outcome::Cancel, "", vec![comment("a.go", 1, "new", "x")]),
    );
    log.refused(
        HUMAN,
        DECIDED,
        decision(Outcome::Reject, "", vec![comment("a.go", 0, "new", "x")]),
    );
    log.refused(
        HUMAN,
        DECIDED,
        decision(Outcome::Reject, "", vec![comment("a.go", 1, "new", " ")]),
    );
}

#[test]
fn a_rejection_with_a_reason_and_comments_lists_both() {
    let comments = vec![
        comment("a.go", 3, "new", "x"),
        comment("b.go", 1, "old", "y"),
    ];
    let mut log = started();
    log.add(
        HUMAN,
        DECIDED,
        decision(Outcome::Reject, "wrong approach", comments),
    );

    let (_, reasons) = log.status();

    assert_eq!(
        reasons,
        vec!["wrong approach", "2 line comments from the human"]
    );
}

#[test]
fn fold_refuses_a_stored_event_that_breaks_the_rules() {
    let mut log = started();
    let bad = log.event(AGENT_A, DECIDED, decision(Outcome::Accept, "", vec![]));
    log.events.push(bad);

    let err = Review::fold(&log.events).unwrap_err();

    assert!(
        err.to_string()
            .starts_with("event 2 (decision_recorded by agent_a) breaks the review rules"),
        "{err}"
    );
}

#[test]
fn b_assesses_a_finding_of_a_only_after_its_own_discovery() {
    let mut log = started();
    log.passing().finding(AGENT_A, "f1");
    let assessment = Assessment {
        finding: "f1".into(),
        snapshot: "snap_1".into(),
        stance: Stance::Confirmed,
        ..Assessment::default()
    };

    let err = log.refused(AGENT_B, ASSESSED, &assessment);
    log.finding(AGENT_B, "b1")
        .discovered(AGENT_B, &["b1"])
        .add(AGENT_B, ASSESSED, &assessment);

    assert!(err.to_string().contains("discover"), "{err}");
    let review = log.fold();
    let got = &review.discoveries[AGENT_B];
    assert_eq!(got.snapshot, "snap_1");
    assert_eq!(got.findings, vec!["b1"]);
}

#[test]
fn a_discovery_on_an_older_snapshot_does_not_let_b_assess() {
    let mut log = started();
    log.passing()
        .discovered(AGENT_B, &[])
        .add(TOOL, REPLACED, snapshot("snap_2"))
        .add(AGENT_A, SUBMITTED, finding("f1", "snap_2"));

    log.refused(
        AGENT_B,
        ASSESSED,
        Assessment {
            finding: "f1".into(),
            snapshot: "snap_2".into(),
            stance: Stance::Confirmed,
            ..Assessment::default()
        },
    );
}

#[test]
fn a_discovery_is_recorded_once_and_only_lists_the_agents_own_findings() {
    let mut log = started();
    log.passing().finding(AGENT_A, "f1");

    log.refused(AGENT_B, DISCOVERED, discovery(&["f1"]));
    log.refused(AGENT_B, DISCOVERED, discovery(&["missing"]));
    log.refused(HUMAN, DISCOVERED, discovery(&[]));
    log.refused(
        AGENT_B,
        DISCOVERED,
        DiscoveryPayload {
            snapshot: "snap_1".into(),
            ..DiscoveryPayload::default()
        },
    );
    log.discovered(AGENT_B, &[]);
    log.refused(AGENT_B, DISCOVERED, discovery(&[]));
}

#[test]
fn a_decision_without_an_outcome_is_refused() {
    let mut log = started();
    log.passing().signoffs();

    log.refused(HUMAN, DECIDED, serde_json::json!({"snapshot": "snap_1"}));
}

#[test]
fn an_unknown_stance_is_refused() {
    let mut log = started();
    log.passing().finding(AGENT_A, "f1");

    log.refused(
        AGENT_A,
        ASSESSED,
        serde_json::json!({"finding": "f1", "snapshot": "snap_1", "stance": "maybe"}),
    );
}
