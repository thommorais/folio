use std::collections::BTreeMap;
use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::store::Event;

pub const AGENT_A: &str = "agent_a";
pub const AGENT_B: &str = "agent_b";
pub const HUMAN: &str = "human";
pub const TOOL: &str = "folio-review";

pub const AGENTS: [&str; 2] = [AGENT_A, AGENT_B];

pub const STARTED: &str = "review_started";
pub const VERIFIED: &str = "verification_recorded";
pub const EVIDENCED: &str = "evidence_recorded";
pub const SUBMITTED: &str = "finding_submitted";
pub const DISCOVERED: &str = "discovery_completed";
pub const ASSESSED: &str = "assessment_submitted";
pub const DISPOSED: &str = "disposition_set";
pub const SIGNED_OFF: &str = "agent_signed_off";
pub const EXHAUSTED: &str = "budget_exhausted";
pub const REPLACED: &str = "snapshot_replaced";
pub const DECIDED: &str = "decision_recorded";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    InReview,
    Incomplete,
    Disputed,
    AwaitingHuman,
    NeedsHuman,
    AcceptedConsensus,
    AcceptedOverride,
    Rejected,
    Cancelled,
    Stale,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::InReview => "in_review",
            Status::Incomplete => "incomplete",
            Status::Disputed => "disputed",
            Status::AwaitingHuman => "awaiting_human",
            Status::NeedsHuman => "needs_human",
            Status::AcceptedConsensus => "accepted_consensus",
            Status::AcceptedOverride => "accepted_override",
            Status::Rejected => "rejected",
            Status::Cancelled => "cancelled",
            Status::Stale => "stale",
        }
    }

    pub fn is_accepted(self) -> bool {
        matches!(self, Status::AcceptedConsensus | Status::AcceptedOverride)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    #[default]
    Confirmed,
    Disputed,
    NeedsEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    #[default]
    Open,
    Fixed,
    Dismissed,
    AcceptedRisk,
    Obsolete,
}

impl Disposition {
    pub fn as_str(self) -> &'static str {
        match self {
            Disposition::Open => "open",
            Disposition::Fixed => "fixed",
            Disposition::Dismissed => "dismissed",
            Disposition::AcceptedRisk => "accepted_risk",
            Disposition::Obsolete => "obsolete",
        }
    }
}

impl fmt::Display for Disposition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Accept,
    Reject,
    Cancel,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Accept => "accept",
            Outcome::Reject => "reject",
            Outcome::Cancel => "cancel",
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

