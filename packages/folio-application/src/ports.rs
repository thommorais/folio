use folio_domain::{
    Claim, Decision, DomainResult, EntryKind, Feedback, Id, Interview, InterviewEvent, Knowledge,
    Plan, Project, Session, SessionEvent, Slug, Ticket, TicketEvent,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub name: String,
    pub schema: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Revision(pub u64);

pub trait Clock: Send + Sync {
    fn now(&self) -> chrono::DateTime<chrono::Utc>;
}

pub trait IdSource: Send + Sync {
    fn next(&self) -> Id;
}

pub trait WorkspaceStore: Send + Sync {
    fn init(&self, name: &str) -> DomainResult<WorkspaceInfo>;
    fn info(&self) -> DomainResult<WorkspaceInfo>;
    fn revision(&self) -> DomainResult<Revision>;
}

pub trait ProjectStore: Send + Sync {
    fn put(&self, project: &Project) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Project>;
    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Project>>;
    fn list(&self) -> DomainResult<Vec<Project>>;
    fn delete(&self, project: &Project) -> DomainResult<()>;
}

pub trait ClaimStore: Send + Sync {
    fn put(&self, claim: &Claim) -> DomainResult<()>;
    fn get(&self, ticket: &Id) -> DomainResult<Option<Claim>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Claim>>;
    fn remove(&self, ticket: &Id) -> DomainResult<()>;
}

pub trait TicketEventStore: Send + Sync {
    fn append(&self, event: &TicketEvent) -> DomainResult<()>;
    fn list(&self, project: &Id, ticket: &Id) -> DomainResult<Vec<TicketEvent>>;
    fn remove(&self, project: &Id, ticket: &Id) -> DomainResult<()>;
}

pub trait TicketStore: Send + Sync {
    fn put(&self, ticket: &Ticket) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Ticket>;
    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Ticket>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Ticket>>;
    fn delete(&self, ticket: &Ticket) -> DomainResult<()>;
}

pub trait PlanStore: Send + Sync {
    fn put(&self, plan: &Plan) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Plan>;
    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Plan>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Plan>>;
    fn delete(&self, plan: &Plan) -> DomainResult<()>;
}

pub trait EntryStore: Send + Sync {
    fn put(&self, entry: &folio_domain::Entry) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<folio_domain::Entry>;
    fn by_slug(
        &self,
        project: &Id,
        kind: EntryKind,
        slug: &Slug,
    ) -> DomainResult<Option<folio_domain::Entry>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<folio_domain::Entry>>;
    fn delete(&self, entry: &folio_domain::Entry) -> DomainResult<()>;
    fn put_check_log(
        &self,
        entry: &folio_domain::Entry,
        check: &str,
        log: &str,
    ) -> DomainResult<()>;
}

pub trait DecisionStore: Send + Sync {
    fn put(&self, decision: &Decision) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Decision>;
    fn by_number(&self, project: &Id, number: u32) -> DomainResult<Option<Decision>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Decision>>;
    fn versions(&self, project: &Id, number: u32) -> DomainResult<Vec<Decision>>;
}

pub trait SessionStore: Send + Sync {
    fn put(&self, session: &Session) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Session>;
    fn by_source(
        &self,
        project: &Id,
        agent: &str,
        source_session_id: &str,
    ) -> DomainResult<Option<Session>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Session>>;
}

pub trait SessionBlobStore: Send + Sync {
    fn put_blob(&self, session: &Session, blob_id: &str, bytes: &[u8]) -> DomainResult<()>;
    fn get_blob(&self, session: &Session, blob_id: &str) -> DomainResult<Vec<u8>>;
    fn retain_blobs(&self, session: &Session, blob_ids: &[&str]) -> DomainResult<()>;
}

pub trait SessionEventStore: Send + Sync {
    fn replace(&self, session: &Session, events: &[SessionEvent]) -> DomainResult<()>;
    fn append(&self, session: &Session, events: &[SessionEvent]) -> DomainResult<()>;
    fn list(&self, session: &Session) -> DomainResult<Vec<SessionEvent>>;
}

pub trait RelationStore: Send + Sync {
    fn put(&self, project: &Id, relation: &folio_domain::relation::Relation) -> DomainResult<()>;
    fn list(&self, project: &Id) -> DomainResult<Vec<folio_domain::relation::Relation>>;
}

pub trait InterviewEventStore: Send + Sync {
    fn put(&self, event: &InterviewEvent) -> DomainResult<()>;
    fn list(&self, project: &Id, interview: &Id) -> DomainResult<Vec<InterviewEvent>>;
}

pub trait FeedbackStore: Send + Sync {
    fn put(&self, feedback: &Feedback) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Feedback>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Feedback>>;
}

pub trait InterviewStore: Send + Sync {
    fn put(&self, interview: &Interview) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Interview>;
    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Interview>>;
    fn list(&self, project: &Id) -> DomainResult<Vec<Interview>>;
}

pub trait KnowledgeStore: Send + Sync {
    fn put(&self, knowledge: &Knowledge) -> DomainResult<()>;
    fn get(&self, id: &Id) -> DomainResult<Knowledge>;
    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Knowledge>>;
    fn list(&self) -> DomainResult<Vec<Knowledge>>;
    fn delete(&self, knowledge: &Knowledge) -> DomainResult<()>;
}

pub trait Store:
    ClaimStore
    + DecisionStore
    + EntryStore
    + FeedbackStore
    + InterviewEventStore
    + InterviewStore
    + KnowledgeStore
    + PlanStore
    + ProjectStore
    + RelationStore
    + SessionBlobStore
    + SessionEventStore
    + SessionStore
    + TicketEventStore
    + TicketStore
    + WorkspaceStore
{
}

impl<T> Store for T where
    T: ClaimStore
        + DecisionStore
        + EntryStore
        + FeedbackStore
        + InterviewEventStore
        + InterviewStore
        + KnowledgeStore
        + PlanStore
        + ProjectStore
        + RelationStore
        + SessionBlobStore
        + SessionEventStore
        + SessionStore
        + TicketEventStore
        + TicketStore
        + WorkspaceStore
{
}

pub trait LockGuard: Send {
    fn release(&self);
}

pub trait WorkspaceLock: Send + Sync {
    fn acquire(&self) -> DomainResult<Box<dyn LockGuard>>;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncStatus {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub dirty: bool,
    pub ahead: usize,
    pub behind: usize,
    pub conflicts: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub message: String,
    pub conflicts: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub lines: u64,
}

pub trait CommitHistory {
    fn has_commit(&self, commit: &str) -> bool;
    fn head_contains(&self, commit: &str) -> bool;
    fn commits_since(&self, base: &str) -> Vec<String>;
    fn changes_since(&self, base: &str) -> Vec<FileChange>;
}

pub trait SyncPort: Send + Sync {
    fn status(&self) -> DomainResult<SyncStatus>;
    fn init(&self) -> DomainResult<SyncReport>;
    fn pull(&self) -> DomainResult<SyncReport>;
    fn commit(&self, message: &str) -> DomainResult<SyncReport>;
    fn push(&self) -> DomainResult<SyncReport>;
}
