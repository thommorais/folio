use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use folio_domain::audit::Audit;
use folio_domain::{
    AnswerKind, CapturePolicy, Decision, DecisionContent, DecisionOption, DecisionStatus,
    DomainError, DomainResult, Entry, EntryKind, Feedback, FeedbackAnchor, FeedbackCorrection,
    FeedbackKind, FeedbackMessage, FeedbackStatus, Id, Interview, InterviewAction, InterviewAnswer,
    InterviewEvent, InterviewMessage, InterviewOption, InterviewQuestion, InterviewRecommendation,
    InterviewStatus, InterviewTerm, Knowledge, Plan, PlanStatus, Priority, Project, Provenance,
    QuestionStatus, Session, SessionStatus, Size, Slug, Status, Ticket, Wayfinder,
};
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frontmatter {
    #[serde(default = "schema_version")]
    pub schema: u32,
    pub id: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub client: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub domain: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub require_verify: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub capture: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub goal: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u8>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub assignee: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub external_ref: String,
    #[serde(default)]
    pub position: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wayfinder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interview: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terms: Vec<InterviewTermFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub questions: Vec<InterviewQuestionFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handled: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub feedback_kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub host: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub widget_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<FeedbackAnchorFile>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<FeedbackMessageFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corrections: Vec<FeedbackCorrectionFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<InterviewActionFile>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub agent: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source_session_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cwd: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub git_branch: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub git_base: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub event_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_to: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_entry: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub created_by: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub branch: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pr: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub context: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub chosen: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub decision_outcome: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drivers: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<DecisionOptionFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub positive: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub negative: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub symptom: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cause: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fix: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub verification: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, String>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub archived_by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub deleted_by: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub updated_by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn schema_version() -> u32 {
    SCHEMA_VERSION
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn one() -> u32 {
    1
}

fn open_question() -> String {
    "open".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewActionFile {
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeedbackAnchorFile {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub xpath: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeedbackMessageFile {
    pub id: String,
    pub author: String,
    pub content: String,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeedbackCorrectionFile {
    pub id: String,
    pub author: String,
    pub content: String,
    #[serde(default)]
    pub resolved: bool,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewTermFile {
    pub term: String,
    pub definition: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avoid: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewOptionFile {
    pub key: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewRecommendationFile {
    pub option: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewAnswerFile {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewMessageFile {
    pub role: String,
    pub body: String,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterviewQuestionFile {
    pub id: String,
    #[serde(default = "one")]
    pub round: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deps: Vec<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub body: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<InterviewOptionFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<InterviewRecommendationFile>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub durable: bool,
    #[serde(default = "open_question")]
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<InterviewAnswerFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thread: Vec<InterviewMessageFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecisionOptionFile {
    pub key: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pros: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cons: Vec<String>,
}

impl Frontmatter {
    fn blank() -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: String::new(),
            kind: String::new(),
            project: None,
            slug: None,
            title: String::new(),
            name: String::new(),
            description: String::new(),
            client: String::new(),
            domain: String::new(),
            require_verify: false,
            capture: String::new(),
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            assignee: String::new(),
            due_date: None,
            external_ref: String::new(),
            position: 0,
            wayfinder: None,
            number: None,
            version: 0,
            issue: None,
            interview: None,
            handled: None,
            question: String::new(),
            supersedes: None,
            superseded_by: None,
            superseded_at: None,
            decided_at: None,
            terms: Vec::new(),
            questions: Vec::new(),
            finished_at: None,
            feedback_kind: String::new(),
            page: String::new(),
            host: String::new(),
            widget_id: String::new(),
            anchor: None,
            content: String::new(),
            messages: Vec::new(),
            corrections: Vec::new(),
            seq: None,
            at: None,
            actions: Vec::new(),
            agent: String::new(),
            source_session_id: String::new(),
            cwd: String::new(),
            git_branch: String::new(),
            git_base: String::new(),
            model: String::new(),
            started_at: None,
            ended_at: None,
            event_count: 0,
            parent: None,
            plan: None,
            ticket: None,
            depends_on: Vec::new(),
            related_to: Vec::new(),
            tags: Vec::new(),
            note: None,
            resolution: None,
            resolution_entry: None,
            created_by: String::new(),
            branch: String::new(),
            pr: String::new(),
            outcome: None,
            context: String::new(),
            chosen: String::new(),
            decision_outcome: String::new(),
            why: String::new(),
            drivers: Vec::new(),
            options: Vec::new(),
            positive: Vec::new(),
            negative: Vec::new(),
            links: Vec::new(),
            symptom: String::new(),
            errors: Vec::new(),
            cause: String::new(),
            fix: String::new(),
            verification: String::new(),
            source: String::new(),
            meta: BTreeMap::new(),
            archived: false,
            archived_at: None,
            archived_by: String::new(),
            deleted_at: None,
            deleted_by: String::new(),
            updated_by: String::new(),
            closed_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn with_audit(mut self, audit: &Audit) -> Self {
        self.archived = audit.archived;
        self.archived_at = audit.archived_at;
        self.archived_by = audit.archived_by.clone();
        self.deleted_at = audit.deleted_at;
        self.deleted_by = audit.deleted_by.clone();
        self.updated_by = audit.updated_by.clone();
        self
    }

    fn audit(&self) -> Audit {
        Audit {
            updated_by: self.updated_by.clone(),
            archived: self.archived,
            archived_at: self.archived_at,
            archived_by: self.archived_by.clone(),
            deleted_at: self.deleted_at,
            deleted_by: self.deleted_by.clone(),
        }
    }
}

impl Frontmatter {
    pub fn project(project: &Project) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: project.id.to_string(),
            kind: "project".to_string(),
            project: None,
            slug: Some(project.slug.to_string()),
            title: String::new(),
            name: project.name.clone(),
            description: project.description.clone(),
            client: project.client.clone(),
            domain: project.domain.clone(),
            require_verify: project.require_verify,
            capture: match project.capture {
                CapturePolicy::Full => String::new(),
                policy => policy.as_str().to_string(),
            },
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            parent: None,
            plan: None,
            ticket: None,
            depends_on: Vec::new(),
            tags: Vec::new(),
            note: None,
            resolution: None,
            outcome: None,
            meta: BTreeMap::new(),
            created_at: project.created_at,
            updated_at: project.updated_at,
            ..Self::blank()
        }
        .with_audit(&project.audit)
    }

    pub fn ticket(ticket: &Ticket) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: ticket.id.to_string(),
            kind: "ticket".to_string(),
            project: Some(ticket.project_id.to_string()),
            slug: Some(ticket.slug.to_string()),
            title: ticket.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: String::new(),
            status: Some(ticket.status.as_str().to_string()),
            priority: Some(ticket.priority.as_str().to_string()),
            size: ticket.size.map(Size::points),
            assignee: ticket.assignee.clone(),
            due_date: ticket.due_date,
            external_ref: ticket.external_ref.clone(),
            position: ticket.position,
            wayfinder: ticket
                .wayfinder
                .map(|wayfinder| wayfinder.as_str().to_string()),
            parent: ticket.parent_id.as_ref().map(ToString::to_string),
            plan: ticket.plan_id.as_ref().map(ToString::to_string),
            ticket: None,
            depends_on: ticket.depends_on.iter().map(ToString::to_string).collect(),
            related_to: ticket.related_to.iter().map(ToString::to_string).collect(),
            tags: ticket.tags.clone(),
            note: non_empty(&ticket.note),
            resolution: non_empty(&ticket.resolution),
            resolution_entry: ticket.resolution_entry.as_ref().map(ToString::to_string),
            created_by: ticket.created_by.clone(),
            outcome: None,
            meta: BTreeMap::new(),
            started_at: ticket.started_at,
            closed_at: ticket.closed_at,
            created_at: ticket.created_at,
            updated_at: ticket.updated_at,
            ..Self::blank()
        }
        .with_audit(&ticket.audit)
    }

    pub fn plan(plan: &Plan) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: plan.id.to_string(),
            kind: "plan".to_string(),
            project: Some(plan.project_id.to_string()),
            slug: Some(plan.slug.to_string()),
            title: plan.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: plan.goal.clone(),
            status: Some(plan.status.as_str().to_string()),
            priority: None,
            size: None,
            parent: None,
            plan: None,
            ticket: plan.ticket_id.as_ref().map(ToString::to_string),
            depends_on: Vec::new(),
            tags: plan.tags.clone(),
            created_by: plan.created_by.clone(),
            note: None,
            resolution: None,
            outcome: None,
            meta: BTreeMap::new(),
            archived: false,
            created_at: plan.created_at,
            updated_at: plan.updated_at,
            ..Self::blank()
        }
        .with_audit(&plan.audit)
    }

    pub fn entry(entry: &Entry) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: entry.id.to_string(),
            kind: entry.kind.as_str().to_string(),
            project: Some(entry.project_id.to_string()),
            slug: entry.slug.as_ref().map(ToString::to_string),
            title: entry.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            parent: None,
            plan: entry.plan_id.as_ref().map(ToString::to_string),
            ticket: entry.ticket_id.as_ref().map(ToString::to_string),
            depends_on: Vec::new(),
            related_to: Vec::new(),
            tags: entry.tags.clone(),
            branch: entry.branch.clone(),
            pr: entry.pr.clone(),
            external_ref: entry.external_ref.clone(),
            created_by: entry.created_by.clone(),
            note: None,
            resolution: None,
            outcome: entry.outcome().map(|outcome| outcome.as_str().to_string()),
            meta: entry.meta.clone(),
            archived: false,
            created_at: entry.created_at,
            updated_at: entry.updated_at,
            ..Self::blank()
        }
        .with_audit(&entry.audit)
    }

    pub fn knowledge(note: &Knowledge) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: note.id.to_string(),
            kind: "knowledge".to_string(),
            project: None,
            slug: Some(note.slug.to_string()),
            title: note.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            parent: None,
            plan: None,
            ticket: None,
            depends_on: Vec::new(),
            symptom: note.symptom.clone(),
            errors: note.errors.clone(),
            cause: note.cause.clone(),
            fix: note.fix.clone(),
            verification: note.verification.clone(),
            source: note.source.clone(),
            tags: note.tags.clone(),
            created_by: note.created_by.clone(),
            note: None,
            resolution: None,
            outcome: None,
            meta: note.meta.clone(),
            archived: false,
            created_at: note.created_at,
            updated_at: note.updated_at,
            ..Self::blank()
        }
        .with_audit(&note.audit)
    }

    pub fn decision(decision: &Decision) -> Self {
        let content = &decision.content;
        Self {
            schema: SCHEMA_VERSION,
            id: decision.id.to_string(),
            kind: "decision".to_string(),
            project: Some(decision.project_id.to_string()),
            number: Some(decision.number),
            slug: Some(decision.slug.to_string()),
            title: content.title.clone(),
            status: Some(decision.status.as_str().to_string()),
            version: decision.version,
            issue: decision.issue_id.as_ref().map(ToString::to_string),
            interview: decision.interview_id.clone(),
            question: decision.question_id.clone(),
            supersedes: decision.supersedes.as_ref().map(ToString::to_string),
            superseded_by: decision.superseded_by.as_ref().map(ToString::to_string),
            superseded_at: decision.superseded_at,
            decided_at: decision.decided_at,
            context: content.context.clone(),
            chosen: content.chosen.clone(),
            decision_outcome: content.outcome.clone(),
            why: content.why.clone(),
            drivers: content.drivers.clone(),
            options: content
                .options
                .iter()
                .map(DecisionOptionFile::from)
                .collect(),
            positive: content.positive.clone(),
            negative: content.negative.clone(),
            links: content.links.clone(),
            created_by: decision.created_by.clone(),
            created_at: decision.created_at,
            updated_at: decision.updated_at,
            ..Self::blank()
        }
        .with_audit(&decision.audit)
    }

    pub fn interview(interview: &Interview) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: interview.id.to_string(),
            kind: "interview".to_string(),
            project: Some(interview.project_id.to_string()),
            slug: Some(interview.slug.to_string()),
            title: interview.topic.clone(),
            status: Some(interview.status.as_str().to_string()),
            issue: interview.issue_id.as_ref().map(ToString::to_string),
            terms: interview
                .terms
                .iter()
                .map(InterviewTermFile::from)
                .collect(),
            questions: interview
                .questions
                .iter()
                .map(InterviewQuestionFile::from)
                .collect(),
            handled: (interview.handled > 0).then_some(interview.handled),
            created_by: interview.created_by.clone(),
            finished_at: interview.finished_at,
            created_at: interview.created_at,
            updated_at: interview.updated_at,
            ..Self::blank()
        }
        .with_audit(&interview.audit)
    }

    pub fn into_interview(self) -> DomainResult<Interview> {
        let audit = self.audit();
        let id = Id::parse(&self.id)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let slug = self.slug_slug()?;
        let status = match self.status.as_deref() {
            Some(value) => InterviewStatus::parse(value)?,
            None => InterviewStatus::Active,
        };
        let issue_id = match self.issue.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let terms = self
            .terms
            .into_iter()
            .map(|term| InterviewTerm::create(term.term, term.definition, term.avoid))
            .collect::<DomainResult<Vec<_>>>()?;
        let questions = self
            .questions
            .into_iter()
            .map(interview_question_from_file)
            .collect::<DomainResult<Vec<_>>>()?;
        let mut interview = Interview::create(
            id,
            project_id,
            slug,
            self.title,
            issue_id,
            self.created_by,
            self.created_at,
        )?;
        interview.status = status;
        interview.terms = terms;
        interview.questions = questions;
        interview.handled = self.handled.unwrap_or(0);
        interview.finished_at = self.finished_at;
        interview.updated_at = self.updated_at;
        interview.audit = audit;
        Ok(interview)
    }

    pub fn feedback(feedback: &Feedback) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: feedback.id.to_string(),
            kind: "feedback".to_string(),
            project: Some(feedback.project_id.to_string()),
            issue: feedback.issue_id.as_ref().map(ToString::to_string),
            status: Some(feedback.status.as_str().to_string()),
            feedback_kind: feedback.kind.as_str().to_string(),
            page: feedback.page.clone(),
            host: feedback.host.clone(),
            widget_id: feedback.widget_id.clone(),
            anchor: Some(FeedbackAnchorFile::from(&feedback.anchor)),
            content: feedback.content.clone(),
            messages: feedback
                .messages
                .iter()
                .map(FeedbackMessageFile::from)
                .collect(),
            corrections: feedback
                .corrections
                .iter()
                .map(FeedbackCorrectionFile::from)
                .collect(),
            created_by: feedback.author.clone(),
            created_at: feedback.created_at,
            updated_at: feedback.updated_at,
            ..Self::blank()
        }
        .with_audit(&feedback.audit)
    }

    pub fn into_feedback(self) -> DomainResult<Feedback> {
        let audit = self.audit();
        let id = Id::parse(&self.id)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let issue_id = match self.issue.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let kind = FeedbackKind::parse(&self.feedback_kind)?;
        let status = match self.status.as_deref() {
            Some(value) => FeedbackStatus::parse(value)?,
            None => FeedbackStatus::Open,
        };
        let anchor = self.anchor.map(FeedbackAnchor::from).unwrap_or_default();
        let mut feedback = Feedback::create(
            id,
            project_id,
            issue_id,
            kind,
            self.page,
            self.host,
            self.widget_id,
            anchor,
            self.created_by,
            self.content,
            self.created_at,
        )?;
        feedback.status = status;
        feedback.messages = self
            .messages
            .into_iter()
            .map(FeedbackMessage::from)
            .collect();
        feedback.corrections = self
            .corrections
            .into_iter()
            .map(FeedbackCorrection::from)
            .collect();
        feedback.updated_at = self.updated_at;
        feedback.audit = audit;
        Ok(feedback)
    }

    pub fn interview_event(event: &InterviewEvent) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: event.id.to_string(),
            kind: "interview_event".to_string(),
            project: Some(event.project_id.to_string()),
            interview: Some(event.interview_id.to_string()),
            seq: Some(event.seq),
            at: Some(event.at),
            actions: event
                .actions
                .iter()
                .map(InterviewActionFile::from)
                .collect(),
            created_at: event.created_at,
            updated_at: event.updated_at,
            ..Self::blank()
        }
    }

    pub fn into_interview_event(self) -> DomainResult<InterviewEvent> {
        let id = Id::parse(&self.id)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let interview_id = required_id(self.interview.as_deref(), "interview")?;
        let seq = self.seq.ok_or(DomainError::Required { field: "seq" })?;
        let at = self.at.ok_or(DomainError::Required { field: "at" })?;
        let actions = self
            .actions
            .into_iter()
            .map(InterviewAction::from)
            .collect::<Vec<_>>();
        let mut event = InterviewEvent::create(id, project_id, interview_id, seq, at, actions)?;
        event.created_at = self.created_at;
        event.updated_at = self.updated_at;
        Ok(event)
    }

    pub fn session(session: &Session) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: session.id.to_string(),
            kind: "session".to_string(),
            project: Some(session.project_id.to_string()),
            ticket: session.ticket_id.as_ref().map(ToString::to_string),
            title: session.title.clone(),
            status: Some(session.status.as_str().to_string()),
            agent: session.agent.clone(),
            source_session_id: session.source_session_id.clone(),
            cwd: session.cwd.clone(),
            git_branch: session.git_branch.clone(),
            git_base: session.git_base.clone(),
            model: session.model.clone(),
            started_at: Some(session.started_at),
            ended_at: session.ended_at,
            event_count: session.event_count,
            meta: session.meta.clone(),
            created_at: session.created_at,
            updated_at: session.updated_at,
            ..Self::blank()
        }
        .with_audit(&session.audit)
    }

    pub fn into_session(self) -> DomainResult<Session> {
        let audit = self.audit();
        let id = Id::parse(&self.id)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let started_at = self.started_at.ok_or(DomainError::Required {
            field: "started_at",
        })?;
        let status = match self.status.as_deref() {
            Some(value) => SessionStatus::parse(value)?,
            None => SessionStatus::Ended,
        };
        let mut session = Session::create(
            id,
            project_id,
            self.agent,
            self.source_session_id,
            self.title,
            self.cwd,
            self.git_branch,
            self.git_base,
            self.model,
            started_at,
            status,
            self.meta,
        )?;
        session.ticket_id = match self.ticket.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        session.ended_at = self.ended_at;
        session.event_count = self.event_count;
        session.created_at = self.created_at;
        session.updated_at = self.updated_at;
        session.audit = audit;
        Ok(session)
    }

    pub fn into_project(self) -> DomainResult<Project> {
        let audit = self.audit();
        if self.kind != "project" {
            return Err(invalid_kind("project", &self.kind));
        }
        let slug = self.slug_slug()?;
        let mut project = Project::create(
            Id::parse(&self.id)?,
            slug,
            self.name,
            self.description,
            self.created_at,
        )?;
        project.client = self.client;
        project.domain = self.domain;
        project.require_verify = self.require_verify;
        if !self.capture.is_empty() {
            project.capture = CapturePolicy::parse(&self.capture)?;
        }
        project.updated_at = self.updated_at;
        project.audit = audit;
        Ok(project)
    }

    pub fn into_ticket(self, body: String) -> DomainResult<Ticket> {
        let audit = self.audit();
        if self.kind != "ticket" {
            return Err(invalid_kind("ticket", &self.kind));
        }
        let project_id = required_id(self.project.as_deref(), "project")?;
        let slug = self.slug_slug()?;
        let priority = match self.priority.as_deref() {
            Some(value) => Priority::parse(value)?,
            None => Priority::Medium,
        };
        let size = match self.size {
            Some(value) => Some(Size::parse(value)?),
            None => None,
        };
        let parent_id = match self.parent.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let plan_id = match self.plan.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let depends_on = self
            .depends_on
            .iter()
            .map(|value| Id::parse(value))
            .collect::<DomainResult<Vec<_>>>()?;
        let mut ticket = Ticket::create(
            Id::parse(&self.id)?,
            project_id,
            slug,
            self.title,
            body,
            priority,
            size,
            parent_id,
            plan_id,
            self.tags,
            self.note.unwrap_or_default(),
            self.created_at,
        )?;
        ticket.status = match self.status.as_deref() {
            Some(value) => Status::parse(value)?,
            None => Status::Open,
        };
        ticket.resolution = self.resolution.unwrap_or_default();
        ticket.depends_on = depends_on;
        ticket.related_to = self
            .related_to
            .iter()
            .map(|value| Id::parse(value))
            .collect::<DomainResult<Vec<_>>>()?;
        ticket.assignee = self.assignee;
        ticket.due_date = self.due_date;
        ticket.external_ref = self.external_ref;
        ticket.position = self.position;
        ticket.wayfinder = match self.wayfinder {
            Some(value) if !value.trim().is_empty() => Some(Wayfinder::parse(&value)?),
            _ => None,
        };
        ticket.created_by = self.created_by;
        ticket.resolution_entry = match self.resolution_entry {
            Some(value) => Some(Id::parse(&value)?),
            None => None,
        };
        ticket.started_at = self.started_at;
        ticket.closed_at = self.closed_at;
        ticket.updated_at = self.updated_at;
        ticket.audit = audit;
        Ok(ticket)
    }

    pub fn into_plan(self) -> DomainResult<Plan> {
        let audit = self.audit();
        if self.kind != "plan" {
            return Err(invalid_kind("plan", &self.kind));
        }
        let project_id = required_id(self.project.as_deref(), "project")?;
        let slug = self.slug_slug()?;
        let ticket_id = match self.ticket.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let status = match self.status.as_deref() {
            Some(value) => PlanStatus::parse(value)?,
            None => PlanStatus::Draft,
        };
        let mut plan = Plan::create(
            Id::parse(&self.id)?,
            project_id,
            ticket_id,
            slug,
            self.title,
            self.goal,
            status,
            self.tags,
            self.created_at,
        )?;
        plan.created_by = self.created_by;
        plan.updated_at = self.updated_at;
        plan.audit = audit;
        Ok(plan)
    }

    pub fn into_entry(self, body: String) -> DomainResult<Entry> {
        let audit = self.audit();
        let kind = EntryKind::parse(&self.kind)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let ticket_id = match self.ticket.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let plan_id = match self.plan.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let slug = match self.slug.as_deref() {
            Some(value) => Some(Slug::parse(value)?),
            None => None,
        };
        let mut provenance = Provenance::from(self.meta);
        if let Some(outcome) = self.outcome {
            provenance.restore_outcome(outcome);
        }
        let mut entry = Entry::create(
            Id::parse(&self.id)?,
            project_id,
            ticket_id,
            plan_id,
            kind,
            slug,
            self.title,
            body,
            self.tags,
            provenance.into(),
            self.created_at,
        )?;
        entry.branch = self.branch;
        entry.pr = self.pr;
        entry.external_ref = self.external_ref;
        entry.created_by = self.created_by;
        entry.updated_at = self.updated_at;
        entry.audit = audit;
        Ok(entry)
    }

    pub fn into_knowledge(self, body: String) -> DomainResult<Knowledge> {
        let audit = self.audit();
        if self.kind != "knowledge" {
            return Err(invalid_kind("knowledge", &self.kind));
        }
        let slug = self.slug_slug()?;
        let mut note = Knowledge::create(
            Id::parse(&self.id)?,
            slug,
            self.title,
            body,
            self.tags,
            self.meta,
            self.created_at,
        )?;
        note.symptom = self.symptom;
        note.errors = self.errors;
        note.cause = self.cause;
        note.fix = self.fix;
        note.verification = self.verification;
        note.source = self.source;
        note.created_by = self.created_by;
        note.updated_at = self.updated_at;
        note.audit = audit;
        Ok(note)
    }

    pub fn into_decision(self) -> DomainResult<Decision> {
        let audit = self.audit();
        let id = Id::parse(&self.id)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let number = self
            .number
            .ok_or(DomainError::Required { field: "number" })?;
        let slug = self.slug_slug()?;
        let options = self
            .options
            .into_iter()
            .map(|option| DecisionOption::create(option.key, option.text, option.pros, option.cons))
            .collect::<DomainResult<Vec<_>>>()?;
        let content = DecisionContent::create(
            self.title,
            self.context,
            self.drivers,
            options,
            self.chosen,
            self.decision_outcome,
            self.why,
            self.positive,
            self.negative,
            self.links,
        )?;
        let issue_id = match self.issue.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let supersedes = match self.supersedes.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let mut decision = Decision::create(
            id,
            project_id,
            number,
            slug,
            content,
            issue_id,
            self.interview,
            self.question,
            supersedes,
            self.created_by,
            self.created_at,
        )?;
        decision.status = match self.status.as_deref() {
            Some(value) => DecisionStatus::parse(value)?,
            None => DecisionStatus::Proposed,
        };
        decision.version = if self.version == 0 { 1 } else { self.version };
        decision.decided_at = self.decided_at;
        decision.superseded_by = match self.superseded_by.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        decision.superseded_at = self.superseded_at;
        decision.updated_at = self.updated_at;
        decision.audit = audit;
        Ok(decision)
    }

    pub fn slug_slug(&self) -> DomainResult<Slug> {
        let value = self
            .slug
            .as_deref()
            .ok_or(DomainError::Required { field: "slug" })?;
        Slug::parse(value)
    }
}