fn is_false(value: &bool) -> bool {
    !value
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StartedPayload {
    pub snapshot: String,
    pub base: String,
    pub head: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub goal: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ticket: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VerifiedPayload {
    pub snapshot: String,
    pub checks: BTreeMap<String, String>,
    pub required: Vec<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub incomplete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Evidence {
    pub id: String,
    pub snapshot: String,
    pub kind: String,
    #[serde(rename = "ref")]
    pub reference: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Citation {
    pub file: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub line: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Location {
    pub file: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub symbol: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Finding {
    pub id: String,
    pub snapshot: String,
    pub category: String,
    pub severity: String,
    pub claim: String,
    pub trigger: String,
    pub impact: String,
    pub location: Location,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub citations: Vec<Citation>,
    #[serde(skip_serializing_if = "is_false")]
    pub reproduced: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub author: String,
    pub disposition: Disposition,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub stances: BTreeMap<String, Stance>,
}

impl Finding {
    pub fn is_disputed(&self) -> bool {
        self.stances
            .values()
            .any(|stance| *stance != Stance::Confirmed)
    }

    pub fn state(&self) -> &'static str {
        if self.disposition == Disposition::Open && self.is_disputed() {
            Status::Disputed.as_str()
        } else {
            self.disposition.as_str()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub model: String,
    pub prompt: String,
    pub schema: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscoveryPayload {
    pub snapshot: String,
    pub findings: Vec<String>,
    pub run: Run,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Assessment {
    pub finding: String,
    pub snapshot: String,
    pub stance: Stance,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rationale: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub citations: Vec<Citation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<Run>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DispositionPayload {
    pub finding: String,
    pub disposition: Disposition,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SnapshotPayload {
    pub snapshot: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExhaustedPayload {
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Comment {
    pub file: String,
    pub line: u32,
    pub side: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub code: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionPayload {
    #[serde(default)]
    pub snapshot: String,
    pub outcome: Outcome,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Comment>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
}

impl DecisionPayload {
    fn reasons(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.reason.is_empty() {
            out.push(self.reason.clone());
        }
        match self.comments.len() {
            0 => {}
            1 => out.push("1 line comment from the human".into()),
            n => out.push(format!("{n} line comments from the human")),
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct RuleError(pub String);

macro_rules! rule {
    ($($arg:tt)*) => { Err(RuleError(format!($($arg)*))) };
}

#[derive(Debug, Clone, thiserror::Error)]
#[error("event {seq} ({action} by {actor}) breaks the review rules: {source}")]
pub struct FoldError {
    pub seq: u64,
    pub action: String,
    pub actor: String,
    pub source: RuleError,
}

#[derive(Debug, Clone, Default)]
pub struct Review {
    pub start: StartedPayload,
    pub snapshot: String,
    pub revision: u64,
    pub verification: Option<VerifiedPayload>,
    pub findings: Vec<Finding>,
    pub evidence: BTreeMap<String, Evidence>,
    pub discoveries: BTreeMap<String, DiscoveryPayload>,
    pub sign_offs: BTreeMap<String, String>,
    pub exhausted: bool,
    pub decision: Option<DecisionPayload>,
    started: bool,
}

fn decode<T: DeserializeOwned>(event: &Event) -> Result<T, RuleError> {
    serde_json::from_str(event.payload_str())
        .map_err(|err| RuleError(format!("the {} payload is not valid: {err}", event.action)))
}

impl Review {
    pub fn fold(events: &[Event]) -> Result<Review, FoldError> {
        let mut review = Review::default();
        for event in events {
            review.check(event).map_err(|source| FoldError {
                seq: event.seq,
                action: event.action.clone(),
                actor: event.actor.clone(),
                source,
            })?;
            review.apply(event);
        }
        Ok(review)
    }

    pub fn finding(&self, id: &str) -> Option<&Finding> {
        self.findings.iter().find(|finding| finding.id == id)
    }

    fn finding_mut(&mut self, id: &str) -> Option<&mut Finding> {
        self.findings.iter_mut().find(|finding| finding.id == id)
    }

    pub fn check(&self, event: &Event) -> Result<(), RuleError> {
        if !self.started {
            if event.action != STARTED {
                return rule!("the review has not started");
            }
            if event.actor != TOOL {
                return rule!("only {TOOL} starts a review");
            }
            let payload: StartedPayload = decode(event)?;
            if payload.snapshot.is_empty() {
                return rule!("a review needs a snapshot");
            }
            return Ok(());
        }
        if let Some(decision) = &self.decision
            && decision.snapshot == self.snapshot
            && decision.outcome != Outcome::Accept
        {
            return rule!("the review is {}", self.terminal());
        }
        match event.action.as_str() {
            STARTED => rule!("the review has already started"),
            VERIFIED => {
                let payload: VerifiedPayload = self.by(event, &[TOOL])?;
                self.current(&payload.snapshot)
            }
            EVIDENCED => {
                let payload: Evidence = self.by(event, &[TOOL])?;
                if payload.id.is_empty() || payload.kind.is_empty() {
                    return rule!("evidence needs an id and a kind");
                }
                if self.evidence.contains_key(&payload.id) {
                    return rule!("evidence {} already exists", payload.id);
                }
                self.current(&payload.snapshot)
            }
            SUBMITTED => {
                let payload: Finding = self.by(event, &AGENTS)?;
                self.current(&payload.snapshot)?;
                if payload.id.is_empty()
                    || payload.claim.is_empty()
                    || payload.trigger.is_empty()
                    || payload.impact.is_empty()
                    || payload.location.file.is_empty()
                {
                    return rule!(
                        "a finding needs an id, a claim, a trigger, an impact and a file"
                    );
                }
                if self.finding(&payload.id).is_some() {
                    return rule!("finding {} already exists", payload.id);
                }
                if payload.reproduced {
                    return self.proven(&payload.evidence);
                }
                Ok(())
            }
            DISCOVERED => {
                let payload: DiscoveryPayload = self.by(event, &AGENTS)?;
                self.current(&payload.snapshot)?;
                let run = &payload.run;
                if run.model.is_empty() || run.prompt.is_empty() || run.schema.is_empty() {
                    return rule!(
                        "a discovery needs the model, the prompt hash and the schema version"
                    );
                }
                if self.discovered(&event.actor) {
                    return rule!("{} already ran discover on {}", event.actor, self.snapshot);
                }
                for id in &payload.findings {
                    let own = self.finding(id).is_some_and(|finding| {
                        finding.author == event.actor && finding.snapshot == self.snapshot
                    });
                    if !own {
                        return rule!(
                            "finding {id} is not a finding of {} on {}",
                            event.actor,
                            self.snapshot
                        );
                    }
                }
                Ok(())
            }
            ASSESSED => {
                let payload: Assessment = self.by(event, &AGENTS)?;
                self.current(&payload.snapshot)?;
                let Some(finding) = self.finding(&payload.finding) else {
                    return rule!("finding {} does not exist", payload.finding);
                };
                if event.actor == AGENT_B && finding.author == AGENT_A && !self.discovered(AGENT_B)
                {
                    return rule!(
                        "{AGENT_B} must run discover on {} before it assesses the findings of {AGENT_A}",
                        self.snapshot
                    );
                }
                Ok(())
            }
            DISPOSED => {
                let payload: DispositionPayload = self.by(event, &[AGENT_A, AGENT_B, HUMAN])?;
                if self.finding(&payload.finding).is_none() {
                    return rule!("finding {} does not exist", payload.finding);
                }
                if event.actor == HUMAN {
                    if payload.reason.is_empty() {
                        return rule!("a human disposition needs a reason");
                    }
                    return Ok(());
                }
                if !matches!(
                    payload.disposition,
                    Disposition::Fixed | Disposition::Obsolete
                ) {
                    return rule!(
                        "only the human can set a finding to {}",
                        payload.disposition
                    );
                }
                self.proven(&payload.evidence)
            }
            SIGNED_OFF => {
                let payload: SnapshotPayload = self.by(event, &AGENTS)?;
                self.current(&payload.snapshot)?;
                if let Some(open) = self
                    .findings
                    .iter()
                    .find(|finding| finding.disposition == Disposition::Open)
                {
                    return rule!("finding {} is still open", open.id);
                }
                Ok(())
            }
            EXHAUSTED => self.by::<ExhaustedPayload>(event, &[TOOL]).map(drop),
            REPLACED => {
                let payload: SnapshotPayload = self.by(event, &[TOOL])?;
                if payload.snapshot.is_empty() || payload.snapshot == self.snapshot {
                    return rule!("a replacement needs a new snapshot");
                }
                Ok(())
            }
            DECIDED => {
                let payload: DecisionPayload = self.by(event, &[HUMAN])?;
                self.current(&payload.snapshot)?;
                self.check_decision(&payload)
            }
            other => rule!("action {other:?} is not known"),
        }
    }

    fn check_decision(&self, payload: &DecisionPayload) -> Result<(), RuleError> {
        match payload.outcome {
            Outcome::Accept => {
                let gaps = self.gaps();
                if !gaps.is_empty() && payload.reason.is_empty() {
                    return rule!("an acceptance over open gaps needs a reason: {gaps:?}");
                }
            }
            Outcome::Reject => {
                if payload.reason.is_empty() && payload.comments.is_empty() {
                    return rule!("a reject needs a reason or a line comment");
                }
            }
            Outcome::Cancel => {
                if payload.reason.is_empty() {
                    return rule!("a cancel needs a reason");
                }
            }
        }
        if !payload.comments.is_empty() && payload.outcome != Outcome::Reject {
            return rule!("only a reject carries line comments");
        }
        if payload
            .comments
            .iter()
            .any(|c| c.file.is_empty() || c.line < 1 || c.text.trim().is_empty())
        {
            return rule!("a line comment needs a file, a line and a text");
        }
        Ok(())
    }

    fn apply(&mut self, event: &Event) {
        self.revision = event.seq;
        match event.action.as_str() {
            STARTED => {
                self.start = decode(event).unwrap_or_default();
                self.snapshot = self.start.snapshot.clone();
                self.started = true;
            }
            VERIFIED => self.verification = decode(event).ok(),
            EVIDENCED => {
                if let Ok(evidence) = decode::<Evidence>(event) {
                    self.evidence.insert(evidence.id.clone(), evidence);
                }
            }
            SUBMITTED => {
                if let Ok(mut finding) = decode::<Finding>(event) {
                    finding.author = event.actor.clone();
                    finding.disposition = Disposition::Open;
                    finding.stances = BTreeMap::from([(event.actor.clone(), Stance::Confirmed)]);
                    self.findings.push(finding);
                }
            }
            DISCOVERED => {
                if let Ok(discovery) = decode(event) {
                    self.discoveries.insert(event.actor.clone(), discovery);
                }
            }
            ASSESSED => {
                if let Ok(assessment) = decode::<Assessment>(event)
                    && let Some(finding) = self.finding_mut(&assessment.finding)
                {
                    finding
                        .stances
                        .insert(event.actor.clone(), assessment.stance);
                }
            }
            DISPOSED => {
                if let Ok(payload) = decode::<DispositionPayload>(event)
                    && let Some(finding) = self.finding_mut(&payload.finding)
                {
                    finding.disposition = payload.disposition;
                }
            }
            SIGNED_OFF => {
                if let Ok(payload) = decode::<SnapshotPayload>(event) {
                    self.sign_offs.insert(event.actor.clone(), payload.snapshot);
                }
            }
            EXHAUSTED => self.exhausted = true,
            REPLACED => {
                if let Ok(payload) = decode::<SnapshotPayload>(event) {
                    self.snapshot = payload.snapshot;
                    self.verification = None;
                    self.decision = None;
                }
            }
            DECIDED => self.decision = decode(event).ok(),
            _ => {}
        }
    }

    pub fn status(&self, live: &str) -> (Status, Vec<String>) {
        if let Some(decision) = &self.decision
            && decision.outcome != Outcome::Accept
        {
            return (self.terminal(), decision.reasons());
        }
        if live != self.snapshot {
            return (
                Status::Stale,
                vec![format!(
                    "the code is now {live}, the review is on {}",
                    self.snapshot
                )],
            );
        }
        let mut gaps = self.gaps();
        if let Some(decision) = &self.decision {
            if gaps.is_empty() {
                return (Status::AcceptedConsensus, Vec::new());
            }
            gaps.push(format!("override reason: {}", decision.reason));
            return (Status::AcceptedOverride, gaps);
        }
        let status = if !self.check_gaps().is_empty() {
            Status::Incomplete
        } else if self.exhausted {
            Status::NeedsHuman
        } else if self.is_disputed() {
            Status::Disputed
        } else if gaps.is_empty() {
            Status::AwaitingHuman
        } else {
            Status::InReview
        };
        (status, gaps)
    }

    fn terminal(&self) -> Status {
        match self.decision.as_ref().map(|decision| decision.outcome) {
            Some(Outcome::Reject) => Status::Rejected,
            _ => Status::Cancelled,
        }
    }

    fn check_gaps(&self) -> Vec<String> {
        let Some(verification) = &self.verification else {
            return vec![format!("no verification run on {}", self.snapshot)];
        };
        verification
            .required
            .iter()
            .filter_map(|name| {
                let state = verification.checks.get(name).map_or("", String::as_str);
                match state {
                    "pass" => None,
                    "" => Some(format!("required check {name} is missing")),
                    state => Some(format!("required check {name} is {state}")),
                }
            })
            .collect()
    }

    pub fn gaps(&self) -> Vec<String> {
        let mut gaps = self.check_gaps();
        for finding in &self.findings {
            if finding.disposition != Disposition::Open {
                continue;
            }
            let state = if finding.is_disputed() {
                "disputed"
            } else {
                "open"
            };
            gaps.push(format!("finding {} is {state}", finding.id));
        }
        for agent in AGENTS {
            if self.sign_offs.get(agent) != Some(&self.snapshot) {
                gaps.push(format!("{agent} has not signed off on {}", self.snapshot));
            }
        }
        gaps
    }

    fn is_disputed(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.disposition == Disposition::Open && finding.is_disputed())
    }

    fn discovered(&self, actor: &str) -> bool {
        self.discoveries
            .get(actor)
            .is_some_and(|discovery| discovery.snapshot == self.snapshot)
    }

    fn current(&self, snapshot: &str) -> Result<(), RuleError> {
        if snapshot != self.snapshot {
            return rule!(
                "snapshot {snapshot} is not the current snapshot {}",
                self.snapshot
            );
        }
        Ok(())
    }

    fn proven(&self, ids: &[String]) -> Result<(), RuleError> {
        if ids.is_empty() {
            return rule!("this needs evidence recorded on the current snapshot");
        }
        for id in ids {
            let Some(evidence) = self.evidence.get(id) else {
                return rule!("evidence {id} does not exist");
            };
            if evidence.snapshot != self.snapshot {
                return rule!(
                    "evidence {id} is from snapshot {}, not the current snapshot {}",
                    evidence.snapshot,
                    self.snapshot
                );
            }
        }
        Ok(())
    }

    fn by<T: DeserializeOwned>(&self, event: &Event, actors: &[&str]) -> Result<T, RuleError> {
        if !actors.contains(&event.actor.as_str()) {
            return rule!("{} cannot record {}", event.actor, event.action);
        }
        decode(event)
    }
}
