use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use folio_domain::audit::Archived;
use folio_domain::{
    DecisionContent, DecisionStatus, EntryKind, FeedbackAnchor, FeedbackKind, FeedbackStatus,
    HandoffOutcome, InterviewOption, InterviewStatus, InterviewTerm, PlanStatus, Priority,
    SearchKind, Size, Status, Wayfinder,
};

#[derive(Clone, Debug, Default)]
pub struct NewTicket {
    pub title: String,
    pub body: String,
    pub priority: Priority,
    pub size: Option<Size>,
    pub parent: Option<String>,
    pub plan: Option<String>,
    pub tags: Vec<String>,
    pub note: String,
    pub assignee: String,
    pub due_date: Option<DateTime<Utc>>,
    pub external_ref: String,
    pub wayfinder: Option<Wayfinder>,
    pub depends_on: Vec<String>,
    pub status: Option<Status>,
    pub slug: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct TicketUpdate {
    pub slug: Option<String>,
    pub expected_updated_at: Option<DateTime<Utc>>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub priority: Option<Priority>,
    pub size: Option<Size>,
    pub note: Option<String>,
    pub tags: Option<Vec<String>>,
    pub parent: Option<Option<String>>,
    pub plan: Option<Option<String>>,
    pub archived: Option<bool>,
    pub assignee: Option<String>,
    pub due_date: Option<Option<DateTime<Utc>>>,
    pub external_ref: Option<String>,
    pub wayfinder: Option<Option<Wayfinder>>,
    pub depends_on: Option<Vec<String>>,
    pub related_to: Option<Vec<String>>,
    pub status: Option<Status>,
    pub force: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NewPlan {
    pub title: String,
    pub goal: String,
    pub ticket: Option<String>,
    pub status: PlanStatus,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanUpdate {
    pub title: Option<String>,
    pub goal: Option<String>,
    pub ticket: Option<Option<String>>,
    pub status: Option<PlanStatus>,
    pub tags: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectUpdate {
    pub name: Option<String>,
    pub description: Option<String>,
    pub require_verify: Option<bool>,
    pub capture: Option<folio_domain::CapturePolicy>,
    pub archived: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryUpdate {
    pub slug: Option<String>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub ticket: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
    pub branch: Option<String>,
    pub pr: Option<String>,
    pub external_ref: Option<String>,
    pub meta: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryOrigin {
    pub branch: String,
    pub pr: String,
    pub external_ref: String,
}

#[derive(Clone, Debug)]
pub struct NewEntry {
    pub origin: EntryOrigin,
    pub project: String,
    pub kind: EntryKind,
    pub ticket: Option<String>,
    pub plan: Option<String>,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub body: String,
    pub tags: Vec<String>,
    pub outcome: Option<HandoffOutcome>,
    pub meta: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct NewKnowledge {
    pub title: String,
    pub slug: Option<String>,
    pub body: String,
    pub tags: Vec<String>,
    pub meta: BTreeMap<String, String>,
    pub symptom: String,
    pub errors: Vec<String>,
    pub cause: String,
    pub fix: String,
    pub verification: String,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnowledgeUpdate {
    pub slug: Option<String>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub tags: Option<Vec<String>>,
    pub symptom: Option<String>,
    pub errors: Option<Vec<String>>,
    pub cause: Option<String>,
    pub fix: Option<String>,
    pub verification: Option<String>,
    pub source: Option<String>,
    pub meta: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct SearchQuery {
    pub text: String,
    pub project: Option<String>,
    pub kind: Option<SearchKind>,
}

#[derive(Clone, Debug)]
pub struct NewDecision {
    pub content: DecisionContent,
    pub issue: Option<String>,
    pub interview_id: Option<String>,
    pub question_id: String,
    pub supersedes: Option<u32>,
    pub created_by: String,
    pub slug: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct DecisionFilter {
    pub status: Option<DecisionStatus>,
    pub query: Option<String>,
    pub archived: Archived,
}

#[derive(Clone, Debug, Default)]
pub struct KnowledgeFilter {
    pub tags: Vec<String>,
    pub query: Option<String>,
    pub archived: Archived,
    pub deleted: bool,
}

#[derive(Clone, Debug)]
pub struct NewInterview {
    pub topic: String,
    pub issue: Option<String>,
    pub terms: Vec<InterviewTerm>,
    pub created_by: String,
}

#[derive(Clone, Debug)]
pub struct NewQuestion {
    pub title: String,
    pub body: String,
    pub options: Vec<InterviewOption>,
    pub deps: Vec<String>,
    pub round: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct InterviewFilter {
    pub status: Option<InterviewStatus>,
    pub archived: Archived,
}

#[derive(Clone, Debug)]
pub struct NewAnswer {
    pub option: Option<String>,
    pub text: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NewFeedback {
    pub issue: Option<String>,
    pub kind: FeedbackKind,
    pub page: String,
    pub host: String,
    pub widget_id: String,
    pub anchor: FeedbackAnchor,
    pub content: String,
    pub author: String,
}

#[derive(Clone, Debug)]
pub struct NewFeedbackMessage {
    pub author: String,
    pub content: String,
}

#[derive(Clone, Debug)]
pub struct NewFeedbackCorrection {
    pub author: String,
    pub content: String,
}

#[derive(Clone, Debug, Default)]
pub struct FeedbackFilter {
    pub status: Option<FeedbackStatus>,
    pub archived: Archived,
}
