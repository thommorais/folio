use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use folio_application::ports::{SyncReport, SyncStatus, WorkspaceInfo};
use folio_application::{
    CapturedSession, FinishedInterview, PendingInterview, Removal, Resume, TagCount,
};
use folio_domain::{
    Claim, Decision, DecisionOption, Entry, Feedback, FeedbackAnchor, FeedbackCorrection,
    FeedbackMessage, Interview, InterviewAction, InterviewAnswer, InterviewEvent, InterviewMessage,
    InterviewOption, InterviewQuestion, InterviewRecommendation, InterviewTerm, Knowledge, Plan,
    Project, SearchHit, SessionEvent, Ticket, TicketEvent, VerifyRun,
};
use serde::Serialize;

pub mod memory;
mod overview;

pub use overview::{OverviewView, ProgressView, StartableView};

#[derive(Serialize)]
pub struct AuditView {
    pub updated_by: String,
    pub archived: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub archived_by: String,
    pub deleted_at: Option<DateTime<Utc>>,
    pub deleted_by: String,
}

impl From<&folio_domain::audit::Audit> for AuditView {
    fn from(audit: &folio_domain::audit::Audit) -> Self {
        Self {
            updated_by: audit.updated_by.clone(),
            archived: audit.archived,
            archived_at: audit.archived_at,
            archived_by: audit.archived_by.clone(),
            deleted_at: audit.deleted_at,
            deleted_by: audit.deleted_by.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct ProjectView {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub client: String,
    pub domain: String,
    pub require_verify: bool,
    pub capture: &'static str,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Project> for ProjectView {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.to_string(),
            slug: project.slug.to_string(),
            name: project.name.clone(),
            description: project.description.clone(),
            client: project.client.clone(),
            domain: project.domain.clone(),
            require_verify: project.require_verify,
            capture: project.capture.as_str(),
            created_at: project.created_at,
            updated_at: project.updated_at,
            audit: AuditView::from(&project.audit),
        }
    }
}

#[derive(Serialize)]
pub struct TicketView {
    pub id: String,
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub priority: String,
    pub size: Option<u8>,
    pub parent_id: Option<String>,
    pub plan_id: Option<String>,
    pub depends_on: Vec<String>,
    pub tags: Vec<String>,
    pub note: String,
    pub resolution: String,
    pub assignee: String,
    pub due_date: Option<DateTime<Utc>>,
    pub external_ref: String,
    pub position: i64,
    pub wayfinder: Option<String>,
    pub related_to: Vec<String>,
    pub created_by: String,
    pub resolution_entry: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub closed_at: Option<DateTime<Utc>>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Ticket> for TicketView {
    fn from(ticket: &Ticket) -> Self {
        Self {
            id: ticket.id.to_string(),
            project_id: ticket.project_id.to_string(),
            slug: ticket.slug.to_string(),
            title: ticket.title.clone(),
            body: ticket.body.clone(),
            status: ticket.status.as_str().to_string(),
            priority: ticket.priority.as_str().to_string(),
            size: ticket.size.map(folio_domain::Size::points),
            parent_id: ticket.parent_id.as_ref().map(ToString::to_string),
            plan_id: ticket.plan_id.as_ref().map(ToString::to_string),
            depends_on: ticket.depends_on.iter().map(ToString::to_string).collect(),
            tags: ticket.tags.clone(),
            note: ticket.note.clone(),
            resolution: ticket.resolution.clone(),
            assignee: ticket.assignee.clone(),
            due_date: ticket.due_date,
            external_ref: ticket.external_ref.clone(),
            position: ticket.position,
            wayfinder: ticket.wayfinder.map(|value| value.as_str().to_string()),
            related_to: ticket.related_to.iter().map(ToString::to_string).collect(),
            created_by: ticket.created_by.clone(),
            resolution_entry: ticket.resolution_entry.as_ref().map(ToString::to_string),
            created_at: ticket.created_at,
            updated_at: ticket.updated_at,
            started_at: ticket.started_at,
            closed_at: ticket.closed_at,
            audit: AuditView::from(&ticket.audit),
        }
    }
}

#[derive(Serialize)]
pub struct RemovalView {
    pub id: String,
    pub detached: usize,
    pub deleted: usize,
}

impl From<&Removal> for RemovalView {
    fn from(removal: &Removal) -> Self {
        Self {
            id: removal.id.to_string(),
            detached: removal.detached,
            deleted: removal.deleted,
        }
    }
}

#[derive(Serialize)]
pub struct PlanView {
    pub id: String,
    pub project_id: String,
    pub ticket_id: Option<String>,
    pub slug: String,
    pub title: String,
    pub goal: String,
    pub status: String,
    pub tags: Vec<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Plan> for PlanView {
    fn from(plan: &Plan) -> Self {
        Self {
            id: plan.id.to_string(),
            project_id: plan.project_id.to_string(),
            ticket_id: plan.ticket_id.as_ref().map(ToString::to_string),
            slug: plan.slug.to_string(),
            title: plan.title.clone(),
            goal: plan.goal.clone(),
            status: plan.status.as_str().to_string(),
            tags: plan.tags.clone(),
            created_by: plan.created_by.clone(),
            created_at: plan.created_at,
            updated_at: plan.updated_at,
            audit: AuditView::from(&plan.audit),
        }
    }
}

#[derive(Serialize)]
pub struct EntryView {
    pub id: String,
    pub project_id: String,
    pub ticket_id: Option<String>,
    pub plan_id: Option<String>,
    pub kind: String,
    pub slug: Option<String>,
    pub title: String,
    pub body: String,
    pub branch: String,
    pub pr: String,
    pub external_ref: String,
    pub created_by: String,
    pub tags: Vec<String>,
    pub outcome: Option<String>,
    pub meta: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Entry> for EntryView {
    fn from(entry: &Entry) -> Self {
        Self {
            id: entry.id.to_string(),
            project_id: entry.project_id.to_string(),
            ticket_id: entry.ticket_id.as_ref().map(ToString::to_string),
            plan_id: entry.plan_id.as_ref().map(ToString::to_string),
            kind: entry.kind.as_str().to_string(),
            slug: entry.slug.as_ref().map(ToString::to_string),
            title: entry.title.clone(),
            body: entry.body.clone(),
            branch: entry.branch.clone(),
            pr: entry.pr.clone(),
            external_ref: entry.external_ref.clone(),
            created_by: entry.created_by.clone(),
            tags: entry.tags.clone(),
            outcome: entry.outcome().map(|outcome| outcome.as_str().to_string()),
            meta: entry.meta.clone(),
            created_at: entry.created_at,
            updated_at: entry.updated_at,
            audit: AuditView::from(&entry.audit),
        }
    }
}

#[derive(Serialize)]
pub struct KnowledgeView {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub body: String,
    pub symptom: String,
    pub errors: Vec<String>,
    pub cause: String,
    pub fix: String,
    pub verification: String,
    pub source: String,
    pub created_by: String,
    pub tags: Vec<String>,
    pub meta: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Knowledge> for KnowledgeView {
    fn from(note: &Knowledge) -> Self {
        Self {
            id: note.id.to_string(),
            slug: note.slug.to_string(),
            title: note.title.clone(),
            body: note.body.clone(),
            symptom: note.symptom.clone(),
            errors: note.errors.clone(),
            cause: note.cause.clone(),
            fix: note.fix.clone(),
            verification: note.verification.clone(),
            source: note.source.clone(),
            created_by: note.created_by.clone(),
            tags: note.tags.clone(),
            meta: note.meta.clone(),
            created_at: note.created_at,
            updated_at: note.updated_at,
            audit: AuditView::from(&note.audit),
        }
    }
}

#[derive(Serialize)]
pub struct SearchHitView {
    pub kind: String,
    pub id: String,
    pub project_slug: Option<String>,
    pub slug: Option<String>,
    pub title: String,
    pub snippet: String,
    pub archived: bool,
}

impl From<&SearchHit> for SearchHitView {
    fn from(hit: &SearchHit) -> Self {
        Self {
            kind: hit.kind.as_str().to_string(),
            id: hit.id.to_string(),
            project_slug: hit.project_slug.clone(),
            slug: hit.slug.clone(),
            title: hit.title.clone(),
            snippet: hit.snippet.clone(),
            archived: hit.archived,
        }
    }
}

#[derive(Serialize)]
pub struct VerifyRunView {
    pub run_id: String,
    pub passed: u32,
    pub failed: u32,
    pub at: DateTime<Utc>,
}

impl From<&VerifyRun> for VerifyRunView {
    fn from(run: &VerifyRun) -> Self {
        Self {
            run_id: run.id.clone(),
            passed: run.passed,
            failed: run.failed,
            at: run.at,
        }
    }
}

#[derive(Serialize)]
pub struct ResumeView {
    pub ticket: TicketView,
    pub decisions: Vec<DecisionView>,
    pub interviews: Vec<InterviewView>,
    pub feedback: Vec<FeedbackView>,
    pub handoff: Option<EntryView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written_handoff: Option<EntryView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_run: Option<VerifyRunView>,
    pub logs: Vec<EntryView>,
    pub open_children: Vec<TicketView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<ProgressView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub next_children: Vec<StartableView>,
    pub plans: Vec<PlanView>,
    pub docs: Vec<EntryView>,
}

impl From<&Resume> for ResumeView {
    fn from(resume: &Resume) -> Self {
        Self {
            ticket: TicketView::from(&resume.ticket),
            decisions: resume.decisions.iter().map(DecisionView::from).collect(),
            interviews: resume.interviews.iter().map(InterviewView::from).collect(),
            feedback: resume.feedback.iter().map(FeedbackView::from).collect(),
            handoff: resume.handoff.as_ref().map(EntryView::from),
            written_handoff: resume.written_handoff.as_ref().map(EntryView::from),
            verify_run: resume.verify_run.as_ref().map(VerifyRunView::from),
            logs: resume.logs.iter().map(EntryView::from).collect(),
            open_children: resume.open_children.iter().map(TicketView::from).collect(),
            children: (resume.children.total > 0).then(|| ProgressView::from(resume.children)),
            next_children: resume
                .next_children
                .iter()
                .map(StartableView::from)
                .collect(),
            plans: resume.plans.iter().map(PlanView::from).collect(),
            docs: resume.docs.iter().map(EntryView::from).collect(),
        }
    }
}

#[derive(Serialize)]
pub struct WorkspaceView {
    pub name: String,
    pub schema: u32,
}

impl From<&WorkspaceInfo> for WorkspaceView {
    fn from(info: &WorkspaceInfo) -> Self {
        Self {
            name: info.name.clone(),
            schema: info.schema,
        }
    }
}

#[derive(Serialize)]
pub struct ProjectSummaryView {
    pub slug: String,
    pub name: String,
    pub tickets: usize,
    pub plans: usize,
}

#[derive(Serialize)]
pub struct WorkspaceStatusView {
    pub workspace: WorkspaceView,
    pub root: String,
    pub projects: Vec<ProjectSummaryView>,
    pub knowledge: usize,
}

#[derive(Serialize)]
pub struct SyncStatusView {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub dirty: bool,
    pub ahead: usize,
    pub behind: usize,
    pub conflicts: Vec<String>,
}

impl From<&SyncStatus> for SyncStatusView {
    fn from(status: &SyncStatus) -> Self {
        Self {
            is_repo: status.is_repo,
            branch: status.branch.clone(),
            dirty: status.dirty,
            ahead: status.ahead,
            behind: status.behind,
            conflicts: status.conflicts.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct SyncReportView {
    pub message: String,
    pub conflicts: Vec<String>,
}

impl From<&SyncReport> for SyncReportView {
    fn from(report: &SyncReport) -> Self {
        Self {
            message: report.message.clone(),
            conflicts: report.conflicts.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct DecisionOptionView {
    pub key: String,
    pub text: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
}

impl From<&DecisionOption> for DecisionOptionView {
    fn from(option: &DecisionOption) -> Self {
        Self {
            key: option.key.clone(),
            text: option.text.clone(),
            pros: option.pros.clone(),
            cons: option.cons.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct DecisionView {
    pub id: String,
    pub project_id: String,
    pub number: u32,
    pub reference: String,
    pub slug: String,
    pub title: String,
    pub status: String,
    pub version: u32,
    pub context: String,
    pub drivers: Vec<String>,
    pub options: Vec<DecisionOptionView>,
    pub chosen: String,
    pub outcome: String,
    pub why: String,
    pub positive: Vec<String>,
    pub negative: Vec<String>,
    pub links: Vec<String>,
    pub issue_id: Option<String>,
    pub interview_id: Option<String>,
    pub question_id: String,
    pub supersedes: Option<String>,
    pub superseded_by: Option<String>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Decision> for DecisionView {
    fn from(decision: &Decision) -> Self {
        Self {
            id: decision.id.to_string(),
            project_id: decision.project_id.to_string(),
            number: decision.number,
            reference: decision.reference(),
            slug: decision.slug.to_string(),
            title: decision.content.title.clone(),
            status: decision.status.as_str().to_string(),
            version: decision.version,
            context: decision.content.context.clone(),
            drivers: decision.content.drivers.clone(),
            options: decision
                .content
                .options
                .iter()
                .map(DecisionOptionView::from)
                .collect(),
            chosen: decision.content.chosen.clone(),
            outcome: decision.content.outcome.clone(),
            why: decision.content.why.clone(),
            positive: decision.content.positive.clone(),
            negative: decision.content.negative.clone(),
            links: decision.content.links.clone(),
            issue_id: decision.issue_id.as_ref().map(ToString::to_string),
            interview_id: decision.interview_id.clone(),
            question_id: decision.question_id.clone(),
            supersedes: decision.supersedes.as_ref().map(ToString::to_string),
            superseded_by: decision.superseded_by.as_ref().map(ToString::to_string),
            decided_at: decision.decided_at,
            created_by: decision.created_by.clone(),
            created_at: decision.created_at,
            updated_at: decision.updated_at,
            audit: AuditView::from(&decision.audit),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewTermView {
    pub term: String,
    pub definition: String,
    pub avoid: Vec<String>,
}

impl From<&InterviewTerm> for InterviewTermView {
    fn from(term: &InterviewTerm) -> Self {
        Self {
            term: term.term.clone(),
            definition: term.definition.clone(),
            avoid: term.avoid.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewOptionView {
    pub key: String,
    pub text: String,
}

impl From<&InterviewOption> for InterviewOptionView {
    fn from(option: &InterviewOption) -> Self {
        Self {
            key: option.key.clone(),
            text: option.text.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewRecommendationView {
    pub option: String,
    pub why: String,
}

impl From<&InterviewRecommendation> for InterviewRecommendationView {
    fn from(recommendation: &InterviewRecommendation) -> Self {
        Self {
            option: recommendation.option.clone(),
            why: recommendation.why.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewAnswerView {
    pub kind: String,
    pub option: Option<String>,
    pub text: Option<String>,
}

impl From<&InterviewAnswer> for InterviewAnswerView {
    fn from(answer: &InterviewAnswer) -> Self {
        Self {
            kind: answer.kind.as_str().to_string(),
            option: answer.option.clone(),
            text: answer.text.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewMessageView {
    pub role: String,
    pub body: String,
    pub at: DateTime<Utc>,
}

impl From<&InterviewMessage> for InterviewMessageView {
    fn from(message: &InterviewMessage) -> Self {
        Self {
            role: message.role.clone(),
            body: message.body.clone(),
            at: message.at,
        }
    }
}

#[derive(Serialize)]
pub struct InterviewQuestionView {
    pub id: String,
    pub round: u32,
    pub deps: Vec<String>,
    pub title: String,
    pub body: String,
    pub options: Vec<InterviewOptionView>,
    pub recommendation: Option<InterviewRecommendationView>,
    pub durable: bool,
    pub status: String,
    pub answer: Option<InterviewAnswerView>,
    pub thread: Vec<InterviewMessageView>,
}

impl From<&InterviewQuestion> for InterviewQuestionView {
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
                .map(InterviewOptionView::from)
                .collect(),
            recommendation: question
                .recommendation
                .as_ref()
                .map(InterviewRecommendationView::from),
            durable: question.durable,
            status: question.status.as_str().to_string(),
            answer: question.answer.as_ref().map(InterviewAnswerView::from),
            thread: question
                .thread
                .iter()
                .map(InterviewMessageView::from)
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewView {
    pub id: String,
    pub project_id: String,
    pub slug: String,
    pub topic: String,
    pub status: String,
    pub issue_id: Option<String>,
    pub terms: Vec<InterviewTermView>,
    pub questions: Vec<InterviewQuestionView>,
    pub handled: u32,
    pub created_by: String,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Interview> for InterviewView {
    fn from(interview: &Interview) -> Self {
        Self {
            id: interview.id.to_string(),
            project_id: interview.project_id.to_string(),
            slug: interview.slug.to_string(),
            topic: interview.topic.clone(),
            status: interview.status.as_str().to_string(),
            issue_id: interview.issue_id.as_ref().map(ToString::to_string),
            terms: interview
                .terms
                .iter()
                .map(InterviewTermView::from)
                .collect(),
            questions: interview
                .questions
                .iter()
                .map(InterviewQuestionView::from)
                .collect(),
            handled: interview.handled,
            created_by: interview.created_by.clone(),
            finished_at: interview.finished_at,
            created_at: interview.created_at,
            updated_at: interview.updated_at,
            audit: AuditView::from(&interview.audit),
        }
    }
}

#[derive(Serialize)]
pub struct FeedbackAnchorView {
    pub xpath: String,
    pub x: f64,
    pub y: f64,
}

impl From<&FeedbackAnchor> for FeedbackAnchorView {
    fn from(anchor: &FeedbackAnchor) -> Self {
        Self {
            xpath: anchor.xpath.clone(),
            x: anchor.x,
            y: anchor.y,
        }
    }
}

#[derive(Serialize)]
pub struct FeedbackMessageView {
    pub id: String,
    pub author: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

impl From<&FeedbackMessage> for FeedbackMessageView {
    fn from(message: &FeedbackMessage) -> Self {
        Self {
            id: message.id.clone(),
            author: message.author.clone(),
            content: message.content.clone(),
            created_at: message.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct FeedbackCorrectionView {
    pub id: String,
    pub author: String,
    pub content: String,
    pub resolved: bool,
    pub created_at: DateTime<Utc>,
}

impl From<&FeedbackCorrection> for FeedbackCorrectionView {
    fn from(correction: &FeedbackCorrection) -> Self {
        Self {
            id: correction.id.clone(),
            author: correction.author.clone(),
            content: correction.content.clone(),
            resolved: correction.resolved,
            created_at: correction.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct FeedbackView {
    pub id: String,
    pub project_id: String,
    pub issue_id: Option<String>,
    pub kind: String,
    pub page: String,
    pub host: String,
    pub widget_id: String,
    pub anchor: FeedbackAnchorView,
    pub author: String,
    pub content: String,
    pub status: String,
    pub messages: Vec<FeedbackMessageView>,
    pub corrections: Vec<FeedbackCorrectionView>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub audit: AuditView,
}

impl From<&Feedback> for FeedbackView {
    fn from(feedback: &Feedback) -> Self {
        Self {
            id: feedback.id.to_string(),
            project_id: feedback.project_id.to_string(),
            issue_id: feedback.issue_id.as_ref().map(ToString::to_string),
            kind: feedback.kind.as_str().to_string(),
            page: feedback.page.clone(),
            host: feedback.host.clone(),
            widget_id: feedback.widget_id.clone(),
            anchor: FeedbackAnchorView::from(&feedback.anchor),
            author: feedback.author.clone(),
            content: feedback.content.clone(),
            status: feedback.status.as_str().to_string(),
            messages: feedback
                .messages
                .iter()
                .map(FeedbackMessageView::from)
                .collect(),
            corrections: feedback
                .corrections
                .iter()
                .map(FeedbackCorrectionView::from)
                .collect(),
            created_at: feedback.created_at,
            updated_at: feedback.updated_at,
            audit: AuditView::from(&feedback.audit),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewActionView {
    pub action: String,
    pub question_id: Option<String>,
    pub answer_kind: Option<String>,
    pub option: Option<String>,
    pub text: Option<String>,
    pub title: Option<String>,
}

impl From<&InterviewAction> for InterviewActionView {
    fn from(action: &InterviewAction) -> Self {
        Self {
            action: action.action.clone(),
            question_id: action.question_id.clone(),
            answer_kind: action.answer_kind.clone(),
            option: action.option.clone(),
            text: action.text.clone(),
            title: action.title.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct InterviewEventView {
    pub id: String,
    pub project_id: String,
    pub interview_id: String,
    pub seq: u32,
    pub at: DateTime<Utc>,
    pub actions: Vec<InterviewActionView>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&InterviewEvent> for InterviewEventView {
    fn from(event: &InterviewEvent) -> Self {
        Self {
            id: event.id.to_string(),
            project_id: event.project_id.to_string(),
            interview_id: event.interview_id.to_string(),
            seq: event.seq,
            at: event.at,
            actions: event
                .actions
                .iter()
                .map(InterviewActionView::from)
                .collect(),
            created_at: event.created_at,
            updated_at: event.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct TagCountView {
    pub tag: String,
    pub total: usize,
    pub tickets: usize,
    pub plans: usize,
    pub journal: usize,
    pub docs: usize,
}

impl From<&TagCount> for TagCountView {
    fn from(count: &TagCount) -> Self {
        Self {
            tag: count.tag.clone(),
            total: count.total(),
            tickets: count.tickets,
            plans: count.plans,
            journal: count.journal,
            docs: count.docs,
        }
    }
}

#[derive(Serialize)]
pub struct PendingInterviewView {
    pub handled: u32,
    pub events: Vec<InterviewEventView>,
}

impl From<&PendingInterview> for PendingInterviewView {
    fn from(pending: &PendingInterview) -> Self {
        Self {
            handled: pending.handled,
            events: pending
                .events
                .iter()
                .map(InterviewEventView::from)
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct FinishedInterviewView {
    pub interview: InterviewView,
    pub ticket: TicketView,
    pub resolved: bool,
    pub doc: Option<String>,
    pub decisions: Vec<DecisionView>,
}

impl From<&FinishedInterview> for FinishedInterviewView {
    fn from(finished: &FinishedInterview) -> Self {
        Self {
            interview: InterviewView::from(&finished.interview),
            ticket: TicketView::from(&finished.ticket),
            resolved: finished.resolved,
            doc: finished.doc.as_ref().map(|doc| doc.id.to_string()),
            decisions: finished.decisions.iter().map(DecisionView::from).collect(),
        }
    }
}

#[derive(Serialize)]
pub struct SessionView {
    pub id: String,
    pub project_id: String,
    pub ticket_id: Option<String>,
    pub agent: String,
    pub source_session_id: String,
    pub title: String,
    pub cwd: String,
    pub git_branch: String,
    pub git_base: String,
    pub model: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: String,
    pub event_count: u32,
    pub capture: &'static str,
    pub meta: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&CapturedSession> for SessionView {
    fn from(captured: &CapturedSession) -> Self {
        let session = &captured.session;
        Self {
            id: session.id.to_string(),
            project_id: session.project_id.to_string(),
            ticket_id: session.ticket_id.as_ref().map(ToString::to_string),
            agent: session.agent.clone(),
            source_session_id: session.source_session_id.clone(),
            title: session.title.clone(),
            cwd: session.cwd.clone(),
            git_branch: session.git_branch.clone(),
            git_base: session.git_base.clone(),
            model: session.model.clone(),
            started_at: session.started_at,
            ended_at: session.ended_at,
            status: session.status.as_str().to_string(),
            event_count: session.event_count,
            capture: captured.capture.as_str(),
            meta: session.meta.clone(),
            created_at: session.created_at,
            updated_at: session.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct SessionEventView {
    pub seq: u32,
    pub kind: String,
    pub actor: String,
    pub at: DateTime<Utc>,
    pub payload: serde_json::Value,
    pub source_key: String,
    pub block_index: u32,
    pub parent_uuid: Option<String>,
    pub sidechain: bool,
    pub source_type: String,
}

impl From<&SessionEvent> for SessionEventView {
    fn from(event: &SessionEvent) -> Self {
        Self {
            seq: event.seq,
            kind: event.kind.as_str().to_string(),
            actor: event.actor.as_str().to_string(),
            at: event.at,
            payload: serde_json::from_str(&event.payload)
                .unwrap_or_else(|_| serde_json::Value::String(event.payload.clone())),
            source_key: event.source_key.clone(),
            block_index: event.block_index,
            parent_uuid: event.parent_uuid.clone(),
            sidechain: event.sidechain,
            source_type: event.source_type.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct SessionDetailView {
    pub session: SessionView,
    pub events: Vec<SessionEventView>,
}

#[derive(Serialize)]
pub struct CaptureStatusView {
    pub failed: usize,
    pub queued: usize,
    pub sessions: usize,
    pub events: usize,
    pub raw_files: usize,
    pub raw_bytes: u64,
}

#[derive(Serialize)]
pub struct StatsView {
    pub projects: usize,
    pub tickets: usize,
    pub sessions: usize,
    pub events: usize,
    pub logs: usize,
    pub handoffs: usize,
    pub docs: usize,
    pub journals: usize,
    pub decisions: usize,
    pub interviews: usize,
    pub feedback: usize,
    pub knowledge: usize,
    pub since_days: Option<u32>,
    pub loop_sessions: usize,
    pub sessions_with_written_handoff: usize,
    pub sessions_with_draft_handoff: usize,
    pub stale_tickets: Vec<String>,
    pub median_minutes_to_first_log: Option<i64>,
    pub resumes: Option<usize>,
    pub resumes_per_day: Option<f64>,
    pub median_resume_tokens: Option<i64>,
    pub claim_conflicts: Option<usize>,
}

#[derive(Serialize)]
pub struct DoctorView {
    pub workspace: String,
    pub root: String,
    pub projects: usize,
    pub git_repo: bool,
    pub git_branch: Option<String>,
    pub git_dirty: bool,
    pub git_ahead: usize,
    pub git_behind: usize,
    pub folder: String,
    pub project: Option<String>,
    pub claude_block: bool,
    pub codex_block: bool,
    pub hooks: Vec<String>,
    pub last_handoff: Option<DateTime<Utc>>,
    pub sessions: usize,
    pub raw_files: usize,
    pub raw_bytes: u64,
    pub thread_save: Vec<String>,
}

#[derive(Serialize)]
pub struct TicketEventView {
    pub id: String,
    pub ticket_id: String,
    pub kind: String,
    pub from: String,
    pub to: String,
    pub actor: String,
    pub source: String,
    pub agent: String,
    pub at: DateTime<Utc>,
    pub meta: BTreeMap<String, String>,
}

impl From<&TicketEvent> for TicketEventView {
    fn from(event: &TicketEvent) -> Self {
        Self {
            id: event.id.to_string(),
            ticket_id: event.ticket_id.to_string(),
            kind: event.kind.as_str().to_string(),
            from: event.from.clone(),
            to: event.to.clone(),
            actor: event.actor.clone(),
            source: event.source.clone(),
            agent: event.agent.clone(),
            at: event.at,
            meta: event.meta.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct ClaimView {
    pub project_id: String,
    pub ticket_id: String,
    pub actor: String,
    pub session: String,
    pub until: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl From<&Claim> for ClaimView {
    fn from(claim: &Claim) -> Self {
        Self {
            project_id: claim.project_id.to_string(),
            ticket_id: claim.ticket_id.to_string(),
            actor: claim.actor.clone(),
            session: claim.session.clone(),
            until: claim.until,
            created_at: claim.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct PurgedView {
    pub projects: usize,
    pub tickets: usize,
    pub plans: usize,
    pub entries: usize,
    pub knowledge: usize,
    pub detached: usize,
}

impl From<&folio_application::Purged> for PurgedView {
    fn from(purged: &folio_application::Purged) -> Self {
        Self {
            projects: purged.projects,
            tickets: purged.tickets.len(),
            plans: purged.plans,
            entries: purged.entries,
            knowledge: purged.knowledge,
            detached: purged.detached,
        }
    }
}
