use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use folio_domain::{
    Decision, Entry, Feedback, Knowledge, Plan, Project, SearchHit, Ticket, TicketEvent, VerifyRun,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct WorkspaceDto {
    pub name: String,
    pub root: String,
    pub projects: usize,
    pub tickets: usize,
    pub user: String,
}

#[derive(Serialize)]
pub struct ProjectDto {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub client: String,
    pub domain: String,
    pub archived: bool,
}

impl From<&Project> for ProjectDto {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.to_string(),
            slug: project.slug.to_string(),
            name: project.name.clone(),
            description: project.description.clone(),
            client: project.client.clone(),
            domain: project.domain.clone(),
            archived: project.audit.archived,
        }
    }
}

#[derive(Serialize)]
pub struct TicketDto {
    pub id: String,
    pub slug: String,
    pub project_id: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub priority: String,
    pub size: Option<u8>,
    pub note: String,
    pub resolution: String,
    pub parent_id: Option<String>,
    pub plan_id: Option<String>,
    pub depends_on: Vec<String>,
    pub related_to: Vec<String>,
    pub tags: Vec<String>,
    pub assignee: String,
    pub due_date: Option<DateTime<Utc>>,
    pub wayfinder: Option<String>,
    pub archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub closed_at: Option<DateTime<Utc>>,
    pub updated_by: String,
    pub archived_at: Option<DateTime<Utc>>,
    pub archived_by: String,
    pub verify: Option<TicketVerifyDto>,
}

#[derive(Serialize)]
pub struct TicketVerifyDto {
    pub run_id: String,
    pub passed: u32,
    pub failed: u32,
    pub at: DateTime<Utc>,
}

impl From<VerifyRun> for TicketVerifyDto {
    fn from(run: VerifyRun) -> Self {
        Self {
            run_id: run.id,
            passed: run.passed,
            failed: run.failed,
            at: run.at,
        }
    }
}

impl From<&Ticket> for TicketDto {
    fn from(ticket: &Ticket) -> Self {
        Self {
            id: ticket.id.to_string(),
            slug: ticket.slug.to_string(),
            project_id: ticket.project_id.to_string(),
            title: ticket.title.clone(),
            body: ticket.body.clone(),
            status: ticket.status.as_str().to_string(),
            priority: ticket.priority.as_str().to_string(),
            size: ticket.size.map(folio_domain::Size::points),
            note: ticket.note.clone(),
            resolution: ticket.resolution.clone(),
            parent_id: ticket.parent_id.as_ref().map(ToString::to_string),
            plan_id: ticket.plan_id.as_ref().map(ToString::to_string),
            depends_on: ticket.depends_on.iter().map(ToString::to_string).collect(),
            related_to: ticket.related_to.iter().map(ToString::to_string).collect(),
            tags: ticket.tags.clone(),
            assignee: ticket.assignee.clone(),
            due_date: ticket.due_date,
            wayfinder: ticket.wayfinder.map(|kind| kind.as_str().to_string()),
            archived: ticket.audit.archived,
            created_at: ticket.created_at,
            updated_at: ticket.updated_at,
            started_at: ticket.started_at,
            closed_at: ticket.closed_at,
            updated_by: ticket.audit.updated_by.clone(),
            archived_at: ticket.audit.archived_at,
            archived_by: ticket.audit.archived_by.clone(),
            verify: None,
        }
    }
}

#[derive(Serialize)]
pub struct EntryVerifyDto {
    pub run_id: String,
    pub passed: u32,
    pub failed: u32,
}

#[derive(Serialize)]
pub struct EntryDto {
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
    pub outcome: Option<String>,
    pub verify: Option<EntryVerifyDto>,
    pub created_by: String,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub updated_by: String,
    pub archived: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub archived_by: String,
}

