mod backfill;
pub mod capture;
pub mod capture_service;
mod claims;
mod crystals;
mod decisions;
mod distilling;
mod entries;
mod feedback;
mod flagging;
mod interviews;
mod knowledge;
mod live;
mod locate;
mod pins;
mod plans;
mod projects;
mod relations;
mod removal;
mod resolve;
mod resume;
mod rules;
mod search;
mod sessions;
mod tags;
mod tickets;
mod workspace;

pub mod input;
pub mod ports;
pub mod secrets;
pub mod snapshots;
pub mod transcript;

use std::sync::Arc;

use folio_domain::{Entry, Id, Knowledge, Plan, Project, Ticket};

use crate::ports::{
    ClaimStore, Clock, DecisionStore, EntryStore, FeedbackStore, IdSource, InterviewEventStore,
    InterviewStore, KnowledgeStore, PlanStore, ProjectStore, RelationStore, SessionBlobStore,
    SessionEventStore, SessionStore, TicketEventStore, TicketStore, WorkspaceStore,
};

pub use crate::crystals::Crystal;
pub use crate::distilling::{ATTRIBUTIONS, Candidate, CandidateKind, Proposal};
pub use crate::input::{
    DecisionFilter, EntryOrigin, EntryUpdate, FeedbackFilter, InterviewFilter, KnowledgeFilter,
    KnowledgeUpdate, NewAnswer, NewDecision, NewEntry, NewFeedback, NewFeedbackCorrection,
    NewFeedbackMessage, NewInterview, NewKnowledge, NewPlan, NewQuestion, NewTicket, PlanUpdate,
    ProjectUpdate, SearchQuery, TicketUpdate,
};
pub use crate::interviews::{FinishedInterview, PendingInterview};
pub use crate::locate::Target;
pub use crate::pins::Pinned;
pub use crate::ports::WorkspaceInfo;
pub use crate::relations::Linked;
pub use crate::removal::{PurgeFilter, Purged, Removal};
pub use crate::resume::Resume;
pub use crate::rules::Rule;
pub use crate::sessions::Choice;
pub use crate::tags::TagCount;

const UNKNOWN_SOURCE: &str = "unknown";

pub struct Folio {
    projects: Arc<dyn ProjectStore>,
    tickets: Arc<dyn TicketStore>,
    ticket_events: Arc<dyn TicketEventStore>,
    claims: Arc<dyn ClaimStore>,
    plans: Arc<dyn PlanStore>,
    entries: Arc<dyn EntryStore>,
    decisions: Arc<dyn DecisionStore>,
    interviews: Arc<dyn InterviewStore>,
    interview_events: Arc<dyn InterviewEventStore>,
    feedback: Arc<dyn FeedbackStore>,
    knowledge: Arc<dyn KnowledgeStore>,
    relations: Arc<dyn RelationStore>,
    sessions: Arc<dyn SessionStore>,
    session_events: Arc<dyn SessionEventStore>,
    blobs: Arc<dyn SessionBlobStore>,
    workspace: Arc<dyn WorkspaceStore>,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdSource>,
    actor: String,
    source: String,
    raw: Raw,
}

struct Raw {
    projects: Arc<dyn ProjectStore>,
    tickets: Arc<dyn TicketStore>,
    plans: Arc<dyn PlanStore>,
    entries: Arc<dyn EntryStore>,
    knowledge: Arc<dyn KnowledgeStore>,
}

impl Folio {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        projects: Arc<dyn ProjectStore>,
        tickets: Arc<dyn TicketStore>,
        ticket_events: Arc<dyn TicketEventStore>,
        claims: Arc<dyn ClaimStore>,
        plans: Arc<dyn PlanStore>,
        entries: Arc<dyn EntryStore>,
        decisions: Arc<dyn DecisionStore>,
        interviews: Arc<dyn InterviewStore>,
        interview_events: Arc<dyn InterviewEventStore>,
        feedback: Arc<dyn FeedbackStore>,
        knowledge: Arc<dyn KnowledgeStore>,
        relations: Arc<dyn RelationStore>,
        sessions: Arc<dyn SessionStore>,
        session_events: Arc<dyn SessionEventStore>,
        blobs: Arc<dyn SessionBlobStore>,
        workspace: Arc<dyn WorkspaceStore>,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdSource>,
    ) -> Self {
        let raw = Raw {
            projects: projects.clone(),
            tickets: tickets.clone(),
            plans: plans.clone(),
            entries: entries.clone(),
            knowledge: knowledge.clone(),
        };
        Self {
            projects: Arc::new(live::Live(projects)),
            tickets: Arc::new(live::Live(tickets)),
            ticket_events,
            claims,
            plans: Arc::new(live::Live(plans)),
            entries: Arc::new(live::Live(entries)),
            decisions,
            interviews,
            interview_events,
            feedback,
            knowledge: Arc::new(live::Live(knowledge)),
            relations,
            sessions,
            session_events,
            blobs,
            workspace,
            clock,
            ids,
            actor: folio_domain::audit::LOCAL_ACTOR.to_string(),
            source: UNKNOWN_SOURCE.to_string(),
            raw,
        }
    }

    pub fn with_actor(mut self, actor: impl Into<String>) -> Self {
        self.actor = folio_domain::audit::pick_actor([Some(actor.into())]);
        self
    }

    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = source.into();
        self
    }

    pub fn actor(&self) -> &str {
        &self.actor
    }

    pub(crate) fn stamped<'a, T: folio_domain::audit::Audited>(&self, record: &'a mut T) -> &'a T {
        record.audit_mut().updated_by = self.actor.clone();
        record
    }

    pub fn project_ref(&self, reference: &str) -> folio_domain::DomainResult<Project> {
        self.project(reference)
    }

    pub fn ticket_ref(
        &self,
        project: &Project,
        reference: &str,
    ) -> folio_domain::DomainResult<Ticket> {
        self.ticket(project, reference)
    }

    pub fn plan_ref(&self, project: &Project, reference: &str) -> folio_domain::DomainResult<Plan> {
        self.plan(project, reference)
    }

    pub fn entry(&self, project: &Project, reference: &str) -> folio_domain::DomainResult<Entry> {
        self.entry_by_ref(project, reference)
    }

    pub fn knowledge_ref(&self, reference: &str) -> folio_domain::DomainResult<Knowledge> {
        self.knowledge_by_ref(reference)
    }

    pub fn id_is_valid(value: &str) -> bool {
        Id::parse(value).is_ok()
    }
}

pub(crate) fn set_archived<T: folio_domain::audit::Audited>(
    record: &mut T,
    archived: bool,
    by: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> folio_domain::DomainResult<()> {
    if archived {
        record.archive(by, now)
    } else {
        record.unarchive(by, now)
    }
}
