use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use folio_adapter_markdown::MarkdownStore;
use folio_application::Folio;
use folio_application::ports::{
    ClaimStore, Clock, DecisionStore, EntryStore, FeedbackStore, IdSource, InterviewEventStore,
    InterviewStore, KnowledgeStore, PlanStore, ProjectStore, TicketEventStore, TicketStore,
    WorkspaceStore,
};
use folio_domain::{DomainError, Id};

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

pub struct WorkspaceState {
    pub root: PathBuf,
    pub folio: Folio,
}

#[derive(Default)]
pub struct AppState {
    pub workspace: Mutex<Option<WorkspaceState>>,
}

pub fn build(root: PathBuf) -> Folio {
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
        workspace,
        Arc::new(SystemClock),
        Arc::new(UlidSource),
    )
}

pub fn open(path: &str) -> Result<WorkspaceState, DomainError> {
    let root = PathBuf::from(path)
        .canonicalize()
        .map_err(|error| DomainError::NotFound(error.to_string()))?;
    if !root.join("folio.toml").exists() {
        return Err(DomainError::NotFound("folio.toml".to_string()));
    }
    let folio = build(root.clone());
    folio.workspace_info()?;
    Ok(WorkspaceState { root, folio })
}