fn non_empty(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn required_id(value: Option<&str>, field: &'static str) -> DomainResult<Id> {
    let value = value.ok_or(DomainError::Required { field })?;
    Id::parse(value)
}

fn invalid_kind(expected: &str, actual: &str) -> DomainError {
    DomainError::Storage(format!("expected {expected} record, found {actual}"))
}

impl From<&DecisionOption> for DecisionOptionFile {
    fn from(option: &DecisionOption) -> Self {
        Self {
            key: option.key.clone(),
            text: option.text.clone(),
            pros: option.pros.clone(),
            cons: option.cons.clone(),
        }
    }
}

impl From<&InterviewTerm> for InterviewTermFile {
    fn from(term: &InterviewTerm) -> Self {
        Self {
            term: term.term.clone(),
            definition: term.definition.clone(),
            avoid: term.avoid.clone(),
        }
    }
}

impl From<&InterviewOption> for InterviewOptionFile {
    fn from(option: &InterviewOption) -> Self {
        Self {
            key: option.key.clone(),
            text: option.text.clone(),
        }
    }
}

impl From<&InterviewRecommendation> for InterviewRecommendationFile {
    fn from(recommendation: &InterviewRecommendation) -> Self {
        Self {
            option: recommendation.option.clone(),
            why: recommendation.why.clone(),
        }
    }
}

impl From<&InterviewAnswer> for InterviewAnswerFile {
    fn from(answer: &InterviewAnswer) -> Self {
        Self {
            kind: answer.kind.as_str().to_string(),
            option: answer.option.clone(),
            text: answer.text.clone(),
        }
    }
}

impl From<&InterviewMessage> for InterviewMessageFile {
    fn from(message: &InterviewMessage) -> Self {
        Self {
            role: message.role.clone(),
            body: message.body.clone(),
            at: message.at,
        }
    }
}

impl From<&InterviewQuestion> for InterviewQuestionFile {
    fn from(question: &InterviewQuestion) -> Self {
        Self {
            id: question.id.clone(),
            round: question.round,
            deps: question.deps.clone(),
            title: question.title.clone(),
            body: question.body.clone(),
            options: question
                .options
                .iter()
                .map(InterviewOptionFile::from)
                .collect(),
            recommendation: question
                .recommendation
                .as_ref()
                .map(InterviewRecommendationFile::from),
            durable: question.durable,
            status: question.status.as_str().to_string(),
            answer: question.answer.as_ref().map(InterviewAnswerFile::from),
            thread: question
                .thread
                .iter()
                .map(InterviewMessageFile::from)
                .collect(),
        }
    }
}

fn interview_question_from_file(file: InterviewQuestionFile) -> DomainResult<InterviewQuestion> {
    let options = file
        .options
        .into_iter()
        .map(|option| InterviewOption::create(option.key, option.text))
        .collect::<DomainResult<Vec<_>>>()?;
    let mut question = InterviewQuestion::create(
        file.id, file.round, file.deps, file.title, file.body, options,
    )?;
    question.recommendation = file
        .recommendation
        .map(|recommendation| InterviewRecommendation {
            option: recommendation.option,
            why: recommendation.why,
        });
    question.durable = file.durable;
    question.status = QuestionStatus::parse(&file.status)?;
    question.answer = match file.answer {
        Some(answer) => Some(InterviewAnswer {
            kind: AnswerKind::parse(&answer.kind)?,
            option: answer.option,
            text: answer.text,
        }),
        None => None,
    };
    question.thread = file
        .thread
        .into_iter()
        .map(|message| InterviewMessage {
            role: message.role,
            body: message.body,
            at: message.at,
        })
        .collect();
    question.validate()?;
    Ok(question)
}

impl From<&FeedbackAnchor> for FeedbackAnchorFile {
    fn from(anchor: &FeedbackAnchor) -> Self {
        Self {
            xpath: anchor.xpath.clone(),
            x: anchor.x,
            y: anchor.y,
        }
    }
}

impl From<FeedbackAnchorFile> for FeedbackAnchor {
    fn from(anchor: FeedbackAnchorFile) -> Self {
        Self {
            xpath: anchor.xpath,
            x: anchor.x,
            y: anchor.y,
        }
    }
}

impl From<&FeedbackMessage> for FeedbackMessageFile {
    fn from(message: &FeedbackMessage) -> Self {
        Self {
            id: message.id.clone(),
            author: message.author.clone(),
            content: message.content.clone(),
            at: message.created_at,
        }
    }
}

impl From<FeedbackMessageFile> for FeedbackMessage {
    fn from(message: FeedbackMessageFile) -> Self {
        Self {
            id: message.id,
            author: message.author,
            content: message.content,
            created_at: message.at,
        }
    }
}

impl From<&FeedbackCorrection> for FeedbackCorrectionFile {
    fn from(correction: &FeedbackCorrection) -> Self {
        Self {
            id: correction.id.clone(),
            author: correction.author.clone(),
            content: correction.content.clone(),
            resolved: correction.resolved,
            at: correction.created_at,
        }
    }
}

impl From<FeedbackCorrectionFile> for FeedbackCorrection {
    fn from(correction: FeedbackCorrectionFile) -> Self {
        Self {
            id: correction.id,
            author: correction.author,
            content: correction.content,
            resolved: correction.resolved,
            created_at: correction.at,
        }
    }
}

impl From<&InterviewAction> for InterviewActionFile {
    fn from(action: &InterviewAction) -> Self {
        Self {
            action: action.action.clone(),
            question: action.question_id.clone(),
            answer_kind: action.answer_kind.clone(),
            option: action.option.clone(),
            text: action.text.clone(),
            title: action.title.clone(),
        }
    }
}

impl From<InterviewActionFile> for InterviewAction {
    fn from(action: InterviewActionFile) -> Self {
        Self {
            action: action.action,
            question_id: action.question,
            answer_kind: action.answer_kind,
            option: action.option,
            text: action.text,
            title: action.title,
        }
    }
}
