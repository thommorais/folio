use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use folio_adapter_markdown::{FileLock, MarkdownStore};
use folio_application::Folio;
use folio_application::ports::{
    ClaimStore, Clock, DecisionStore, EntryStore, FeedbackStore, IdSource, InterviewEventStore,
    InterviewStore, KnowledgeStore, LockGuard, PlanStore, ProjectStore, RelationStore,
    SessionBlobStore, SessionEventStore, SessionStore, TicketEventStore, TicketStore,
    WorkspaceLock, WorkspaceStore,
};
use folio_domain::Id;

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct UlidSource;

impl IdSource for UlidSource {
    fn next(&self) -> Id {
        Id::new(ulid::Ulid::new().to_string())
    }
}

pub fn lock(root: PathBuf) -> folio_domain::DomainResult<Box<dyn LockGuard>> {
    FileLock::new(root).acquire()
}

pub fn lock_within(
    root: PathBuf,
    wait: std::time::Duration,
) -> folio_domain::DomainResult<Box<dyn LockGuard>> {
    FileLock::new(root).waiting(wait).acquire()
}

pub fn build(root: PathBuf) -> Folio {
    let actor = folio_adapter_git::GitSync::new(&root).user();
    let store = Arc::new(MarkdownStore::new(root));
    let projects: Arc<dyn ProjectStore> = store.clone();
    let tickets: Arc<dyn TicketStore> = store.clone();
    let ticket_events: Arc<dyn TicketEventStore> = store.clone();
    let claims: Arc<dyn ClaimStore> = store.clone();
    let plans: Arc<dyn PlanStore> = store.clone();
    let entries: Arc<dyn EntryStore> = store.clone();
    let decisions: Arc<dyn DecisionStore> = store.clone();
    let interviews: Arc<dyn InterviewStore> = store.clone();
    let interview_events: Arc<dyn InterviewEventStore> = store.clone();
    let feedback: Arc<dyn FeedbackStore> = store.clone();
    let knowledge: Arc<dyn KnowledgeStore> = store.clone();
    let relations: Arc<dyn RelationStore> = store.clone();
    let sessions: Arc<dyn SessionStore> = store.clone();
    let session_events: Arc<dyn SessionEventStore> = store.clone();
    let blobs: Arc<dyn SessionBlobStore> = store.clone();
    let workspace: Arc<dyn WorkspaceStore> = store;
    Folio::new(
        projects,
        tickets,
        ticket_events,
        claims,
        plans,
        entries,
        decisions,
        interviews,
        interview_events,
        feedback,
        knowledge,
        relations,
        sessions,
        session_events,
        blobs,
        workspace,
        Arc::new(SystemClock),
        Arc::new(UlidSource),
    )
    .with_actor(actor)
    .with_source("cli")
}