impl From<&Entry> for EntryDto {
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
            outcome: entry.outcome().map(|outcome| outcome.as_str().to_string()),
            verify: entry.verify_run().map(|run| EntryVerifyDto {
                run_id: run.id,
                passed: run.passed,
                failed: run.failed,
            }),
            created_by: entry.created_by.clone(),
            tags: entry.tags.clone(),
            created_at: entry.created_at,
            updated_at: entry.updated_at,
            updated_by: entry.audit.updated_by.clone(),
            archived: entry.audit.archived,
            archived_at: entry.audit.archived_at,
            archived_by: entry.audit.archived_by.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct PlanDto {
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
}

impl From<&Plan> for PlanDto {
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
        }
    }
}

#[derive(Serialize)]
pub struct DecisionOptionDto {
    pub key: String,
    pub text: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
}

#[derive(Serialize)]
pub struct DecisionDto {
    pub id: String,
    pub project_id: String,
    pub number: u32,
    pub reference: String,
    pub slug: String,
    pub title: String,
    pub context: String,
    pub drivers: Vec<String>,
    pub options: Vec<DecisionOptionDto>,
    pub chosen: String,
    pub outcome: String,
    pub why: String,
    pub positive: Vec<String>,
    pub negative: Vec<String>,
    pub links: Vec<String>,
    pub status: String,
    pub version: u32,
    pub ticket_id: Option<String>,
    pub interview_id: Option<String>,
    pub question_id: String,
    pub supersedes: Option<String>,
    pub superseded_by: Option<String>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Decision> for DecisionDto {
    fn from(decision: &Decision) -> Self {
        let content = &decision.content;
        Self {
            id: decision.id.to_string(),
            project_id: decision.project_id.to_string(),
            number: decision.number,
            reference: decision.reference(),
            slug: decision.slug.to_string(),
            title: content.title.clone(),
            context: content.context.clone(),
            drivers: content.drivers.clone(),
            options: content
                .options
                .iter()
                .map(|option| DecisionOptionDto {
                    key: option.key.clone(),
                    text: option.text.clone(),
                    pros: option.pros.clone(),
                    cons: option.cons.clone(),
                })
                .collect(),
            chosen: content.chosen.clone(),
            outcome: content.outcome.clone(),
            why: content.why.clone(),
            positive: content.positive.clone(),
            negative: content.negative.clone(),
            links: content.links.clone(),
            status: decision.status.as_str().to_string(),
            version: decision.version,
            ticket_id: decision.issue_id.as_ref().map(ToString::to_string),
            interview_id: decision.interview_id.clone(),
            question_id: decision.question_id.clone(),
            supersedes: decision.supersedes.as_ref().map(ToString::to_string),
            superseded_by: decision.superseded_by.as_ref().map(ToString::to_string),
            decided_at: decision.decided_at,
            created_by: decision.created_by.clone(),
            created_at: decision.created_at,
            updated_at: decision.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct KnowledgeDto {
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Knowledge> for KnowledgeDto {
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
            created_at: note.created_at,
            updated_at: note.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct FeedbackMessageDto {
    pub id: String,
    pub author: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct FeedbackCorrectionDto {
    pub id: String,
    pub author: String,
    pub content: String,
    pub resolved: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct FeedbackDto {
    pub id: String,
    pub project_id: String,
    pub ticket_id: Option<String>,
    pub kind: String,
    pub page: String,
    pub host: String,
    pub author: String,
    pub content: String,
    pub status: String,
    pub messages: Vec<FeedbackMessageDto>,
    pub corrections: Vec<FeedbackCorrectionDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Feedback> for FeedbackDto {
    fn from(item: &Feedback) -> Self {
        Self {
            id: item.id.to_string(),
            project_id: item.project_id.to_string(),
            ticket_id: item.issue_id.as_ref().map(ToString::to_string),
            kind: item.kind.as_str().to_string(),
            page: item.page.clone(),
            host: item.host.clone(),
            author: item.author.clone(),
            content: item.content.clone(),
            status: item.status.as_str().to_string(),
            messages: item
                .messages
                .iter()
                .map(|message| FeedbackMessageDto {
                    id: message.id.clone(),
                    author: message.author.clone(),
                    content: message.content.clone(),
                    created_at: message.created_at,
                })
                .collect(),
            corrections: item
                .corrections
                .iter()
                .map(|correction| FeedbackCorrectionDto {
                    id: correction.id.clone(),
                    author: correction.author.clone(),
                    content: correction.content.clone(),
                    resolved: correction.resolved,
                    created_at: correction.created_at,
                })
                .collect(),
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct SearchHitDto {
    pub kind: String,
    pub id: String,
    pub project_slug: Option<String>,
    pub slug: Option<String>,
    pub title: String,
    pub snippet: String,
    pub archived: bool,
}

impl From<&SearchHit> for SearchHitDto {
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
pub struct TicketEventDto {
    pub id: String,
    pub project_id: String,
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

impl From<&TicketEvent> for TicketEventDto {
    fn from(event: &TicketEvent) -> Self {
        Self {
            id: event.id.to_string(),
            project_id: event.project_id.to_string(),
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
pub struct InterviewTermDto {
    pub term: String,
    pub definition: String,
    pub avoid: Vec<String>,
}

#[derive(Serialize)]
pub struct InterviewOptionDto {
    pub key: String,
    pub text: String,
}

#[derive(Serialize)]
pub struct InterviewRecommendationDto {
    pub option: String,
    pub why: String,
}

#[derive(Serialize)]
pub struct InterviewAnswerDto {
    pub kind: String,
    pub option: Option<String>,
    pub text: Option<String>,
}

#[derive(Serialize)]
pub struct InterviewMessageDto {
    pub role: String,
    pub body: String,
    pub at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct InterviewQuestionDto {
    pub id: String,
    pub round: u32,
    pub deps: Vec<String>,
    pub title: String,
    pub body: String,
    pub options: Vec<InterviewOptionDto>,
    pub recommendation: Option<InterviewRecommendationDto>,
    pub status: String,
    pub durable: bool,
    pub answer: Option<InterviewAnswerDto>,
    pub thread: Vec<InterviewMessageDto>,
}

#[derive(Serialize)]
pub struct InterviewDto {
    pub id: String,
    pub project_id: String,
    pub slug: String,
    pub topic: String,
    pub status: String,
    pub ticket_id: Option<String>,
    pub terms: Vec<InterviewTermDto>,
    pub questions: Vec<InterviewQuestionDto>,
    pub created_by: String,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct FinishedInterviewDto {
    pub interview: InterviewDto,
    pub ticket: String,
    pub resolved: bool,
    pub decisions: usize,
}

impl From<&folio_application::FinishedInterview> for FinishedInterviewDto {
    fn from(finished: &folio_application::FinishedInterview) -> Self {
        Self {
            interview: InterviewDto::from(&finished.interview),
            ticket: finished.ticket.slug.to_string(),
            resolved: finished.resolved,
            decisions: finished.decisions.len(),
        }
    }
}

impl From<&folio_domain::Interview> for InterviewDto {
    fn from(interview: &folio_domain::Interview) -> Self {
        Self {
            id: interview.id.to_string(),
            project_id: interview.project_id.to_string(),
            slug: interview.slug.to_string(),
            topic: interview.topic.clone(),
            status: interview.status.as_str().to_string(),
            ticket_id: interview.issue_id.as_ref().map(ToString::to_string),
            terms: interview
                .terms
                .iter()
                .map(|term| InterviewTermDto {
                    term: term.term.clone(),
                    definition: term.definition.clone(),
                    avoid: term.avoid.clone(),
                })
                .collect(),
            questions: interview
                .questions
                .iter()
                .map(|question| InterviewQuestionDto {
                    id: question.id.clone(),
                    round: question.round,
                    deps: question.deps.clone(),
                    title: question.title.clone(),
                    body: question.body.clone(),
                    options: question
                        .options
                        .iter()
                        .map(|option| InterviewOptionDto {
                            key: option.key.clone(),
                            text: option.text.clone(),
                        })
                        .collect(),
                    recommendation: question.recommendation.as_ref().map(|recommendation| {
                        InterviewRecommendationDto {
                            option: recommendation.option.clone(),
                            why: recommendation.why.clone(),
                        }
                    }),
                    status: question.status.as_str().to_string(),
                    durable: question.durable,
                    answer: question.answer.as_ref().map(|answer| InterviewAnswerDto {
                        kind: answer.kind.as_str().to_string(),
                        option: answer.option.clone(),
                        text: answer.text.clone(),
                    }),
                    thread: question
                        .thread
                        .iter()
                        .map(|message| InterviewMessageDto {
                            role: message.role.clone(),
                            body: message.body.clone(),
                            at: message.at,
                        })
                        .collect(),
                })
                .collect(),
            created_by: interview.created_by.clone(),
            finished_at: interview.finished_at,
            created_at: interview.created_at,
            updated_at: interview.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct SyncStatusDto {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub dirty: bool,
    pub ahead: usize,
    pub behind: usize,
    pub conflicts: Vec<String>,
}

impl From<&folio_application::ports::SyncStatus> for SyncStatusDto {
    fn from(status: &folio_application::ports::SyncStatus) -> Self {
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
pub struct SyncReportDto {
    pub message: String,
    pub conflicts: Vec<String>,
}

impl From<folio_application::ports::SyncReport> for SyncReportDto {
    fn from(report: folio_application::ports::SyncReport) -> Self {
        Self {
            message: report.message,
            conflicts: report.conflicts,
        }
    }
}

#[derive(Serialize)]
pub struct VerifyCheckDto {
    pub name: String,
    pub command: String,
    pub source: String,
    pub status: String,
    pub output: String,
    pub duration_ms: Option<u64>,
}

#[derive(Serialize)]
pub struct WaitingReviewDto {
    pub id: String,
    pub repo: String,
    pub dir: String,
    pub goal: String,
    pub at: DateTime<Utc>,
}

impl From<&crate::feed::WaitingReview> for WaitingReviewDto {
    fn from(review: &crate::feed::WaitingReview) -> Self {
        Self {
            id: review.id.clone(),
            repo: review.repo.clone(),
            dir: review.dir.clone(),
            goal: review.goal.clone(),
            at: review.at,
        }
    }
}

#[derive(Serialize)]
pub struct VerifyRunDto {
    pub id: String,
    pub goal: String,
    pub repo: String,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub checks: Vec<VerifyCheckDto>,
    pub judgments: Vec<String>,
    pub not_configured: Vec<String>,
    pub skipped: Vec<String>,
}

impl From<&crate::verify::VerifyRun> for VerifyRunDto {
    fn from(run: &crate::verify::VerifyRun) -> Self {
        Self {
            id: run.id.clone(),
            goal: run.goal.clone(),
            repo: run.repo.clone(),
            status: run.status.clone(),
            started_at: run.started_at,
            finished_at: run.finished_at,
            checks: run
                .checks
                .iter()
                .map(|check| VerifyCheckDto {
                    name: check.name.clone(),
                    command: check.command.clone(),
                    source: check.source.clone(),
                    status: check.status.clone(),
                    output: check.output.clone(),
                    duration_ms: check.duration_ms,
                })
                .collect(),
            judgments: run.judgments.clone(),
            not_configured: run.not_configured.clone(),
            skipped: run.skipped.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use chrono::Utc;
    use folio_domain::{Entry, EntryKind, Id};

    use super::EntryDto;

    fn log(meta: &[(&str, &str)]) -> Entry {
        let id = Id::parse("01MB1CN26ZKGAPY389PY2NC6C5").unwrap();
        let meta: BTreeMap<String, String> = meta
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        Entry::create(
            id.clone(),
            id.clone(),
            Some(id),
            None,
            EntryKind::Log,
            None,
            "",
            "run log",
            Vec::new(),
            meta,
            Utc::now(),
        )
        .unwrap()
    }

    #[test]
    fn a_verify_log_carries_its_counts() {
        let entry = log(&[
            ("source", "folio-verify"),
            ("run_id", "run1"),
            ("passed", "3"),
            ("failed", "1"),
        ]);
        let verify = EntryDto::from(&entry).verify.unwrap();

        assert_eq!(verify.run_id, "run1");
        assert_eq!((verify.passed, verify.failed), (3, 1));
        assert!(EntryDto::from(&log(&[])).verify.is_none());
    }
}
