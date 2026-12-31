use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Duration, TimeZone, Utc};
use folio_application::capture::{
    CaptureSource, IgnoredFiles, ParseOptions, ParsedSession, SessionRef,
};
use folio_application::capture_service::{
    CaptureService, Consent, ConsentNotice, ConsentPort, ImportRequest, RawArchive, Trigger,
    WorkTree,
};
use folio_application::ports::{
    ClaimStore, Clock, CommitHistory, DecisionStore, EntryStore, FeedbackStore, FileChange,
    IdSource, InterviewEventStore, InterviewStore, KnowledgeStore, PlanStore, ProjectStore,
    RelationStore, Revision, SessionBlobStore, SessionEventStore, SessionStore, TicketEventStore,
    TicketStore, WorkspaceInfo, WorkspaceStore,
};
use folio_application::snapshots::WorkTreeState;
use folio_application::{
    Checkout, DecisionFilter, EntryOrigin, EntryUpdate, FeedbackFilter, Finding, Folio, HandedOff,
    HandoffMode, HandoffRequest, InterviewFilter, KnowledgeFilter, KnowledgeUpdate, NewAnswer,
    NewDecision, NewEntry, NewFeedback, NewFeedbackCorrection, NewFeedbackMessage, NewInterview,
    NewKnowledge, NewPlan, NewQuestion, NewTicket, PlanUpdate, ProjectUpdate, PurgeFilter,
    ReviewImport, Target, TicketUpdate,
};
use folio_domain::audit::Archived;
use folio_domain::flags::FlagKind;
use folio_domain::relation::Relation;
use folio_domain::{
    Claim, Decision, DecisionContent, DecisionOption, DecisionStatus, DomainError, DomainResult,
    Entry, EntryKind, EntrySource, Feedback, FeedbackAnchor, FeedbackKind, FeedbackStatus,
    HandoffOutcome, Id, Interview, InterviewEvent, InterviewOption, InterviewPatch,
    InterviewRecommendation, InterviewStatus, InterviewTerm, Knowledge, Plan, PlanStatus, Priority,
    Project, Provenance, QuestionPatch, QuestionStatus, Session, SessionEvent, SessionStatus, Size,
    Slug, Status, Ticket, TicketEvent, TicketFilter, Wayfinder,
};
use folio_domain::{EntryFilter, PlanFilter};

#[derive(Default)]
struct Memory {
    projects: Mutex<Vec<Project>>,
    tickets: Mutex<Vec<Ticket>>,
    ticket_events: Mutex<Vec<TicketEvent>>,
    claims: Mutex<Vec<Claim>>,
    plans: Mutex<Vec<Plan>>,
    entries: Mutex<Vec<Entry>>,
    check_logs: Mutex<BTreeMap<(Id, String), String>>,
    decisions: Mutex<Vec<Decision>>,
    decision_versions: Mutex<Vec<Decision>>,
    interviews: Mutex<Vec<Interview>>,
    interview_events: Mutex<Vec<InterviewEvent>>,
    feedback: Mutex<Vec<Feedback>>,
    knowledge: Mutex<Vec<Knowledge>>,
    relations: Mutex<Vec<(Id, Relation)>>,
    sessions: Mutex<Vec<Session>>,
    session_events: Mutex<BTreeMap<String, Vec<SessionEvent>>>,
    blobs: Mutex<BTreeMap<(Id, String), Vec<u8>>>,
    workspace: Mutex<WorkspaceInfo>,
}

impl Memory {
    fn new() -> Self {
        Self {
            workspace: Mutex::new(WorkspaceInfo {
                name: "test".to_string(),
                schema: 1,
            }),
            ..Self::default()
        }
    }
}

impl SessionStore for Memory {
    fn put(&self, session: &Session) -> DomainResult<()> {
        let mut sessions = self.sessions.lock().unwrap();
        sessions.retain(|current| current.id != session.id);
        sessions.push(session.clone());
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Session> {
        let sessions = self.sessions.lock().unwrap();
        let found = sessions.iter().find(|session| &session.id == id);
        found
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("session {id}")))
    }

    fn by_source(&self, project: &Id, agent: &str, id: &str) -> DomainResult<Option<Session>> {
        let sessions = SessionStore::list(self, project)?;
        Ok(sessions
            .into_iter()
            .find(|session| session.agent == agent && session.source_session_id == id))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Session>> {
        let mut sessions = self.sessions.lock().unwrap().clone();
        sessions.retain(|session| &session.project_id == project);
        Ok(sessions)
    }
}

impl SessionBlobStore for Memory {
    fn put_blob(&self, session: &Session, blob: &str, bytes: &[u8]) -> DomainResult<()> {
        let key = (session.id.clone(), blob.to_string());
        self.blobs.lock().unwrap().insert(key, bytes.to_vec());
        Ok(())
    }

    fn get_blob(&self, session: &Session, blob: &str) -> DomainResult<Vec<u8>> {
        let key = (session.id.clone(), blob.to_string());
        let blobs = self.blobs.lock().unwrap();
        let found = blobs.get(&key).cloned();
        found.ok_or_else(|| DomainError::NotFound(format!("blob {blob}")))
    }

    fn retain_blobs(&self, session: &Session, kept: &[&str]) -> DomainResult<()> {
        let mut blobs = self.blobs.lock().unwrap();
        blobs.retain(|(owner, blob), _| *owner != session.id || kept.contains(&blob.as_str()));
        Ok(())
    }
}

impl SessionEventStore for Memory {
    fn replace(&self, session: &Session, events: &[SessionEvent]) -> DomainResult<()> {
        let mut stored = self.session_events.lock().unwrap();
        stored.insert(session.id.to_string(), events.to_vec());
        Ok(())
    }

    fn append(&self, session: &Session, events: &[SessionEvent]) -> DomainResult<()> {
        let mut stored = self.session_events.lock().unwrap();
        let known = stored.entry(session.id.to_string()).or_default();
        known.extend_from_slice(events);
        Ok(())
    }

    fn list(&self, session: &Session) -> DomainResult<Vec<SessionEvent>> {
        let stored = self.session_events.lock().unwrap();
        Ok(stored.get(session.id.as_str()).cloned().unwrap_or_default())
    }
}

impl WorkspaceStore for Memory {
    fn init(&self, name: &str) -> DomainResult<WorkspaceInfo> {
        let mut workspace = self.workspace.lock().unwrap();
        workspace.name = name.to_string();
        Ok(workspace.clone())
    }

    fn info(&self) -> DomainResult<WorkspaceInfo> {
        Ok(self.workspace.lock().unwrap().clone())
    }

    fn revision(&self) -> DomainResult<Revision> {
        Ok(Revision::default())
    }
}

impl ClaimStore for Memory {
    fn put(&self, claim: &Claim) -> DomainResult<()> {
        let mut claims = self.claims.lock().unwrap();
        claims.retain(|item| item.ticket_id != claim.ticket_id);
        claims.push(claim.clone());
        Ok(())
    }

    fn get(&self, ticket: &Id) -> DomainResult<Option<Claim>> {
        Ok(self
            .claims
            .lock()
            .unwrap()
            .iter()
            .find(|claim| &claim.ticket_id == ticket)
            .cloned())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Claim>> {
        Ok(self
            .claims
            .lock()
            .unwrap()
            .iter()
            .filter(|claim| &claim.project_id == project)
            .cloned()
            .collect())
    }

    fn remove(&self, ticket: &Id) -> DomainResult<()> {
        self.claims
            .lock()
            .unwrap()
            .retain(|claim| &claim.ticket_id != ticket);
        Ok(())
    }
}

impl TicketEventStore for Memory {
    fn append(&self, event: &TicketEvent) -> DomainResult<()> {
        self.ticket_events.lock().unwrap().push(event.clone());
        Ok(())
    }

    fn list(&self, project: &Id, ticket: &Id) -> DomainResult<Vec<TicketEvent>> {
        Ok(self
            .ticket_events
            .lock()
            .unwrap()
            .iter()
            .filter(|event| &event.project_id == project && &event.ticket_id == ticket)
            .cloned()
            .collect())
    }

    fn remove(&self, _project: &Id, ticket: &Id) -> DomainResult<()> {
        self.ticket_events
            .lock()
            .unwrap()
            .retain(|event| &event.ticket_id != ticket);
        Ok(())
    }
}

impl ProjectStore for Memory {
    fn put(&self, project: &Project) -> DomainResult<()> {
        let mut projects = self.projects.lock().unwrap();
        projects.retain(|current| current.id != project.id);
        projects.push(project.clone());
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Project> {
        self.projects
            .lock()
            .unwrap()
            .iter()
            .find(|project| &project.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("project {id}")))
    }

    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Project>> {
        Ok(self
            .projects
            .lock()
            .unwrap()
            .iter()
            .find(|project| &project.slug == slug)
            .cloned())
    }

    fn list(&self) -> DomainResult<Vec<Project>> {
        Ok(self.projects.lock().unwrap().clone())
    }

    fn delete(&self, project: &Project) -> DomainResult<()> {
        self.projects
            .lock()
            .unwrap()
            .retain(|current| current.id != project.id);
        Ok(())
    }
}

impl TicketStore for Memory {
    fn put(&self, ticket: &Ticket) -> DomainResult<()> {
        let mut tickets = self.tickets.lock().unwrap();
        tickets.retain(|current| current.id != ticket.id);
        tickets.push(ticket.clone());
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Ticket> {
        self.tickets
            .lock()
            .unwrap()
            .iter()
            .find(|ticket| &ticket.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("ticket {id}")))
    }

    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Ticket>> {
        Ok(self
            .tickets
            .lock()
            .unwrap()
            .iter()
            .find(|ticket| &ticket.project_id == project && &ticket.slug == slug)
            .cloned())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Ticket>> {
        Ok(self
            .tickets
            .lock()
            .unwrap()
            .iter()
            .filter(|ticket| &ticket.project_id == project)
            .cloned()
            .collect())
    }

    fn delete(&self, ticket: &Ticket) -> DomainResult<()> {
        self.tickets
            .lock()
            .unwrap()
            .retain(|current| current.id != ticket.id || current.slug != ticket.slug);
        Ok(())
    }
}

impl PlanStore for Memory {
    fn put(&self, plan: &Plan) -> DomainResult<()> {
        let mut plans = self.plans.lock().unwrap();
        plans.retain(|current| current.id != plan.id);
        plans.push(plan.clone());
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Plan> {
        self.plans
            .lock()
            .unwrap()
            .iter()
            .find(|plan| &plan.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("plan {id}")))
    }

    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Plan>> {
        Ok(self
            .plans
            .lock()
            .unwrap()
            .iter()
            .find(|plan| &plan.project_id == project && &plan.slug == slug)
            .cloned())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Plan>> {
        Ok(self
            .plans
            .lock()
            .unwrap()
            .iter()
            .filter(|plan| &plan.project_id == project)
            .cloned()
            .collect())
    }

    fn delete(&self, plan: &Plan) -> DomainResult<()> {
        self.plans
            .lock()
            .unwrap()
            .retain(|current| current.id != plan.id || current.slug != plan.slug);
        Ok(())
    }
}

impl EntryStore for Memory {
    fn put(&self, entry: &Entry) -> DomainResult<()> {
        let mut entries = self.entries.lock().unwrap();
        entries.retain(|current| current.id != entry.id);
        entries.push(entry.clone());
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Entry> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .find(|entry| &entry.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("entry {id}")))
    }

    fn by_slug(&self, project: &Id, kind: EntryKind, slug: &Slug) -> DomainResult<Option<Entry>> {
        Ok(self
            .entries
            .lock()
            .unwrap()
            .iter()
            .find(|entry| {
                &entry.project_id == project
                    && entry.kind == kind
                    && entry.slug.as_ref() == Some(slug)
            })
            .cloned())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Entry>> {
        Ok(self
            .entries
            .lock()
            .unwrap()
            .iter()
            .filter(|entry| &entry.project_id == project)
            .cloned()
            .collect())
    }

    fn delete(&self, entry: &Entry) -> DomainResult<()> {
        self.entries
            .lock()
            .unwrap()
            .retain(|current| current.id != entry.id || current.slug != entry.slug);
        Ok(())
    }

    fn put_check_log(&self, entry: &Entry, check: &str, log: &str) -> DomainResult<()> {
        self.check_logs
            .lock()
            .unwrap()
            .insert((entry.id.clone(), check.to_string()), log.to_string());
        Ok(())
    }
}

impl DecisionStore for Memory {
    fn put(&self, decision: &Decision) -> DomainResult<()> {
        let mut decisions = self.decisions.lock().unwrap();
        if let Some(existing) = decisions.iter_mut().find(|item| item.id == decision.id) {
            if existing.version < decision.version {
                self.decision_versions
                    .lock()
                    .unwrap()
                    .push(existing.clone());
            }
            *existing = decision.clone();
        } else {
            decisions.push(decision.clone());
        }
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Decision> {
        self.decisions
            .lock()
            .unwrap()
            .iter()
            .find(|decision| &decision.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("decision {id}")))
    }

    fn by_number(&self, project: &Id, number: u32) -> DomainResult<Option<Decision>> {
        Ok(self
            .decisions
            .lock()
            .unwrap()
            .iter()
            .find(|decision| &decision.project_id == project && decision.number == number)
            .cloned())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Decision>> {
        Ok(self
            .decisions
            .lock()
            .unwrap()
            .iter()
            .filter(|decision| &decision.project_id == project)
            .cloned()
            .collect())
    }

    fn versions(&self, project: &Id, number: u32) -> DomainResult<Vec<Decision>> {
        Ok(self
            .decision_versions
            .lock()
            .unwrap()
            .iter()
            .filter(|decision| &decision.project_id == project && decision.number == number)
            .cloned()
            .collect())
    }
}

impl InterviewEventStore for Memory {
    fn put(&self, event: &InterviewEvent) -> DomainResult<()> {
        let mut events = self.interview_events.lock().unwrap();
        if let Some(existing) = events.iter_mut().find(|item| item.id == event.id) {
            *existing = event.clone();
        } else {
            events.push(event.clone());
        }
        Ok(())
    }

    fn list(&self, project: &Id, interview: &Id) -> DomainResult<Vec<InterviewEvent>> {
        Ok(self
            .interview_events
            .lock()
            .unwrap()
            .iter()
            .filter(|event| &event.project_id == project && &event.interview_id == interview)
            .cloned()
            .collect())
    }
}

impl FeedbackStore for Memory {
    fn put(&self, feedback: &Feedback) -> DomainResult<()> {
        let mut feedback_items = self.feedback.lock().unwrap();
        if let Some(existing) = feedback_items
            .iter_mut()
            .find(|item| item.id == feedback.id)
        {
            *existing = feedback.clone();
        } else {
            feedback_items.push(feedback.clone());
        }
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Feedback> {
        self.feedback
            .lock()
            .unwrap()
            .iter()
            .find(|item| &item.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("feedback {id}")))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Feedback>> {
        Ok(self
            .feedback
            .lock()
            .unwrap()
            .iter()
            .filter(|item| &item.project_id == project)
            .cloned()
            .collect())
    }
}

impl InterviewStore for Memory {
    fn put(&self, interview: &Interview) -> DomainResult<()> {
        let mut interviews = self.interviews.lock().unwrap();
        if let Some(existing) = interviews.iter_mut().find(|item| item.id == interview.id) {
            *existing = interview.clone();
        } else {
            interviews.push(interview.clone());
        }
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Interview> {
        self.interviews
            .lock()
            .unwrap()
            .iter()
            .find(|interview| &interview.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("interview {id}")))
    }

    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Interview>> {
        Ok(self
            .interviews
            .lock()
            .unwrap()
            .iter()
            .find(|interview| &interview.project_id == project && &interview.slug == slug)
            .cloned())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Interview>> {
        Ok(self
            .interviews
            .lock()
            .unwrap()
            .iter()
            .filter(|interview| &interview.project_id == project)
            .cloned()
            .collect())
    }
}

impl RelationStore for Memory {
    fn put(&self, project: &Id, relation: &Relation) -> DomainResult<()> {
        self.relations
            .lock()
            .unwrap()
            .push((project.clone(), relation.clone()));
        Ok(())
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Relation>> {
        Ok(self
            .relations
            .lock()
            .unwrap()
            .iter()
            .filter(|(owner, _)| owner == project)
            .map(|(_, relation)| relation.clone())
            .collect())
    }
}

impl KnowledgeStore for Memory {
    fn put(&self, knowledge: &Knowledge) -> DomainResult<()> {
        let mut notes = self.knowledge.lock().unwrap();
        notes.retain(|current| current.id != knowledge.id);
        notes.push(knowledge.clone());
        Ok(())
    }

    fn get(&self, id: &Id) -> DomainResult<Knowledge> {
        self.knowledge
            .lock()
            .unwrap()
            .iter()
            .find(|note| &note.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("knowledge {id}")))
    }

    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Knowledge>> {
        Ok(self
            .knowledge
            .lock()
            .unwrap()
            .iter()
            .find(|note| &note.slug == slug)
            .cloned())
    }

    fn list(&self) -> DomainResult<Vec<Knowledge>> {
        Ok(self.knowledge.lock().unwrap().clone())
    }

    fn delete(&self, knowledge: &Knowledge) -> DomainResult<()> {
        self.knowledge
            .lock()
            .unwrap()
            .retain(|current| current.id != knowledge.id || current.slug != knowledge.slug);
        Ok(())
    }
}

struct FixedClock(DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

struct Sequence(Mutex<u64>);

impl IdSource for Sequence {
    fn next(&self) -> Id {
        let mut value = self.0.lock().unwrap();
        *value += 1;
        Id::new(format!("id-{value}"))
    }
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap()
}

fn folio() -> Folio {
    folio_on(Arc::new(Memory::new()))
}

fn folio_on(memory: Arc<Memory>) -> Folio {
    Folio::new(
        memory,
        Arc::new(FixedClock(now())),
        Arc::new(Sequence(Mutex::new(0))),
    )
}

fn project(folio: &Folio) -> Project {
    folio.create_project("Acme Web", "Client").unwrap()
}

fn ticket(folio: &Folio, project: &Project, title: &str) -> Ticket {
    folio
        .create_ticket(
            project.slug.as_str(),
            NewTicket {
                title: title.to_string(),
                body: "Body".to_string(),
                priority: Priority::High,
                size: Some(Size::Three),
                parent: None,
                plan: None,
                tags: vec!["bug".to_string()],
                note: "state".to_string(),
                ..Default::default()
            },
        )
        .unwrap()
}

#[test]
fn creates_project_and_ticket() {
    let folio = folio();
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "OAuth callback rejects state");
    assert_eq!(ticket.slug.as_str(), "oauth-callback-rejects-state");
    let listed = folio
        .list_tickets(project.slug.as_str(), &TicketFilter::default())
        .unwrap();
    assert_eq!(listed.len(), 1);
}

#[test]
fn numbers_duplicate_slugs() {
    let folio = folio();
    let project = project(&folio);
    let first = ticket(&folio, &project, "Same title");
    let second = ticket(&folio, &project, "Same title");
    assert_eq!(first.slug.as_str(), "same-title");
    assert_eq!(second.slug.as_str(), "same-title-2");
}

#[test]
fn updates_status_and_note() {
    let folio = folio();
    let project = project(&folio);
    let entry = ticket(&folio, &project, "Work");
    let updated = folio
        .update_ticket(
            project.slug.as_str(),
            entry.slug.as_str(),
            TicketUpdate {
                note: Some("new state".to_string()),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(updated.note, "new state");
    let done = folio
        .set_ticket_status(project.slug.as_str(), entry.slug.as_str(), Status::Done)
        .unwrap();
    assert_eq!(done.status, Status::Done);
    let events = folio
        .ticket_events(project.slug.as_str(), entry.slug.as_str())
        .unwrap();
    assert!(
        events
            .iter()
            .any(|event| event.kind == folio_domain::TicketEventKind::Created)
    );
    assert!(
        events
            .iter()
            .any(|event| event.kind == folio_domain::TicketEventKind::Note)
    );
    assert!(
        events
            .iter()
            .any(|event| event.kind == folio_domain::TicketEventKind::Status)
    );
}

#[test]
fn resolves_with_detail() {
    let folio = folio();
    let project = project(&folio);
    let entry = ticket(&folio, &project, "Decide");
    let resolved = folio
        .resolve_ticket(
            project.slug.as_str(),
            entry.slug.as_str(),
            "Use state per attempt",
            Some("Reasoning"),
        )
        .unwrap();
    assert_eq!(resolved.status, Status::Done);
    let resolutions = folio
        .entries_for_ticket(
            project.slug.as_str(),
            entry.slug.as_str(),
            EntryKind::Resolution,
        )
        .unwrap();
    assert_eq!(resolutions.len(), 1);
    assert_eq!(resolved.resolution_entry, Some(resolutions[0].id.clone()));
}

#[test]
fn writes_entries_and_resumes() {
    let folio = folio();
    let project = project(&folio);
    let entry = ticket(&folio, &project, "OAuth callback");
    let plan = folio
        .create_plan(
            project.slug.as_str(),
            NewPlan {
                title: "Harden OAuth".to_string(),
                goal: "Survive retries".to_string(),
                ticket: Some(entry.slug.to_string()),
                status: PlanStatus::Active,
                tags: Vec::new(),
            },
        )
        .unwrap();
    folio
        .write_entry(NewEntry {
            origin: Default::default(),
            project: project.slug.to_string(),
            kind: EntryKind::Doc,
            ticket: Some(entry.slug.to_string()),
            plan: None,
            title: Some("Quirks".to_string()),
            slug: None,
            body: "Providers replay".to_string(),
            tags: Vec::new(),
            outcome: None,
            meta: BTreeMap::new(),
        })
        .unwrap();
    folio
        .write_entry(NewEntry {
            origin: Default::default(),
            project: project.slug.to_string(),
            kind: EntryKind::Log,
            ticket: Some(entry.slug.to_string()),
            plan: None,
            title: None,
            slug: None,
            body: "Validated state".to_string(),
            tags: Vec::new(),
            outcome: None,
            meta: BTreeMap::new(),
        })
        .unwrap();
    folio
        .write_entry(NewEntry {
            origin: Default::default(),
            project: project.slug.to_string(),
            kind: EntryKind::Handoff,
            ticket: Some(entry.slug.to_string()),
            plan: None,
            title: None,
            slug: None,
            body: "Next".to_string(),
            tags: Vec::new(),
            outcome: Some(HandoffOutcome::Succeeded),
            meta: BTreeMap::new(),
        })
        .unwrap();
    let resume = folio
        .resume(project.slug.as_str(), entry.slug.as_str())
        .unwrap();
    assert_eq!(resume.plans.len(), 1);
    assert_eq!(resume.docs.len(), 1);
    assert_eq!(resume.logs.len(), 1);
    assert_eq!(
        resume.handoff.unwrap().outcome(),
        Some(HandoffOutcome::Succeeded)
    );
    assert_eq!(plan.slug.as_str(), "harden-oauth");
}

#[test]
fn rejects_stale_ticket_update() {
    let folio = folio();
    let project = project(&folio);
    let entry = ticket(&folio, &project, "Work");
    let stale = entry.updated_at - chrono::Duration::seconds(1);
    let error = folio
        .update_ticket(
            project.slug.as_str(),
            entry.slug.as_str(),
            TicketUpdate {
                expected_updated_at: Some(stale),
                note: Some("stale".to_string()),
                ..TicketUpdate::default()
            },
        )
        .unwrap_err();
    assert!(matches!(error, DomainError::Conflict(_)));
    let updated = folio
        .update_ticket(
            project.slug.as_str(),
            entry.slug.as_str(),
            TicketUpdate {
                expected_updated_at: Some(entry.updated_at),
                note: Some("fresh".to_string()),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(updated.note, "fresh");
}

#[test]
fn records_and_supersedes_decisions() {
    let folio = folio();
    let project = project(&folio);
    let content = DecisionContent::create(
        "Use Markdown",
        "State must survive a database",
        vec!["Git".to_string()],
        vec![
            DecisionOption::create("md", "Markdown", vec!["diffable".to_string()], vec![]).unwrap(),
            DecisionOption::create("db", "Database", vec![], vec!["opaque".to_string()]).unwrap(),
        ],
        "md",
        "Files stay portable",
        "A file is the smallest sync unit",
        vec!["reviewable".to_string()],
        vec!["no query engine".to_string()],
        vec![],
    )
    .unwrap();
    let first = folio
        .create_decision(
            project.slug.as_str(),
            NewDecision {
                content,
                issue: None,
                interview_id: None,
                question_id: "storage".to_string(),
                supersedes: None,
                created_by: "tester".to_string(),
                slug: None,
            },
        )
        .unwrap();
    assert_eq!(first.number, 1);
    assert_eq!(first.reference(), "ADR-0001");
    let revised_content = DecisionContent::create(
        "Use Markdown",
        "Revised context",
        vec!["Git".to_string()],
        vec![DecisionOption::create("md", "Markdown", vec![], vec![]).unwrap()],
        "md",
        "Files stay portable",
        "Portable",
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    let revised = folio
        .revise_decision(project.slug.as_str(), 1, revised_content)
        .unwrap();
    assert_eq!(revised.version, 2);
    assert_eq!(revised.content.context, "Revised context");
    let earlier = folio.decision_versions(project.slug.as_str(), 1).unwrap();
    assert_eq!(earlier.len(), 1);
    assert_eq!(earlier[0].version, 1);
    assert_eq!(earlier[0].content.context, "State must survive a database");
    let accepted = folio.accept_decision(project.slug.as_str(), 1).unwrap();
    assert_eq!(accepted.status, DecisionStatus::Accepted);
    let listed = folio
        .list_decisions(
            project.slug.as_str(),
            &DecisionFilter {
                status: Some(DecisionStatus::Accepted),
                ..DecisionFilter::default()
            },
        )
        .unwrap();
    assert_eq!(listed.len(), 1);

    let content = DecisionContent::create(
        "Use Markdown",
        "Superseded",
        vec![],
        vec![],
        "",
        "",
        "",
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    let second = folio
        .create_decision(
            project.slug.as_str(),
            NewDecision {
                content,
                issue: None,
                interview_id: None,
                question_id: "storage".to_string(),
                supersedes: Some(1),
                created_by: "tester".to_string(),
                slug: None,
            },
        )
        .unwrap();
    assert_eq!(second.number, 2);
    assert_eq!(
        second.supersedes.as_ref().unwrap().as_str(),
        first.id.as_str()
    );
    let superseded = folio
        .supersede_decision(project.slug.as_str(), 1, 2)
        .unwrap();
    assert_eq!(superseded.status, DecisionStatus::Superseded);
    assert_eq!(
        superseded.superseded_by.as_ref().unwrap().as_str(),
        second.id.as_str()
    );
}

#[test]
fn runs_an_interview() {
    let folio = folio();
    let project = project(&folio);
    let interview = folio
        .create_interview(
            project.slug.as_str(),
            NewInterview {
                topic: "Storage approach".to_string(),
                issue: None,
                terms: Vec::new(),
                created_by: "tester".to_string(),
            },
        )
        .unwrap();
    assert_eq!(interview.status, InterviewStatus::Active);
    let interview = folio
        .add_interview_term(
            project.slug.as_str(),
            interview.slug.as_str(),
            InterviewTerm::create("ADR", "A decision record", vec!["decision log".to_string()])
                .unwrap(),
        )
        .unwrap();
    assert_eq!(interview.terms[0].term, "ADR");
    let interview = folio
        .add_question(
            project.slug.as_str(),
            interview.slug.as_str(),
            NewQuestion {
                title: "Where does state live?".to_string(),
                body: "Pick a source of truth.".to_string(),
                options: vec![
                    InterviewOption::create("md", "Markdown").unwrap(),
                    InterviewOption::create("db", "Database").unwrap(),
                ],
                deps: Vec::new(),
                round: None,
            },
        )
        .unwrap();
    assert_eq!(interview.questions[0].id, "q1");
    assert_eq!(interview.questions[0].status, QuestionStatus::Open);
    let interview = folio
        .recommend_question(
            project.slug.as_str(),
            interview.slug.as_str(),
            "q1",
            "md".to_string(),
            "Portable".to_string(),
        )
        .unwrap();
    assert_eq!(
        interview.questions[0]
            .recommendation
            .as_ref()
            .unwrap()
            .option,
        "md"
    );
    let interview = folio
        .answer_question(
            project.slug.as_str(),
            interview.slug.as_str(),
            "q1",
            NewAnswer {
                option: Some("md".to_string()),
                text: None,
            },
        )
        .unwrap();
    assert_eq!(interview.questions[0].status, QuestionStatus::Answered);
    let interview = folio
        .add_interview_message(
            project.slug.as_str(),
            interview.slug.as_str(),
            "q1",
            "agent".to_string(),
            "Keep the file portable.".to_string(),
        )
        .unwrap();
    assert_eq!(
        interview.questions[0].thread[0].body,
        "Keep the file portable."
    );
    let decision = folio
        .create_decision_from_interview(
            project.slug.as_str(),
            interview.slug.as_str(),
            "q1",
            "tester",
        )
        .unwrap();
    assert_eq!(decision.content.title, "Where does state live?");
    assert_eq!(decision.content.chosen, "md");
    assert_eq!(
        decision.interview_id.as_deref(),
        Some(interview.id.as_str())
    );
    assert_eq!(decision.question_id, "q1");
    let duplicate = folio.create_decision_from_interview(
        project.slug.as_str(),
        interview.slug.as_str(),
        "q1",
        "tester",
    );
    assert!(matches!(duplicate, Err(DomainError::Conflict(_))));
    let interview = folio
        .complete_interview(project.slug.as_str(), interview.slug.as_str())
        .unwrap();
    assert_eq!(interview.status, InterviewStatus::Completed);
    let listed = folio
        .list_interviews(
            project.slug.as_str(),
            &InterviewFilter {
                status: Some(InterviewStatus::Completed),
                ..InterviewFilter::default()
            },
        )
        .unwrap();
    assert_eq!(listed.len(), 1);
    let events = folio
        .list_interview_events(project.slug.as_str(), interview.slug.as_str())
        .unwrap();
    assert_eq!(events.len(), 7);
    assert_eq!(events[0].seq, 1);
    assert_eq!(events[0].actions[0].action, "create");
    assert_eq!(events[1].actions[0].action, "term");
    assert_eq!(events[2].actions[0].action, "question");
    assert_eq!(events[3].actions[0].action, "recommend");
    assert_eq!(events[4].actions[0].answer_kind.as_deref(), Some("option"));
    assert_eq!(events[5].actions[0].action, "message");
    assert_eq!(events[6].actions[0].action, "complete");
}

#[test]
fn records_feedback_and_threads() {
    let folio = folio();
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "OAuth callback");
    let feedback = folio
        .create_feedback(
            project.slug.as_str(),
            NewFeedback {
                issue: Some(ticket.slug.to_string()),
                kind: FeedbackKind::Doc,
                page: "/".to_string(),
                host: "localhost".to_string(),
                widget_id: "seed-d1".to_string(),
                anchor: FeedbackAnchor {
                    xpath: "/html/body/main/p[1]".to_string(),
                    x: 0.1,
                    y: 0.1,
                },
                content: "Shorten this paragraph.".to_string(),
                author: "tester".to_string(),
            },
        )
        .unwrap();
    assert_eq!(feedback.status, FeedbackStatus::Open);
    let feedback = folio
        .add_feedback_message(
            project.slug.as_str(),
            feedback.id.as_str(),
            NewFeedbackMessage {
                author: "reviewer".to_string(),
                content: "Agreed.".to_string(),
            },
        )
        .unwrap();
    assert_eq!(feedback.messages.len(), 1);
    let feedback = folio
        .add_feedback_correction(
            project.slug.as_str(),
            feedback.id.as_str(),
            NewFeedbackCorrection {
                author: "reviewer".to_string(),
                content: "Shorter intro.".to_string(),
            },
        )
        .unwrap();
    assert_eq!(feedback.corrections.len(), 1);
    let correction_id = feedback.corrections[0].id.clone();
    let feedback = folio
        .resolve_feedback_correction(project.slug.as_str(), feedback.id.as_str(), &correction_id)
        .unwrap();
    assert!(feedback.corrections[0].resolved);
    let open = folio
        .list_feedback(
            project.slug.as_str(),
            &FeedbackFilter {
                status: Some(FeedbackStatus::Open),
                ..FeedbackFilter::default()
            },
        )
        .unwrap();
    assert_eq!(open.len(), 1);
    let resolved = folio
        .resolve_feedback(project.slug.as_str(), feedback.id.as_str())
        .unwrap();
    assert_eq!(resolved.status, FeedbackStatus::Resolved);
}

#[test]
fn reopens_closed_feedback_only() {
    let folio = folio();
    let project = project(&folio);
    let slug = project.slug.as_str();
    let feedback = folio
        .create_feedback(
            slug,
            NewFeedback {
                issue: None,
                kind: FeedbackKind::Doc,
                page: "/".to_string(),
                host: "localhost".to_string(),
                widget_id: String::new(),
                anchor: FeedbackAnchor::default(),
                content: "Shorten this paragraph.".to_string(),
                author: "tester".to_string(),
            },
        )
        .unwrap();
    let id = feedback.id.as_str();
    assert!(matches!(
        folio.reopen_feedback(slug, id),
        Err(DomainError::Conflict(_))
    ));
    folio.dismiss_feedback(slug, id).unwrap();
    let reopened = folio.reopen_feedback(slug, id).unwrap();
    assert_eq!(reopened.status, FeedbackStatus::Open);
    assert_eq!(
        folio.get_feedback(slug, id).unwrap().status,
        FeedbackStatus::Open
    );
}

#[test]
fn claims_and_releases_a_ticket() {
    let folio = folio();
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "Claimed work");
    let first = folio
        .claim_ticket(
            project.slug.as_str(),
            ticket.slug.as_str(),
            "ana",
            "session-a",
            30,
            false,
        )
        .unwrap();
    assert_eq!(first.actor, "ana");
    let conflict = folio.claim_ticket(
        project.slug.as_str(),
        ticket.slug.as_str(),
        "bo",
        "session-b",
        30,
        false,
    );
    assert!(matches!(conflict, Err(DomainError::Conflict(_))));
    let forced = folio
        .claim_ticket(
            project.slug.as_str(),
            ticket.slug.as_str(),
            "bo",
            "session-b",
            30,
            true,
        )
        .unwrap();
    assert_eq!(forced.actor, "bo");
    assert_eq!(
        folio
            .claim_for_ticket(project.slug.as_str(), ticket.slug.as_str())
            .unwrap()
            .unwrap()
            .actor,
        "bo"
    );
    assert_eq!(folio.claims(project.slug.as_str()).unwrap().len(), 1);
    folio
        .release_ticket(project.slug.as_str(), ticket.slug.as_str())
        .unwrap();
    assert!(
        folio
            .claim_for_ticket(project.slug.as_str(), ticket.slug.as_str())
            .unwrap()
            .is_none()
    );
}

fn titled(title: &str) -> NewTicket {
    NewTicket {
        title: title.to_string(),
        ..NewTicket::default()
    }
}

#[test]
fn creates_a_ticket_with_its_planning_fields() {
    let folio = folio();
    let project = project(&folio);
    let blocker = ticket(&folio, &project, "Blocker");

    let created = folio
        .create_ticket(
            "acme-web",
            NewTicket {
                assignee: " Ana ".to_string(),
                due_date: Some(now()),
                external_ref: "JIRA-1".to_string(),
                wayfinder: Some(Wayfinder::Research),
                depends_on: vec!["blocker".to_string()],
                ..titled("Planned")
            },
        )
        .unwrap();

    let stored = folio.get_ticket("acme-web", "planned").unwrap();
    assert_eq!(stored, created);
    assert_eq!(stored.assignee, "Ana");
    assert_eq!(stored.due_date, Some(now()));
    assert_eq!(stored.external_ref, "JIRA-1");
    assert_eq!(stored.wayfinder, Some(Wayfinder::Research));
    assert_eq!(stored.depends_on, vec![blocker.id]);
}

#[test]
fn updates_and_clears_the_planning_fields() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Blocker");
    ticket(&folio, &project, "Work");

    let set = folio
        .update_ticket(
            "acme-web",
            "work",
            TicketUpdate {
                assignee: Some("Ana".to_string()),
                due_date: Some(Some(now())),
                external_ref: Some("JIRA-1".to_string()),
                wayfinder: Some(Some(Wayfinder::Task)),
                depends_on: Some(vec!["blocker".to_string()]),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(set.assignee, "Ana");
    assert_eq!(set.depends_on.len(), 1);
    let events = folio.ticket_events("acme-web", "work").unwrap();
    assert_eq!(
        events.last().unwrap().meta["fields"],
        "assignee,due_date,external_ref,wayfinder,depends_on"
    );

    let cleared = folio
        .update_ticket(
            "acme-web",
            "work",
            TicketUpdate {
                assignee: Some(String::new()),
                due_date: Some(None),
                external_ref: Some(String::new()),
                wayfinder: Some(None),
                depends_on: Some(Vec::new()),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(cleared.assignee, "");
    assert_eq!(cleared.due_date, None);
    assert_eq!(cleared.external_ref, "");
    assert_eq!(cleared.wayfinder, None);
    assert!(cleared.depends_on.is_empty());
}

#[test]
fn relates_tickets_without_repeats_or_itself() {
    let folio = folio();
    let project = project(&folio);
    let one = ticket(&folio, &project, "One");
    let two = ticket(&folio, &project, "Two");
    let relate = |references: Vec<&str>| {
        folio.update_ticket(
            "acme-web",
            "one",
            TicketUpdate {
                related_to: Some(references.into_iter().map(ToString::to_string).collect()),
                ..TicketUpdate::default()
            },
        )
    };

    let related = relate(vec!["two", two.id.as_str(), one.id.as_str()]).unwrap();
    assert_eq!(related.related_to, vec![two.id]);
    assert!(matches!(
        relate(vec!["missing"]),
        Err(DomainError::NotFound(_))
    ));
    assert!(relate(Vec::new()).unwrap().related_to.is_empty());
}

#[test]
fn refuses_dependency_and_parent_cycles() {
    let folio = folio();
    let project = project(&folio);
    for title in ["One", "Two", "Three"] {
        ticket(&folio, &project, title);
    }
    let depend = |on: &str, reference: &str| {
        folio.update_ticket(
            "acme-web",
            reference,
            TicketUpdate {
                depends_on: Some(vec![on.to_string()]),
                ..TicketUpdate::default()
            },
        )
    };
    let nest = |parent: &str, reference: &str| {
        folio.update_ticket(
            "acme-web",
            reference,
            TicketUpdate {
                parent: Some(Some(parent.to_string())),
                ..TicketUpdate::default()
            },
        )
    };

    depend("one", "two").unwrap();
    depend("two", "three").unwrap();
    for result in [depend("three", "one"), depend("one", "one")] {
        assert!(matches!(
            result,
            Err(DomainError::Invalid {
                field: "depends_on",
                ..
            })
        ));
    }

    nest("one", "two").unwrap();
    nest("two", "three").unwrap();
    for result in [nest("three", "one"), nest("one", "one")] {
        assert!(matches!(
            result,
            Err(DomainError::Invalid {
                field: "parent",
                ..
            })
        ));
    }
    let one = folio.get_ticket("acme-web", "one").unwrap();
    assert!(one.depends_on.is_empty() && one.parent_id.is_none());
}

#[test]
fn the_frontier_lists_the_children_that_can_start() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Map");
    let child = |title: &str, input: NewTicket| {
        folio
            .create_ticket(
                "acme-web",
                NewTicket {
                    parent: Some("map".to_string()),
                    ..NewTicket {
                        title: title.to_string(),
                        ..input
                    }
                },
            )
            .unwrap()
    };
    child("Free", NewTicket::default());
    child(
        "Waiting",
        NewTicket {
            depends_on: vec!["free".to_string()],
            ..NewTicket::default()
        },
    );
    child(
        "Taken",
        NewTicket {
            assignee: "Ana".to_string(),
            ..NewTicket::default()
        },
    );
    child("Stuck", NewTicket::default());
    folio
        .set_ticket_status("acme-web", "stuck", Status::Blocked)
        .unwrap();
    let slugs = || {
        folio
            .ticket_frontier("acme-web", "map")
            .unwrap()
            .iter()
            .map(|ticket| ticket.slug.to_string())
            .collect::<Vec<_>>()
    };

    assert_eq!(slugs(), ["free"]);
    folio
        .set_ticket_status("acme-web", "free", Status::Done)
        .unwrap();
    assert_eq!(slugs(), ["waiting"]);
}

#[test]
fn startable_tickets_cover_a_project_or_one_parent() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Feature");
    for (title, parent, depends_on, priority) in [
        ("Part", Some("feature"), vec![], Priority::Low),
        ("Later part", Some("feature"), vec!["part"], Priority::High),
        ("Loose", None, vec![], Priority::Medium),
    ] {
        folio
            .create_ticket(
                "acme-web",
                NewTicket {
                    title: title.to_string(),
                    parent: parent.map(String::from),
                    depends_on: depends_on.into_iter().map(String::from).collect(),
                    priority,
                    ..NewTicket::default()
                },
            )
            .unwrap();
    }
    let slugs = |parent| {
        folio
            .startable_tickets("acme-web", parent)
            .unwrap()
            .iter()
            .map(|ready| ready.ticket.slug.to_string())
            .collect::<Vec<_>>()
    };

    assert_eq!(slugs(None), ["part", "loose"]);
    assert_eq!(slugs(Some("feature")), ["part"]);
    assert!(folio.startable_tickets("acme-web", Some("nope")).is_err());
}

#[test]
fn the_overview_leaves_out_archived_tickets_and_prefers_a_written_handoff() {
    let folio = folio();
    project(&folio);
    for title in ["Kept", "Hidden"] {
        folio
            .create_ticket(
                "acme-web",
                NewTicket {
                    title: title.to_string(),
                    ..NewTicket::default()
                },
            )
            .unwrap();
        folio
            .set_ticket_status("acme-web", &title.to_lowercase(), Status::InProgress)
            .unwrap();
    }
    folio
        .update_ticket(
            "acme-web",
            "hidden",
            TicketUpdate {
                archived: Some(true),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    let hand_off = |body: &str, draft: bool| {
        let mut provenance = Provenance::default();
        if draft {
            provenance.mark_draft();
        }
        folio
            .write_entry(NewEntry {
                origin: Default::default(),
                project: "acme-web".to_string(),
                kind: EntryKind::Handoff,
                ticket: Some("kept".to_string()),
                plan: None,
                title: None,
                slug: None,
                body: body.to_string(),
                tags: Vec::new(),
                outcome: Some(HandoffOutcome::Succeeded),
                meta: provenance.into(),
            })
            .unwrap();
    };
    hand_off("## State\n\nWritten by the agent.", false);
    hand_off("Built by the hook.", true);

    let overview = folio.overview("acme-web").unwrap();

    assert_eq!((overview.progress.done, overview.progress.total), (0, 1));
    assert_eq!(overview.in_progress.len(), 1);
    assert_eq!(overview.in_progress[0].state, "Written by the agent.");
    assert!(overview.next.is_empty() && overview.blocked.is_empty());
}

#[test]
fn lists_the_tickets_of_an_assignee() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Free");
    folio
        .create_ticket(
            "acme-web",
            NewTicket {
                assignee: "Ana".to_string(),
                ..titled("Taken")
            },
        )
        .unwrap();

    let listed = folio
        .list_tickets(
            "acme-web",
            &TicketFilter {
                assignee: Some("ana".to_string()),
                ..TicketFilter::default()
            },
        )
        .unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].slug.as_str(), "taken");
}

#[test]
fn creates_a_ticket_with_a_status_and_a_slug() {
    let folio = folio();
    project(&folio);
    let input = || NewTicket {
        status: Some(Status::InProgress),
        slug: Some("oauth".to_string()),
        ..titled("Wire the callback")
    };

    let created = folio.create_ticket("acme-web", input()).unwrap();
    assert_eq!(created.slug.as_str(), "oauth");
    assert_eq!(created.status, Status::InProgress);

    assert!(matches!(
        folio.create_ticket("acme-web", input()),
        Err(DomainError::Conflict(_))
    ));
}

#[test]
fn reopening_a_ticket_clears_its_answer() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    folio
        .resolve_ticket("acme-web", "work", "Use Markdown", None)
        .unwrap();

    let reopened = folio
        .set_ticket_status("acme-web", "work", Status::Open)
        .unwrap();

    assert_eq!(reopened.status, Status::Open);
    assert_eq!(reopened.resolution, "");
    assert_eq!(reopened.resolution_entry, None);
}

#[test]
fn cancels_a_ticket_with_its_reason() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");

    let cancelled = folio
        .cancel_ticket("acme-web", "work", "Out of scope", Some("The why."))
        .unwrap();

    assert_eq!(cancelled.status, Status::Cancelled);
    assert_eq!(cancelled.resolution, "Out of scope");
    let entries = folio
        .list_entries("acme-web", &folio_domain::EntryFilter::default())
        .unwrap();
    assert!(
        entries
            .iter()
            .any(|entry| entry.kind == EntryKind::Resolution && entry.body == "The why.")
    );
    let events = folio.ticket_events("acme-web", "work").unwrap();
    assert_eq!(events.last().unwrap().to, "cancelled");
    assert!(matches!(
        folio.resolve_ticket("acme-web", "work", "Done after all", None),
        Err(DomainError::Conflict(_))
    ));
}

fn addressed(kind: EntryKind, title: &str, body: &str) -> NewEntry {
    NewEntry {
        origin: Default::default(),
        project: "acme-web".to_string(),
        kind,
        ticket: None,
        plan: None,
        title: Some(title.to_string()),
        slug: None,
        body: body.to_string(),
        tags: vec!["bug".to_string()],
        outcome: None,
        meta: BTreeMap::new(),
    }
}

#[test]
fn updates_only_the_given_plan_fields() {
    let folio = folio();
    let project = project(&folio);
    let work = ticket(&folio, &project, "Work");
    folio
        .create_plan(
            "acme-web",
            NewPlan {
                title: "Harden OAuth".to_string(),
                goal: "Survive retries".to_string(),
                ticket: Some("work".to_string()),
                status: PlanStatus::Draft,
                tags: vec!["auth".to_string()],
            },
        )
        .unwrap();

    let updated = folio
        .update_plan(
            "acme-web",
            "harden-oauth",
            PlanUpdate {
                status: Some(PlanStatus::Active),
                ..PlanUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(updated.status, PlanStatus::Active);
    assert_eq!(updated.title, "Harden OAuth");
    assert_eq!(updated.goal, "Survive retries");
    assert_eq!(updated.tags, ["auth"]);
    assert_eq!(updated.ticket_id, Some(work.id));

    let detached = folio
        .update_plan(
            "acme-web",
            "harden-oauth",
            PlanUpdate {
                ticket: Some(None),
                ..PlanUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(detached.ticket_id, None);
}

#[test]
fn updates_only_the_given_entry_fields() {
    let folio = folio();
    let project = project(&folio);
    let work = ticket(&folio, &project, "Work");
    folio
        .write_entry(addressed(EntryKind::Journal, "Shipped", "Body"))
        .unwrap();

    let updated = folio
        .update_entry(
            "acme-web",
            EntryKind::Journal,
            "shipped",
            EntryUpdate {
                ticket: Some(Some("work".to_string())),
                branch: Some("feat/nav".to_string()),
                pr: Some("42".to_string()),
                external_ref: Some("JIRA-1".to_string()),
                ..EntryUpdate::default()
            },
        )
        .unwrap();

    assert_eq!(updated.title, "Shipped");
    assert_eq!(updated.body, "Body");
    assert_eq!(updated.tags, ["bug"]);
    assert_eq!(updated.ticket_id, Some(work.id));
    assert_eq!(updated.branch, "feat/nav");
    assert_eq!(updated.pr, "42");
    assert_eq!(updated.external_ref, "JIRA-1");
}

#[test]
fn writes_to_the_named_kind_when_a_doc_and_a_journal_share_a_slug() {
    let folio = folio();
    project(&folio);
    folio
        .write_entry(addressed(EntryKind::Doc, "Release", "Doc body"))
        .unwrap();
    folio
        .write_entry(addressed(EntryKind::Journal, "Release", "Journal body"))
        .unwrap();

    let updated = folio
        .update_entry(
            "acme-web",
            EntryKind::Journal,
            "release",
            EntryUpdate {
                body: Some("New body".to_string()),
                ..EntryUpdate::default()
            },
        )
        .unwrap();
    let appended = folio
        .append_entry("acme-web", EntryKind::Journal, "release", "More")
        .unwrap();

    assert_eq!(updated.kind, EntryKind::Journal);
    assert_eq!(appended.kind, EntryKind::Journal);
    assert_eq!(appended.body, "New body\n\nMore");
    let doc = folio.get_entry("acme-web", "release").unwrap();
    assert_eq!(doc.kind, EntryKind::Doc);
    assert_eq!(doc.body, "Doc body");
    assert!(matches!(
        folio.update_entry(
            "acme-web",
            EntryKind::Journal,
            doc.id.as_str(),
            EntryUpdate::default()
        ),
        Err(DomainError::NotFound(_))
    ));
}

#[test]
fn updates_only_the_given_knowledge_fields() {
    let folio = folio();
    let created = folio
        .create_knowledge(NewKnowledge {
            slug: None,
            title: "Lock contention".to_string(),
            body: "One writer.".to_string(),
            symptom: "The CLI stops".to_string(),
            errors: vec!["workspace is locked".to_string()],
            ..NewKnowledge::default()
        })
        .unwrap();
    assert_eq!(created.symptom, "The CLI stops");

    let updated = folio
        .update_knowledge(
            "lock-contention",
            KnowledgeUpdate {
                cause: Some("Two writers".to_string()),
                fix: Some("Wait".to_string()),
                verification: Some("The next command runs".to_string()),
                source: Some("folio".to_string()),
                ..KnowledgeUpdate::default()
            },
        )
        .unwrap();

    assert_eq!(updated.title, "Lock contention");
    assert_eq!(updated.body, "One writer.");
    assert_eq!(updated.symptom, "The CLI stops");
    assert_eq!(updated.errors, ["workspace is locked"]);
    assert_eq!(updated.cause, "Two writers");
    assert_eq!(updated.fix, "Wait");
    assert_eq!(updated.verification, "The next command runs");
    assert_eq!(updated.source, "folio");
}

#[test]
fn updates_only_the_given_project_fields() {
    let folio = folio();
    project(&folio);

    let updated = folio
        .update_project(
            "acme-web",
            ProjectUpdate {
                archived: Some(true),
                ..ProjectUpdate::default()
            },
        )
        .unwrap();

    assert!(updated.audit.archived);
    assert_eq!(updated.name, "Acme Web");
    assert_eq!(updated.description, "Client");
}

fn linked(
    kind: EntryKind,
    title: Option<&str>,
    ticket: Option<&str>,
    plan: Option<&str>,
) -> NewEntry {
    NewEntry {
        title: title.map(str::to_string),
        ticket: ticket.map(str::to_string),
        plan: plan.map(str::to_string),
        outcome: (kind == EntryKind::Handoff).then_some(HandoffOutcome::Succeeded),
        ..addressed(kind, "", "Body")
    }
}

fn draft_plan(title: &str, ticket: Option<&str>) -> NewPlan {
    NewPlan {
        title: title.to_string(),
        goal: String::new(),
        ticket: ticket.map(str::to_string),
        status: PlanStatus::Draft,
        tags: Vec::new(),
    }
}

#[test]
fn purging_a_deleted_ticket_detaches_the_work_and_removes_its_own_records() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    folio
        .create_ticket(
            "acme-web",
            NewTicket {
                parent: Some("work".to_string()),
                depends_on: vec!["work".to_string()],
                ..titled("Child")
            },
        )
        .unwrap();
    folio
        .create_plan("acme-web", draft_plan("Harden", Some("work")))
        .unwrap();
    for (kind, title) in [
        (EntryKind::Doc, Some("Quirks")),
        (EntryKind::Journal, Some("Today")),
        (EntryKind::Log, None),
        (EntryKind::Handoff, None),
    ] {
        folio
            .write_entry(linked(kind, title, Some("work"), None))
            .unwrap();
    }
    folio
        .create_interview(
            "acme-web",
            NewInterview {
                topic: "Storage".to_string(),
                issue: Some("work".to_string()),
                terms: Vec::new(),
                created_by: String::new(),
            },
        )
        .unwrap();
    folio
        .claim_ticket("acme-web", "work", "ana", "s1", 30, false)
        .unwrap();

    let work = folio.get_ticket("acme-web", "work").unwrap();
    folio.delete_ticket("acme-web", "work").unwrap();
    let kept = folio.get_ticket("acme-web", "child").unwrap();
    assert_eq!(kept.parent_id, Some(work.id.clone()));

    let purged = folio.purge(&PurgeFilter::default()).unwrap();

    assert_eq!(purged.tickets, vec![work.id]);
    assert_eq!(purged.detached, 5);
    assert_eq!(purged.entries, 2);
    assert!(matches!(
        folio.get_ticket("acme-web", "work"),
        Err(DomainError::NotFound(_))
    ));
    let child = folio.get_ticket("acme-web", "child").unwrap();
    assert_eq!(child.parent_id, None);
    assert!(child.depends_on.is_empty());
    assert_eq!(
        folio.get_plan("acme-web", "harden").unwrap().ticket_id,
        None
    );
    let entries = folio
        .list_entries("acme-web", &folio_domain::EntryFilter::default())
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.ticket_id.is_none()));
    assert_eq!(
        folio.get_interview("acme-web", "storage").unwrap().issue_id,
        None
    );
    assert!(folio.claims("acme-web").unwrap().is_empty());
}

#[test]
fn purging_a_deleted_plan_detaches_its_tickets_and_removes_its_logs() {
    let folio = folio();
    project(&folio);
    folio
        .create_plan("acme-web", draft_plan("Harden", None))
        .unwrap();
    folio
        .create_ticket(
            "acme-web",
            NewTicket {
                plan: Some("harden".to_string()),
                ..titled("Step")
            },
        )
        .unwrap();
    folio
        .write_entry(linked(EntryKind::Log, None, None, Some("harden")))
        .unwrap();
    folio
        .write_entry(linked(EntryKind::Doc, Some("Quirks"), None, Some("harden")))
        .unwrap();

    folio.delete_plan("acme-web", "harden").unwrap();
    assert!(
        folio
            .get_ticket("acme-web", "step")
            .unwrap()
            .plan_id
            .is_some()
    );

    let purged = folio.purge(&PurgeFilter::default()).unwrap();

    assert_eq!((purged.plans, purged.detached, purged.entries), (1, 2, 1));
    assert_eq!(folio.get_ticket("acme-web", "step").unwrap().plan_id, None);
    assert_eq!(folio.get_entry("acme-web", "quirks").unwrap().plan_id, None);
    assert!(
        folio
            .list_plans("acme-web", &Default::default())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn deletes_an_entry_of_the_named_kind_only() {
    let folio = folio();
    project(&folio);
    for kind in [EntryKind::Doc, EntryKind::Journal] {
        folio
            .write_entry(addressed(kind, "Release", "Body"))
            .unwrap();
    }

    folio
        .delete_entry("acme-web", EntryKind::Journal, "release")
        .unwrap();

    let doc = folio.get_entry("acme-web", "release").unwrap();
    assert_eq!(doc.kind, EntryKind::Doc);
    assert!(matches!(
        folio.delete_entry("acme-web", EntryKind::Journal, "release"),
        Err(DomainError::NotFound(_))
    ));
}

#[test]
fn deletes_a_note_and_a_project_with_its_claims() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    folio
        .claim_ticket("acme-web", "work", "ana", "s1", 30, false)
        .unwrap();
    folio
        .create_knowledge(NewKnowledge {
            slug: None,
            title: "Locked".to_string(),
            ..NewKnowledge::default()
        })
        .unwrap();

    folio.delete_knowledge("locked").unwrap();
    folio.delete_project("acme-web").unwrap();

    assert!(
        folio
            .list_knowledge(&Default::default())
            .unwrap()
            .is_empty()
    );
    assert!(folio.list_projects().unwrap().is_empty());
}

#[test]
fn changes_a_slug_and_refuses_one_in_use() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    ticket(&folio, &project, "Other");
    let slug = |value: &str| TicketUpdate {
        slug: Some(value.to_string()),
        ..TicketUpdate::default()
    };

    assert!(matches!(
        folio.update_ticket("acme-web", "work", slug("other")),
        Err(DomainError::Conflict(_))
    ));
    folio
        .update_ticket("acme-web", "work", slug("work"))
        .unwrap();
    let renamed = folio
        .update_ticket("acme-web", "work", slug("oauth"))
        .unwrap();
    assert_eq!(renamed.slug.as_str(), "oauth");
    assert!(folio.get_ticket("acme-web", "work").is_err());
    let events = folio.ticket_events("acme-web", "oauth").unwrap();
    assert_eq!(events.last().unwrap().meta["fields"], "slug");

    folio
        .write_entry(addressed(EntryKind::Doc, "Quirks", "Body"))
        .unwrap();
    let doc = folio
        .update_entry(
            "acme-web",
            EntryKind::Doc,
            "quirks",
            EntryUpdate {
                slug: Some("provider".to_string()),
                ..EntryUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(doc.slug.unwrap().as_str(), "provider");

    folio
        .create_knowledge(NewKnowledge {
            slug: None,
            title: "Locked".to_string(),
            ..NewKnowledge::default()
        })
        .unwrap();
    let note = folio
        .update_knowledge(
            "locked",
            KnowledgeUpdate {
                slug: Some("lock".to_string()),
                ..KnowledgeUpdate::default()
            },
        )
        .unwrap();
    assert_eq!(note.slug.as_str(), "lock");
}

fn asked(id: &str, title: &str) -> QuestionPatch {
    QuestionPatch {
        id: id.to_string(),
        title: Some(title.to_string()),
        options: Some(vec![
            InterviewOption::create("md", "Markdown").unwrap(),
            InterviewOption::create("db", "Database").unwrap(),
        ]),
        recommendation: Some(InterviewRecommendation {
            option: "md".to_string(),
            why: "Portable".to_string(),
        }),
        ..QuestionPatch::default()
    }
}

fn round(questions: Vec<QuestionPatch>) -> InterviewPatch {
    InterviewPatch {
        questions,
        ..InterviewPatch::default()
    }
}

fn interview_on_a_ticket() -> Folio {
    let folio = interview_on_work();
    folio
        .update_ticket(
            "acme-web",
            "work",
            TicketUpdate {
                wayfinder: Some(Some(Wayfinder::Grilling)),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    folio
}

fn interview_on_work() -> Folio {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    folio
        .create_interview(
            "acme-web",
            NewInterview {
                topic: "Storage".to_string(),
                issue: Some("work".to_string()),
                terms: Vec::new(),
                created_by: String::new(),
            },
        )
        .unwrap();
    folio
        .patch_interview(
            "acme-web",
            "storage",
            round(vec![
                asked("q1", "Where does state live?"),
                asked("q2", "Which format?"),
            ]),
        )
        .unwrap();
    folio
}

fn choose(folio: &Folio, question: &str, option: &str) {
    folio
        .answer_question(
            "acme-web",
            "storage",
            question,
            NewAnswer {
                option: Some(option.to_string()),
                text: None,
            },
        )
        .unwrap();
}

#[test]
fn pending_lists_only_the_users_input_that_is_not_handled() {
    let folio = interview_on_a_ticket();
    assert!(
        folio
            .pending_interview("acme-web", "storage")
            .unwrap()
            .events
            .is_empty()
    );
    choose(&folio, "q1", "db");
    for role in ["agent", "user"] {
        folio
            .add_interview_message(
                "acme-web",
                "storage",
                "q2",
                role.to_string(),
                format!("From the {role}"),
            )
            .unwrap();
    }

    let pending = folio.pending_interview("acme-web", "storage").unwrap();
    let actions: Vec<_> = pending
        .events
        .iter()
        .map(|event| event.actions[0].action.as_str())
        .collect();
    assert_eq!(actions, ["answer", "message"]);
    let last = pending.events.last().unwrap().seq;

    let patched = folio
        .patch_interview(
            "acme-web",
            "storage",
            InterviewPatch {
                handled: Some(last),
                ..InterviewPatch::default()
            },
        )
        .unwrap();
    assert_eq!(patched.handled, last);
    assert!(
        folio
            .pending_interview("acme-web", "storage")
            .unwrap()
            .events
            .is_empty()
    );
    for wrong in [last - 1, last + 100] {
        assert!(matches!(
            folio.patch_interview(
                "acme-web",
                "storage",
                InterviewPatch {
                    handled: Some(wrong),
                    ..InterviewPatch::default()
                },
            ),
            Err(DomainError::Invalid { .. })
        ));
    }
}

#[test]
fn a_patch_merges_by_id_and_writes_all_or_nothing() {
    let folio = interview_on_a_ticket();
    let patched = folio
        .patch_interview(
            "acme-web",
            "storage",
            InterviewPatch {
                terms: vec![InterviewTerm::create("ADR", "A record", Vec::new()).unwrap()],
                questions: vec![
                    QuestionPatch {
                        id: "q2".to_string(),
                        round: Some(2),
                        deps: Some(vec!["q3".to_string()]),
                        replies: vec!["Think of Git.".to_string()],
                        ..QuestionPatch::default()
                    },
                    asked("q3", "Who writes?"),
                ],
                handled: None,
            },
        )
        .unwrap();
    assert_eq!(patched.questions.len(), 3);
    assert_eq!(patched.questions[1].title, "Which format?");
    assert_eq!(patched.questions[1].round, 2);
    assert_eq!(patched.questions[1].thread[0].role, "agent");
    let redefined = folio
        .patch_interview(
            "acme-web",
            "storage",
            InterviewPatch {
                terms: vec![InterviewTerm::create("ADR", "A decision", Vec::new()).unwrap()],
                ..InterviewPatch::default()
            },
        )
        .unwrap();
    assert_eq!(redefined.terms.len(), 1);
    assert_eq!(redefined.terms[0].definition, "A decision");

    let refused = [
        InterviewPatch::default(),
        round(vec![QuestionPatch {
            id: "q9".to_string(),
            ..QuestionPatch::default()
        }]),
        round(vec![
            asked("q4", "Fine"),
            QuestionPatch {
                deps: Some(vec!["nope".to_string()]),
                ..asked("q5", "Unknown dependency")
            },
        ]),
        round(vec![QuestionPatch {
            id: "q3".to_string(),
            deps: Some(vec!["q2".to_string()]),
            ..QuestionPatch::default()
        }]),
        round(vec![QuestionPatch {
            id: "q1".to_string(),
            recommendation: Some(InterviewRecommendation {
                option: "nope".to_string(),
                why: String::new(),
            }),
            ..QuestionPatch::default()
        }]),
    ];
    for patch in refused {
        assert!(folio.patch_interview("acme-web", "storage", patch).is_err());
    }
    let kept = folio.get_interview("acme-web", "storage").unwrap();
    assert_eq!(kept.questions.len(), 3);
}

#[test]
fn a_patch_cannot_rewrite_a_question_the_user_answered() {
    let folio = interview_on_a_ticket();
    choose(&folio, "q1", "db");

    assert!(matches!(
        folio.patch_interview(
            "acme-web",
            "storage",
            round(vec![asked("q1", "Another question")])
        ),
        Err(DomainError::Conflict(_))
    ));
    let replied = folio
        .patch_interview(
            "acme-web",
            "storage",
            round(vec![QuestionPatch {
                id: "q1".to_string(),
                replies: vec!["Noted.".to_string()],
                ..QuestionPatch::default()
            }]),
        )
        .unwrap();
    assert_eq!(replied.questions[0].thread.len(), 1);
}

#[test]
fn a_question_added_after_a_patch_gets_a_free_id() {
    let folio = interview_on_a_ticket();
    folio
        .patch_interview(
            "acme-web",
            "storage",
            round(vec![asked("q4", "Skipped ahead")]),
        )
        .unwrap();
    let added = folio
        .add_question(
            "acme-web",
            "storage",
            NewQuestion {
                title: "Next".to_string(),
                body: String::new(),
                options: Vec::new(),
                deps: Vec::new(),
                round: None,
            },
        )
        .unwrap();
    assert_eq!(added.questions.last().unwrap().id, "q5");
}

#[test]
fn finishing_resolves_the_ticket_and_proposes_decisions() {
    let folio = interview_on_a_ticket();
    choose(&folio, "q1", "md");
    folio
        .patch_interview(
            "acme-web",
            "storage",
            round(vec![
                QuestionPatch {
                    id: "q1".to_string(),
                    durable: Some(true),
                    ..QuestionPatch::default()
                },
                asked("q3", "Which editor?"),
            ]),
        )
        .unwrap();
    choose(&folio, "q3", "md");
    assert!(matches!(
        folio.finish_interview("acme-web", "storage", "Markdown", "# Design", "tester"),
        Err(DomainError::Conflict(_))
    ));
    assert_ne!(
        folio.get_ticket("acme-web", "work").unwrap().status,
        Status::Done
    );
    folio.skip_question("acme-web", "storage", "q2").unwrap();
    assert!(
        folio
            .finish_interview("acme-web", "storage", "Markdown", " ", "tester")
            .is_err()
    );

    let finished = folio
        .finish_interview("acme-web", "storage", "Markdown", "# Design", "tester")
        .unwrap();

    assert_eq!(finished.interview.status, InterviewStatus::Completed);
    assert!(finished.resolved);
    assert_eq!(finished.ticket.status, Status::Done);
    assert_eq!(finished.ticket.resolution, "Markdown");
    let entry = finished.ticket.resolution_entry.unwrap();
    assert_eq!(
        folio.get_entry("acme-web", entry.as_str()).unwrap().body,
        "# Design"
    );
    assert_eq!(finished.decisions.len(), 1);
    assert_eq!(finished.decisions[0].status, DecisionStatus::Proposed);
    assert_eq!(finished.decisions[0].question_id, "q1");
    assert_eq!(finished.decisions[0].content.chosen, "md");
    assert_eq!(finished.decisions[0].content.why, "Portable");
    assert!(matches!(
        folio.finish_interview("acme-web", "storage", "Again", "# Design", "tester"),
        Err(DomainError::Conflict(_))
    ));
    assert!(matches!(
        folio.pending_interview("acme-web", "storage"),
        Err(DomainError::Conflict(_))
    ));
}

#[test]
fn finishing_keeps_a_work_ticket_open() {
    for (answer, doc, body) in [
        ("Markdown", "# Design", Some("Markdown\n\n# Design")),
        ("Markdown", "", Some("Markdown")),
        (" ", " ", None),
    ] {
        let folio = interview_on_work();
        gated(&folio);
        folio
            .patch_interview(
                "acme-web",
                "storage",
                round(vec![QuestionPatch {
                    id: "q1".to_string(),
                    durable: Some(true),
                    ..QuestionPatch::default()
                }]),
            )
            .unwrap();
        choose(&folio, "q1", "md");
        folio.skip_question("acme-web", "storage", "q2").unwrap();
        let before = folio.get_ticket("acme-web", "work").unwrap();

        let finished = folio
            .finish_interview("acme-web", "storage", answer, doc, "tester")
            .unwrap();

        assert_eq!(finished.interview.status, InterviewStatus::Completed);
        assert!(!finished.resolved);
        assert_eq!(finished.ticket, before);
        assert_eq!(folio.get_ticket("acme-web", "work").unwrap(), before);
        assert_eq!(finished.decisions.len(), 1);
        let saved = finished.doc.map(|entry| {
            assert_eq!(entry.kind, EntryKind::Doc);
            assert_eq!(entry.title, "Storage");
            assert_eq!(entry.ticket_id.as_ref(), Some(&before.id));
            entry.body
        });
        assert_eq!(saved.as_deref(), body);
    }
}

#[test]
fn only_a_question_ticket_is_resolved_by_its_interview() {
    for (wayfinder, resolved) in [
        (Wayfinder::Research, true),
        (Wayfinder::Prototype, true),
        (Wayfinder::Grilling, true),
        (Wayfinder::Task, false),
        (Wayfinder::Map, false),
    ] {
        assert_eq!(wayfinder.is_question(), resolved, "{wayfinder:?}");
    }
}

#[test]
fn a_long_answer_does_not_block_the_finish() {
    let folio = interview_on_a_ticket();
    folio
        .patch_interview(
            "acme-web",
            "storage",
            round(vec![QuestionPatch {
                id: "q3".to_string(),
                title: Some("?".repeat(400)),
                durable: Some(true),
                ..QuestionPatch::default()
            }]),
        )
        .unwrap();
    folio
        .answer_question(
            "acme-web",
            "storage",
            "q3",
            NewAnswer {
                option: None,
                text: Some("a".repeat(5000)),
            },
        )
        .unwrap();
    for question in ["q1", "q2"] {
        folio
            .skip_question("acme-web", "storage", question)
            .unwrap();
    }

    let finished = folio
        .finish_interview("acme-web", "storage", "Done", "# Design", "tester")
        .unwrap();

    assert_eq!(finished.decisions[0].content.title.chars().count(), 200);
    assert_eq!(finished.decisions[0].slug.as_str(), "decision");
    assert_eq!(finished.decisions[0].content.outcome.chars().count(), 4000);
}

#[test]
fn a_closed_interview_does_not_change() {
    let folio = interview_on_a_ticket();
    folio
        .patch_interview(
            "acme-web",
            "storage",
            InterviewPatch {
                questions: vec![QuestionPatch {
                    id: "late".to_string(),
                    title: Some("Anything else?".to_string()),
                    ..Default::default()
                }],
                ..Default::default()
            },
        )
        .unwrap();
    folio.complete_interview("acme-web", "storage").unwrap();
    let closed = folio.get_interview("acme-web", "storage").unwrap();

    let text = NewAnswer {
        option: None,
        text: Some("Yes".to_string()),
    };
    let attempts = [
        folio.answer_question("acme-web", "storage", "late", text),
        folio.skip_question("acme-web", "storage", "late"),
        folio.add_interview_message(
            "acme-web",
            "storage",
            "late",
            "user".to_string(),
            "Wait".to_string(),
        ),
        folio.recommend_question(
            "acme-web",
            "storage",
            "late",
            "yes".to_string(),
            String::new(),
        ),
        folio.add_interview_term(
            "acme-web",
            "storage",
            InterviewTerm::create("vault", "A folder", Vec::new()).unwrap(),
        ),
    ];

    for attempt in attempts {
        assert!(
            matches!(&attempt, Err(DomainError::Conflict(reason)) if reason.contains("closed")),
            "{attempt:?}"
        );
    }
    assert_eq!(folio.get_interview("acme-web", "storage").unwrap(), closed);
}

fn archive_ticket(folio: &Folio, project: &Project, ticket: &Ticket) -> Ticket {
    folio
        .update_ticket(
            project.slug.as_str(),
            ticket.slug.as_str(),
            TicketUpdate {
                archived: Some(true),
                ..TicketUpdate::default()
            },
        )
        .unwrap()
}

#[test]
fn archiving_records_the_actor() {
    let folio = folio().with_actor("ann@example.com");
    let project = project(&folio);
    let created = ticket(&folio, &project, "Work");

    let archived = archive_ticket(&folio, &project, &created);

    assert_eq!(archived.audit.archived_by, "ann@example.com");
    assert_eq!(archived.audit.archived_at, Some(now()));
}

#[test]
fn ticket_history_records_the_actor() {
    let folio = folio().with_actor("ann@example.com");
    let project = project(&folio);
    let created = ticket(&folio, &project, "Work");
    archive_ticket(&folio, &project, &created);

    let events = folio
        .ticket_events(project.slug.as_str(), created.slug.as_str())
        .unwrap();

    assert!(!events.is_empty());
    assert!(events.iter().all(|event| event.actor == "ann@example.com"));
}

#[test]
fn the_actor_defaults_to_local() {
    let folio = folio();
    let project = project(&folio);
    let created = ticket(&folio, &project, "Work");

    let archived = archive_ticket(&folio, &project, &created);

    assert_eq!(archived.audit.archived_by, "local");
}

#[test]
fn creating_records_the_actor_as_updated_by() {
    let folio = folio().with_actor("ann@example.com");
    let project = project(&folio);
    let created = ticket(&folio, &project, "Work");

    assert_eq!(project.audit.updated_by, "ann@example.com");
    assert_eq!(created.audit.updated_by, "ann@example.com");
}

#[test]
fn updating_records_the_actor_as_updated_by() {
    let memory = Arc::new(Memory::new());
    let ann = folio_on(memory.clone()).with_actor("ann@example.com");
    let project = project(&ann);
    let created = ticket(&ann, &project, "Work");
    let bob = folio_on(memory).with_actor("bob@example.com");

    let updated = bob
        .update_ticket(
            project.slug.as_str(),
            created.slug.as_str(),
            TicketUpdate {
                note: Some("new state".to_string()),
                ..TicketUpdate::default()
            },
        )
        .unwrap();

    assert_eq!(created.audit.updated_by, "ann@example.com");
    assert_eq!(updated.audit.updated_by, "bob@example.com");
}

#[test]
fn deleting_a_ticket_records_the_actor_on_detached_children() {
    let memory = Arc::new(Memory::new());
    let ann = folio_on(memory.clone()).with_actor("ann@example.com");
    let project = project(&ann);
    let parent = ticket(&ann, &project, "Parent");
    let child = ann
        .create_ticket(
            project.slug.as_str(),
            NewTicket {
                title: "Child".to_string(),
                parent: Some(parent.slug.to_string()),
                ..Default::default()
            },
        )
        .unwrap();
    let bob = folio_on(memory).with_actor("bob@example.com");

    bob.delete_ticket(project.slug.as_str(), parent.slug.as_str())
        .unwrap();
    bob.purge(&PurgeFilter::default()).unwrap();

    let detached = bob
        .list_tickets(project.slug.as_str(), &TicketFilter::default())
        .unwrap()
        .into_iter()
        .find(|ticket| ticket.id == child.id)
        .unwrap();
    assert_eq!(detached.audit.updated_by, "bob@example.com");
}

fn archiver() -> (Folio, Project) {
    let folio = folio().with_actor("ann@example.com");
    let project = project(&folio);
    (folio, project)
}

#[test]
fn archives_and_unarchives_an_entry() {
    let (folio, project) = archiver();
    let entry = folio
        .write_entry(NewEntry {
            origin: Default::default(),
            project: project.slug.to_string(),
            kind: EntryKind::Journal,
            ticket: None,
            plan: None,
            title: Some("Standup".to_string()),
            slug: None,
            body: "Notes".to_string(),
            tags: Vec::new(),
            outcome: None,
            meta: BTreeMap::new(),
        })
        .unwrap();
    let slug = project.slug.as_str();

    let archived = folio
        .set_entry_archived(slug, entry.id.as_str(), true)
        .unwrap();
    assert_eq!(archived.audit.archived_by, "ann@example.com");
    let hidden = folio.list_entries(slug, &EntryFilter::default()).unwrap();
    assert!(hidden.is_empty());
    let all = EntryFilter {
        archived: Archived::Include,
        ..EntryFilter::default()
    };
    assert_eq!(folio.list_entries(slug, &all).unwrap().len(), 1);

    folio
        .set_entry_archived(slug, entry.id.as_str(), false)
        .unwrap();
    let shown = folio.list_entries(slug, &EntryFilter::default()).unwrap();
    assert_eq!(shown.len(), 1);
}

#[test]
fn archives_and_unarchives_a_plan() {
    let (folio, project) = archiver();
    let slug = project.slug.as_str();
    let plan = folio
        .create_plan(
            slug,
            NewPlan {
                title: "Rollout".to_string(),
                goal: String::new(),
                ticket: None,
                status: PlanStatus::Active,
                tags: Vec::new(),
            },
        )
        .unwrap();

    let archived = folio
        .set_plan_archived(slug, plan.slug.as_str(), true)
        .unwrap();
    assert_eq!(archived.audit.archived_by, "ann@example.com");
    assert!(
        folio
            .list_plans(slug, &PlanFilter::default())
            .unwrap()
            .is_empty()
    );
    let only = PlanFilter {
        archived: Archived::Only,
        ..PlanFilter::default()
    };
    assert_eq!(folio.list_plans(slug, &only).unwrap().len(), 1);

    folio
        .set_plan_archived(slug, plan.slug.as_str(), false)
        .unwrap();
    assert_eq!(
        folio
            .list_plans(slug, &PlanFilter::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn archives_and_unarchives_a_knowledge_note() {
    let (folio, _) = archiver();
    let note = folio
        .create_knowledge(NewKnowledge {
            slug: None,
            title: "Lock contention".to_string(),
            body: "One writer.".to_string(),
            ..NewKnowledge::default()
        })
        .unwrap();

    let archived = folio
        .set_knowledge_archived(note.slug.as_str(), true)
        .unwrap();
    assert_eq!(archived.audit.archived_by, "ann@example.com");
    assert!(
        folio
            .list_knowledge(&KnowledgeFilter::default())
            .unwrap()
            .is_empty()
    );
    let all = KnowledgeFilter {
        archived: Archived::Include,
        ..KnowledgeFilter::default()
    };
    assert_eq!(folio.list_knowledge(&all).unwrap().len(), 1);

    folio
        .set_knowledge_archived(note.slug.as_str(), false)
        .unwrap();
    assert_eq!(
        folio
            .list_knowledge(&KnowledgeFilter::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn archives_and_unarchives_a_decision() {
    let (folio, project) = archiver();
    let slug = project.slug.as_str();
    let content = DecisionContent::create(
        "Use Markdown",
        "Context",
        Vec::new(),
        vec![DecisionOption::create("md", "Markdown", Vec::new(), Vec::new()).unwrap()],
        "md",
        "Portable",
        "Why",
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let decision = folio
        .create_decision(
            slug,
            NewDecision {
                content,
                issue: None,
                interview_id: None,
                question_id: "storage".to_string(),
                supersedes: None,
                created_by: "tester".to_string(),
                slug: None,
            },
        )
        .unwrap();

    let archived = folio
        .set_decision_archived(slug, decision.number, true)
        .unwrap();
    assert_eq!(archived.audit.archived_by, "ann@example.com");
    assert!(
        folio
            .list_decisions(slug, &DecisionFilter::default())
            .unwrap()
            .is_empty()
    );
    let all = DecisionFilter {
        archived: Archived::Include,
        ..DecisionFilter::default()
    };
    assert_eq!(folio.list_decisions(slug, &all).unwrap().len(), 1);

    folio
        .set_decision_archived(slug, decision.number, false)
        .unwrap();
    assert_eq!(
        folio
            .list_decisions(slug, &DecisionFilter::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn archives_and_unarchives_an_interview() {
    let (folio, project) = archiver();
    let slug = project.slug.as_str();
    let interview = folio
        .create_interview(
            slug,
            NewInterview {
                topic: "Storage approach".to_string(),
                issue: None,
                terms: Vec::new(),
                created_by: "tester".to_string(),
            },
        )
        .unwrap();

    let archived = folio
        .set_interview_archived(slug, interview.slug.as_str(), true)
        .unwrap();
    assert_eq!(archived.audit.archived_by, "ann@example.com");
    assert!(
        folio
            .list_interviews(slug, &InterviewFilter::default())
            .unwrap()
            .is_empty()
    );
    let all = InterviewFilter {
        archived: Archived::Include,
        ..InterviewFilter::default()
    };
    assert_eq!(folio.list_interviews(slug, &all).unwrap().len(), 1);

    folio
        .set_interview_archived(slug, interview.slug.as_str(), false)
        .unwrap();
    assert_eq!(
        folio
            .list_interviews(slug, &InterviewFilter::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn archives_and_unarchives_feedback() {
    let (folio, project) = archiver();
    let slug = project.slug.as_str();
    let feedback = folio
        .create_feedback(
            slug,
            NewFeedback {
                issue: None,
                kind: FeedbackKind::Doc,
                page: "/".to_string(),
                host: "localhost".to_string(),
                widget_id: "seed-d1".to_string(),
                anchor: FeedbackAnchor {
                    xpath: "/html/body".to_string(),
                    x: 0.1,
                    y: 0.1,
                },
                content: "Shorten this.".to_string(),
                author: "tester".to_string(),
            },
        )
        .unwrap();

    let archived = folio
        .set_feedback_archived(slug, feedback.id.as_str(), true)
        .unwrap();
    assert_eq!(archived.audit.archived_by, "ann@example.com");
    assert!(
        folio
            .list_feedback(slug, &FeedbackFilter::default())
            .unwrap()
            .is_empty()
    );
    let all = FeedbackFilter {
        archived: Archived::Include,
        ..FeedbackFilter::default()
    };
    assert_eq!(folio.list_feedback(slug, &all).unwrap().len(), 1);

    folio
        .set_feedback_archived(slug, feedback.id.as_str(), false)
        .unwrap();
    assert_eq!(
        folio
            .list_feedback(slug, &FeedbackFilter::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn resume_leaves_out_archived_records() {
    let (folio, project) = archiver();
    let slug = project.slug.as_str();
    let parent = ticket(&folio, &project, "Callback");
    let parent_ref = parent.slug.to_string();
    let entry = |kind: EntryKind, body: &str, outcome: Option<HandoffOutcome>| {
        folio
            .write_entry(NewEntry {
                origin: Default::default(),
                project: slug.to_string(),
                kind,
                ticket: Some(parent_ref.clone()),
                plan: None,
                title: (kind == EntryKind::Doc).then(|| body.to_string()),
                slug: None,
                body: body.to_string(),
                tags: Vec::new(),
                outcome,
                meta: BTreeMap::new(),
            })
            .unwrap()
    };
    let live_handoff = entry(EntryKind::Handoff, "live", Some(HandoffOutcome::Succeeded));
    let live_log = entry(EntryKind::Log, "live", None);
    let archived = [
        entry(EntryKind::Handoff, "old", Some(HandoffOutcome::Succeeded)),
        entry(EntryKind::Log, "old", None),
        entry(EntryKind::Doc, "old", None),
    ];
    for record in &archived {
        folio
            .set_entry_archived(slug, record.id.as_str(), true)
            .unwrap();
    }
    let plan = folio
        .create_plan(
            slug,
            NewPlan {
                title: "Rollout".to_string(),
                goal: String::new(),
                ticket: Some(parent_ref.clone()),
                status: PlanStatus::Active,
                tags: Vec::new(),
            },
        )
        .unwrap();
    folio
        .set_plan_archived(slug, plan.slug.as_str(), true)
        .unwrap();
    let child = folio
        .create_ticket(
            slug,
            NewTicket {
                title: "Child".to_string(),
                parent: Some(parent_ref.clone()),
                ..Default::default()
            },
        )
        .unwrap();
    folio
        .update_ticket(
            slug,
            child.slug.as_str(),
            TicketUpdate {
                archived: Some(true),
                ..TicketUpdate::default()
            },
        )
        .unwrap();
    let interview = folio
        .create_interview(
            slug,
            NewInterview {
                topic: "Storage".to_string(),
                issue: None,
                terms: Vec::new(),
                created_by: "tester".to_string(),
            },
        )
        .unwrap();
    folio
        .set_interview_archived(slug, interview.slug.as_str(), true)
        .unwrap();
    let feedback = folio
        .create_feedback(
            slug,
            NewFeedback {
                issue: None,
                kind: FeedbackKind::Doc,
                page: "/".to_string(),
                host: "localhost".to_string(),
                widget_id: "seed-d1".to_string(),
                anchor: FeedbackAnchor {
                    xpath: "/html/body".to_string(),
                    x: 0.1,
                    y: 0.1,
                },
                content: "Shorten this.".to_string(),
                author: "tester".to_string(),
            },
        )
        .unwrap();
    folio
        .set_feedback_archived(slug, feedback.id.as_str(), true)
        .unwrap();

    let content = DecisionContent::create(
        "Use Markdown",
        "Context",
        Vec::new(),
        vec![DecisionOption::create("md", "Markdown", Vec::new(), Vec::new()).unwrap()],
        "md",
        "Portable",
        "Why",
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let decision = folio
        .create_decision(
            slug,
            NewDecision {
                content,
                issue: None,
                interview_id: None,
                question_id: "storage".to_string(),
                supersedes: None,
                created_by: "tester".to_string(),
                slug: None,
            },
        )
        .unwrap();
    folio.accept_decision(slug, decision.number).unwrap();
    folio
        .set_decision_archived(slug, decision.number, true)
        .unwrap();

    let resume = folio.resume(slug, &parent_ref).unwrap();

    assert!(resume.decisions.is_empty());
    assert_eq!(
        resume.handoff.map(|handoff| handoff.id),
        Some(live_handoff.id)
    );
    let logs: Vec<_> = resume.logs.iter().map(|log| log.id.clone()).collect();
    assert_eq!(logs, vec![live_log.id]);
    assert!(resume.docs.is_empty());
    assert!(resume.plans.is_empty());
    assert!(resume.open_children.is_empty());
    assert!(resume.interviews.is_empty());
    assert!(resume.feedback.is_empty());
}

fn deleter() -> (Folio, Project) {
    let folio = folio().with_actor("ann@example.com");
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    folio
        .create_plan("acme-web", draft_plan("Harden", None))
        .unwrap();
    folio
        .write_entry(addressed(EntryKind::Doc, "Quirks", "Body"))
        .unwrap();
    folio
        .create_knowledge(NewKnowledge {
            slug: None,
            title: "Locked".to_string(),
            ..NewKnowledge::default()
        })
        .unwrap();
    (folio, project)
}

fn delete_all(folio: &Folio) {
    folio.delete_ticket("acme-web", "work").unwrap();
    folio.delete_plan("acme-web", "harden").unwrap();
    folio
        .delete_entry("acme-web", EntryKind::Doc, "quirks")
        .unwrap();
    folio.delete_knowledge("locked").unwrap();
}

#[test]
fn deleting_hides_records_from_reads() {
    let (folio, _) = deleter();

    delete_all(&folio);

    assert!(matches!(
        folio.get_ticket("acme-web", "work"),
        Err(DomainError::NotFound(_))
    ));
    assert!(folio.get_plan("acme-web", "harden").is_err());
    assert!(folio.get_entry("acme-web", "quirks").is_err());
    assert!(folio.get_knowledge("locked").is_err());
    let all = TicketFilter {
        include_archived: true,
        ..TicketFilter::default()
    };
    assert!(folio.list_tickets("acme-web", &all).unwrap().is_empty());
}

#[test]
fn lists_deleted_records_only_when_asked() {
    let (folio, _) = deleter();
    delete_all(&folio);

    let tickets = folio
        .list_tickets(
            "acme-web",
            &TicketFilter {
                deleted: true,
                ..TicketFilter::default()
            },
        )
        .unwrap();
    let plans = folio
        .list_plans(
            "acme-web",
            &PlanFilter {
                deleted: true,
                ..PlanFilter::default()
            },
        )
        .unwrap();
    let entries = folio
        .list_entries(
            "acme-web",
            &EntryFilter {
                deleted: true,
                ..EntryFilter::default()
            },
        )
        .unwrap();
    let notes = folio
        .list_knowledge(&KnowledgeFilter {
            deleted: true,
            ..KnowledgeFilter::default()
        })
        .unwrap();

    assert_eq!(tickets.len(), 1);
    assert_eq!(tickets[0].audit.deleted_by, "ann@example.com");
    assert_eq!(tickets[0].audit.deleted_at, Some(now()));
    assert_eq!((plans.len(), entries.len(), notes.len()), (1, 1, 1));
}

#[test]
fn restores_deleted_records() {
    let (folio, _) = deleter();
    delete_all(&folio);

    let ticket = folio.restore_ticket("acme-web", "work").unwrap();
    folio.restore_plan("acme-web", "harden").unwrap();
    folio
        .restore_entry("acme-web", EntryKind::Doc, "quirks")
        .unwrap();
    folio.restore_knowledge("locked").unwrap();

    assert!(!ticket.audit.is_deleted());
    assert_eq!(ticket.audit.deleted_by, "");
    assert!(folio.get_ticket("acme-web", "work").is_ok());
    assert!(folio.get_plan("acme-web", "harden").is_ok());
    assert!(folio.get_entry("acme-web", "quirks").is_ok());
    assert!(folio.get_knowledge("locked").is_ok());
}

#[test]
fn deleting_a_project_hides_it_until_restored() {
    let (folio, _) = deleter();

    folio.delete_project("acme-web").unwrap();

    assert!(folio.list_projects().unwrap().is_empty());
    assert!(folio.get_ticket("acme-web", "work").is_err());
    assert_eq!(folio.list_deleted_projects().unwrap().len(), 1);
    folio.restore_project("acme-web").unwrap();
    assert!(folio.get_ticket("acme-web", "work").is_ok());
}

#[test]
fn new_records_do_not_take_the_slug_of_a_deleted_one() {
    let (folio, project) = deleter();
    delete_all(&folio);

    let ticket = ticket(&folio, &project, "Work");
    let plan = folio
        .create_plan("acme-web", draft_plan("Harden", None))
        .unwrap();
    let note = folio
        .create_knowledge(NewKnowledge {
            slug: None,
            title: "Locked".to_string(),
            ..NewKnowledge::default()
        })
        .unwrap();

    assert_eq!(ticket.slug.as_str(), "work-2");
    assert_eq!(plan.slug.as_str(), "harden-2");
    assert_eq!(note.slug.as_str(), "locked-2");
}

#[test]
fn purges_every_deleted_record_and_a_deleted_project() {
    let (folio, _) = deleter();
    delete_all(&folio);
    folio.create_project("Other", "").unwrap();
    folio.delete_project("other").unwrap();

    let purged = folio.purge(&PurgeFilter::default()).unwrap();

    assert_eq!(purged.projects, 1);
    assert_eq!(purged.tickets.len(), 1);
    assert_eq!((purged.plans, purged.entries, purged.knowledge), (1, 1, 1));
    assert!(folio.restore_ticket("acme-web", "work").is_err());
    assert!(folio.list_deleted_projects().unwrap().is_empty());
}

#[test]
fn purge_keeps_records_deleted_after_the_cutoff_or_outside_the_project() {
    let (folio, _) = deleter();
    delete_all(&folio);

    let early = folio
        .purge(&PurgeFilter {
            deleted_before: Some(now() - chrono::Duration::days(1)),
            ..PurgeFilter::default()
        })
        .unwrap();
    folio.create_project("Other", "").unwrap();
    let elsewhere = folio
        .purge(&PurgeFilter {
            project: Some("other".to_string()),
            ..PurgeFilter::default()
        })
        .unwrap();

    assert_eq!(early, Default::default());
    assert_eq!(elsewhere, Default::default());
    assert!(folio.restore_ticket("acme-web", "work").is_ok());
}

#[test]
fn backfills_ticket_times_from_history() {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone()).with_actor("ann@example.com");
    let project = project(&folio);
    let slug = project.slug.as_str();
    let work = ticket(&folio, &project, "Work");
    folio
        .set_ticket_status(slug, "work", Status::InProgress)
        .unwrap();
    folio.set_ticket_status(slug, "work", Status::Done).unwrap();
    let mut old = TicketStore::get(memory.as_ref(), &work.id).unwrap();
    old.started_at = None;
    old.closed_at = None;
    old.audit.updated_by = "legacy".to_string();
    TicketStore::put(memory.as_ref(), &old).unwrap();

    let preview = folio.backfill_audit(false).unwrap();
    let untouched = TicketStore::get(memory.as_ref(), &work.id).unwrap();
    let written = folio.backfill_audit(true).unwrap();
    let again = folio.backfill_audit(true).unwrap();

    assert_eq!((preview, written, again), (1, 1, 0));
    assert_eq!(untouched.closed_at, None);
    let filled = TicketStore::get(memory.as_ref(), &work.id).unwrap();
    assert_eq!(filled.started_at, Some(now()));
    assert_eq!(filled.closed_at, Some(now()));
    assert_eq!(filled.audit.updated_by, "legacy");
    assert_eq!(filled.updated_at, old.updated_at);
}

#[test]
fn picks_the_latest_verify_run_of_each_ticket() {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    let verified = ticket(&folio, &project, "Verified");
    let unverified = ticket(&folio, &project, "Unverified");
    let log = |ticket: &Ticket, run: Option<&str>, hour: i64| {
        let meta = run.map_or_else(BTreeMap::new, |run| {
            [
                ("source", "folio-verify"),
                ("run_id", run),
                ("passed", "3"),
                ("failed", "0"),
            ]
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .into()
        });
        let entry = folio
            .write_entry(NewEntry {
                origin: Default::default(),
                project: project.slug.to_string(),
                kind: EntryKind::Log,
                ticket: Some(ticket.slug.to_string()),
                plan: None,
                title: None,
                slug: None,
                body: "run".to_string(),
                tags: Vec::new(),
                outcome: None,
                meta,
            })
            .unwrap();
        let mut entries = memory.entries.lock().unwrap();
        let stored = entries.iter_mut().find(|item| item.id == entry.id).unwrap();
        stored.created_at = now() + chrono::Duration::hours(hour);
        entry
    };
    log(&verified, Some("newest"), 2);
    log(&verified, Some("older"), 1);
    log(&verified, None, 3);
    let archived = log(&verified, Some("archived"), 4);
    folio
        .set_entry_archived(project.slug.as_str(), archived.id.as_str(), true)
        .unwrap();
    log(&unverified, None, 1);

    let runs = folio.latest_verify_runs(project.slug.as_str()).unwrap();

    assert_eq!(runs.len(), 1);
    assert_eq!(runs[&verified.id].id, "newest");
}

fn attached_session(memory: &Memory, project: &Project, ticket: &Ticket) -> Session {
    let mut session = Session::create(
        Id::new("session-1"),
        project.id.clone(),
        "claude-code",
        "abc",
        "Callback",
        "/tmp/acme",
        "main",
        "",
        "model",
        now(),
        SessionStatus::Ended,
        BTreeMap::new(),
    )
    .unwrap();
    session.attach(ticket.id.clone(), now());
    SessionStore::put(memory, &session).unwrap();
    session
}

fn session_entry(folio: &Folio, ticket: &Ticket, kind: EntryKind, meta: &[(&str, &str)]) -> Entry {
    folio
        .write_entry(NewEntry {
            origin: Default::default(),
            project: "acme-web".to_string(),
            kind,
            ticket: Some(ticket.slug.to_string()),
            plan: None,
            title: None,
            slug: None,
            body: "Written by hand".to_string(),
            tags: Vec::new(),
            outcome: (kind == EntryKind::Handoff).then_some(HandoffOutcome::Succeeded),
            meta: meta
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
        })
        .unwrap()
}

fn summary_keeps(kind: EntryKind, meta: &[(&str, &str)]) {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "Callback");
    let session = attached_session(&memory, &project, &ticket);
    let written = session_entry(&folio, &ticket, kind, meta);
    let outcome = written.outcome();

    let summary = folio
        .summarize_session(&project, session.id.as_str(), kind, outcome)
        .unwrap();
    let repeated = folio
        .summarize_session(&project, session.id.as_str(), kind, outcome)
        .unwrap();

    assert_ne!(summary.id, written.id);
    assert_eq!(repeated.id, summary.id);
    assert_eq!(repeated.outcome(), outcome);
    assert_eq!(
        EntryStore::get(memory.as_ref(), &written.id).unwrap(),
        written
    );
    let entries = folio
        .entries_for_ticket(project.slug.as_str(), ticket.slug.as_str(), kind)
        .unwrap();
    assert_eq!(entries.len(), 2);
}

#[test]
fn a_session_summary_keeps_a_hand_written_log() {
    summary_keeps(
        EntryKind::Log,
        &[
            ("source", "cli"),
            ("agent", "claude-code"),
            ("session", "abc"),
        ],
    );
}

#[test]
fn a_session_summary_keeps_a_hand_written_handoff() {
    summary_keeps(
        EntryKind::Handoff,
        &[
            ("source", "cli"),
            ("agent", "claude-code"),
            ("session", "abc"),
        ],
    );
}

#[test]
fn a_session_summary_keeps_a_capture_draft_that_was_edited() {
    summary_keeps(
        EntryKind::Log,
        &[
            ("source", "capture"),
            ("agent", "claude-code"),
            ("session", "abc"),
        ],
    );
}

#[test]
fn a_session_summary_keeps_the_draft_of_another_agent() {
    summary_keeps(
        EntryKind::Log,
        &[
            ("source", "capture"),
            ("agent", "codex"),
            ("session", "abc"),
            ("draft", "true"),
        ],
    );
}

#[test]
fn a_replaced_entry_is_not_stored_when_it_is_invalid() {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "Callback");
    let written = session_entry(&folio, &ticket, EntryKind::Handoff, &[]);
    let replace = |body: &str, meta: BTreeMap<String, String>| {
        folio.replace_entry(
            project.slug.as_str(),
            written.id.as_str(),
            body.to_string(),
            meta,
        )
    };

    let without_outcome = replace("New text", BTreeMap::new());
    let without_body = replace("  ", written.meta.clone());

    assert_eq!(
        without_outcome.unwrap_err(),
        DomainError::Required { field: "outcome" }
    );
    assert_eq!(
        without_body.unwrap_err(),
        DomainError::Required { field: "body" }
    );
    assert_eq!(
        EntryStore::get(memory.as_ref(), &written.id).unwrap(),
        written
    );
}

fn gated(folio: &Folio) {
    folio
        .update_project(
            "acme-web",
            ProjectUpdate {
                require_verify: Some(true),
                ..ProjectUpdate::default()
            },
        )
        .unwrap();
}

#[test]
fn an_interview_closes_its_ticket_without_a_verify_run_and_the_history_says_so() {
    let folio = interview_on_a_ticket();
    gated(&folio);
    choose(&folio, "q1", "md");
    folio.skip_question("acme-web", "storage", "q2").unwrap();

    let finished = folio
        .finish_interview("acme-web", "storage", "Markdown", "# Design", "tester")
        .unwrap();

    assert_eq!(finished.ticket.status, Status::Done);
    let events = folio.ticket_events("acme-web", "work").unwrap();
    let closed = events.last().unwrap();
    assert_eq!(closed.to, "done");
    assert_eq!(
        closed.meta.get("interview").map(String::as_str),
        Some("storage")
    );
}

#[test]
fn a_forced_answer_is_one_event_with_its_reason() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    gated(&folio);

    folio
        .force_resolve_ticket("acme-web", "work", "Shipped", None, "docs only")
        .unwrap();

    let events = folio.ticket_events("acme-web", "work").unwrap();
    let closing: Vec<_> = events.iter().filter(|event| event.to == "done").collect();
    assert_eq!(closing.len(), 1);
    assert_eq!(closing[0].meta["forced"], "docs only");
}

#[test]
fn a_purge_detaches_the_sessions_of_a_purged_ticket() {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "Work");
    let session = attached_session(&memory, &project, &ticket);
    folio.delete_ticket("acme-web", "work").unwrap();

    let purged = folio.purge(&PurgeFilter::default()).unwrap();

    assert_eq!(purged.detached, 1);
    let kept = folio.session(&project, session.id.as_str()).unwrap();
    assert_eq!(kept.ticket_id, None);
}

#[test]
fn finds_a_captured_session_and_its_blob() {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    let ticket = ticket(&folio, &project, "Work");
    let session = attached_session(&memory, &project, &ticket);
    memory.put_blob(&session, "b1", b"text").unwrap();

    let found = folio
        .captured_session(&project, "claude-code", "abc")
        .unwrap()
        .unwrap();

    assert_eq!(found.id, session.id);
    assert_eq!(folio.session_blob(&found, "b1").unwrap(), b"text");
    assert_eq!(
        folio.captured_session(&project, "codex", "abc").unwrap(),
        None
    );
}

struct NoFiles;

impl ConsentPort for NoFiles {
    fn announce(&self, _notice: &ConsentNotice) -> DomainResult<Consent> {
        Ok(Consent::Shown)
    }
}

impl RawArchive for NoFiles {
    fn write(&self, _agent: &str, _session: &str, _raw: &[u8]) -> DomainResult<()> {
        Ok(())
    }

    fn remove(&self, _agent: &str, _session: &str) -> DomainResult<()> {
        Ok(())
    }
}

impl WorkTree for NoFiles {
    fn state(&self, _directory: &str) -> Option<WorkTreeState> {
        None
    }
}

impl IgnoredFiles for NoFiles {
    fn is_ignored(&self, _directory: &str, _path: &str) -> bool {
        false
    }
}

impl CaptureSource for NoFiles {
    fn name(&self) -> &'static str {
        "claude-code"
    }

    fn default_roots(&self) -> DomainResult<Vec<std::path::PathBuf>> {
        Ok(Vec::new())
    }

    fn discover(&self, _roots: &[std::path::PathBuf]) -> DomainResult<Vec<SessionRef>> {
        Ok(Vec::new())
    }

    fn parse(&self, session: &SessionRef, _options: ParseOptions) -> DomainResult<ParsedSession> {
        Ok(ParsedSession {
            source_session_id: session.source_session_id.clone(),
            agent: "claude-code",
            title: "Callback".to_string(),
            cwd: String::new(),
            git_branch: String::new(),
            git_base: String::new(),
            model: String::new(),
            started_at: None,
            ended_at: None,
            events: Vec::new(),
            blobs: Vec::new(),
            meta: BTreeMap::new(),
            raw: Vec::new(),
        })
    }
}

fn changed(seconds_ago: Option<i64>) -> SessionRef {
    SessionRef {
        path: "/nowhere/abc.jsonl".into(),
        source_session_id: "abc".to_string(),
        modified_at: seconds_ago.map(|seconds| now() - Duration::seconds(seconds)),
    }
}

fn capture(folio: &Folio, project: &Project, references: &[SessionRef], trigger: Trigger) {
    let service = CaptureService {
        folio,
        raw: &NoFiles,
        consent: &NoFiles,
        work_tree: &NoFiles,
        ignored: &NoFiles,
    };
    service
        .import(&ImportRequest {
            project: &project.id,
            source: &NoFiles,
            origin: std::path::Path::new("/nowhere"),
            references,
            ticket: None,
            with_thinking: false,
            trigger,
        })
        .unwrap();
}

#[test]
fn a_session_is_live_when_its_transcript_changed_in_the_last_minute() {
    for (seconds_ago, status) in [
        (Some(0), SessionStatus::Live),
        (Some(59), SessionStatus::Live),
        (Some(60), SessionStatus::Ended),
        (Some(-1), SessionStatus::Ended),
        (None, SessionStatus::Ended),
    ] {
        let folio = folio();
        let project = project(&folio);

        let trigger = Trigger::Import { dry_run: false };
        capture(&folio, &project, &[changed(seconds_ago)], trigger);

        let session = folio.session(&project, "abc").unwrap();
        assert_eq!(session.status, status, "{seconds_ago:?}");
        assert_eq!(session.started_at, now());
    }
}

#[test]
fn a_watch_ends_a_session_when_its_transcript_is_quiet() {
    let folio = folio();
    let project = project(&folio);
    let trigger = Trigger::Import { dry_run: false };
    capture(&folio, &project, &[changed(Some(5))], trigger);
    let watch = |seconds_ago: i64| {
        let watched = [changed(Some(seconds_ago))];
        let trigger = Trigger::Watch {
            interval: Duration::seconds(1),
            watched: &watched,
        };
        capture(&folio, &project, &[], trigger);
        folio.session(&project, "abc").unwrap()
    };

    assert_eq!(watch(59).status, SessionStatus::Live);
    let quiet = watch(90);

    assert_eq!(quiet.status, SessionStatus::Ended);
    assert_eq!(quiet.ended_at, Some(now() - Duration::seconds(90)));
}

fn names_no_command(error: DomainError) {
    let text = error.to_string();
    for detail in ["--", "`folio", "folio-verify"] {
        assert!(!text.contains(detail), "{text}");
    }
}

#[test]
fn an_error_states_the_problem_without_a_command() {
    let folio = folio();
    let project = project(&folio);
    folio.create_project("Other", "").unwrap();
    for name in ["acme-web", "other"] {
        folio.create_ticket(name, titled("Work")).unwrap();
    }
    folio
        .write_entry(linked(EntryKind::Doc, Some("Work"), None, None))
        .unwrap();
    gated(&folio);

    names_no_command(
        folio
            .set_ticket_status("acme-web", "work", Status::Done)
            .unwrap_err(),
    );
    names_no_command(
        folio
            .create_ticket(
                "acme-web",
                NewTicket {
                    status: Some(Status::Done),
                    ..titled("Shipped")
                },
            )
            .unwrap_err(),
    );
    names_no_command(folio.locate(None, Target::Ticket, "work").unwrap_err());
    names_no_command(folio.pin(project.slug.as_str(), "work", None).unwrap_err());
}

const COVERED: &str = "types=pass,lint=pass,test=pass,ui=not_configured,security=not_configured";

fn closes_after(runs: &[(&str, &str, &str)]) -> DomainResult<Ticket> {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    let work = ticket(&folio, &project, "Work");
    gated(&folio);
    for (minute, (passed, failed, checks)) in (0..).zip(runs) {
        let mut meta = vec![
            ("source", "folio-verify"),
            ("run_id", "run"),
            ("passed", *passed),
            ("failed", *failed),
        ];
        if !checks.is_empty() {
            meta.push(("checks", *checks));
        }
        let entry = session_entry(&folio, &work, EntryKind::Log, &meta);
        let mut entries = memory.entries.lock().unwrap();
        let stored = entries.iter_mut().find(|item| item.id == entry.id).unwrap();
        stored.created_at = now() + Duration::minutes(minute);
    }
    folio.set_ticket_status("acme-web", "work", Status::Done)
}

#[test]
fn a_passing_run_of_one_check_does_not_hide_a_failed_run_of_another() {
    assert!(closes_after(&[("0", "1", "test=fail"), ("1", "0", "lint=pass")]).is_err());
    assert!(
        closes_after(&[
            ("2", "1", "types=pass,lint=pass,test=fail"),
            ("1", "0", "lint=pass")
        ])
        .is_err()
    );
    assert!(closes_after(&[("3", "0", COVERED), ("0", "1", "test=fail")]).is_err());
}

#[test]
fn a_full_passing_run_opens_the_gate() {
    assert!(closes_after(&[("3", "0", COVERED)]).is_ok());
    assert!(closes_after(&[("0", "1", "test=fail"), ("3", "0", COVERED)]).is_ok());
    assert!(closes_after(&[("3", "0", "")]).is_ok());
}

#[test]
fn passing_runs_open_the_gate_only_when_they_cover_every_check() {
    let lint = ("1", "0", "lint=pass");
    let types = ("1", "0", "types=pass");
    let rest = ("1", "0", "test=pass,ui=not_configured,security=skipped");

    assert!(closes_after(&[lint, types, rest]).is_ok());
    let refused = closes_after(&[lint, rest]).unwrap_err().to_string();
    assert!(refused.contains("types"), "{refused}");
    assert!(closes_after(&[("0", "0", "types=not_configured,lint=not_configured,test=not_configured,ui=not_configured,security=not_configured")]).is_err());
}

#[test]
fn a_failed_run_that_names_no_check_needs_every_check_again() {
    assert!(closes_after(&[("2", "1", ""), ("1", "0", "test=pass")]).is_err());
    assert!(closes_after(&[("2", "1", ""), ("3", "0", COVERED)]).is_ok());
}

fn handoff_on(folio: &Folio, ticket: &str, branch: &str) {
    folio
        .write_entry(NewEntry {
            origin: EntryOrigin {
                branch: branch.to_string(),
                ..Default::default()
            },
            ..linked(EntryKind::Handoff, None, Some(ticket), None)
        })
        .unwrap();
}

#[test]
fn drift_flags_tickets_in_progress_with_a_handoff_from_another_branch() {
    let folio = folio();
    project(&folio);
    for (title, status, branch) in [
        ("Elsewhere", Status::InProgress, Some("feat/nav")),
        ("Here", Status::InProgress, Some("main")),
        ("No branch", Status::InProgress, Some("")),
        ("No handoff", Status::InProgress, None),
        ("Not started", Status::Open, Some("feat/nav")),
    ] {
        let ticket = folio
            .create_ticket(
                "acme-web",
                NewTicket {
                    status: Some(status),
                    ..titled(title)
                },
            )
            .unwrap();
        if let Some(branch) = branch {
            handoff_on(&folio, ticket.slug.as_str(), branch);
        }
    }

    let flags = folio.drift_flags("acme-web", "main").unwrap();

    assert_eq!(flags.len(), 1);
    assert_eq!(flags[0].kind, FlagKind::Drift);
    assert_eq!(flags[0].slug, "elsewhere");
    assert_eq!(
        flags[0].reason,
        "handoff was written on feat/nav, this checkout is on main"
    );
}

fn claimed(claim: &str, state: &str) -> Finding {
    Finding {
        claim: claim.to_string(),
        state: Some(state.to_string()),
        ..Default::default()
    }
}

fn import(folio: &Folio, findings: Vec<Finding>, include_closed: bool) -> Vec<String> {
    folio
        .import_review(
            "acme-web",
            "work",
            ReviewImport {
                review: None,
                findings,
                include_closed,
            },
        )
        .unwrap()
        .into_iter()
        .map(|ticket| ticket.title)
        .collect()
}

#[test]
fn a_review_finding_becomes_a_child_ticket() {
    let folio = folio();
    let project = project(&folio);
    let parent = ticket(&folio, &project, "Work");

    let created = folio
        .import_review(
            "acme-web",
            "work",
            ReviewImport {
                review: Some("rv1".to_string()),
                findings: vec![Finding {
                    id: "f1".to_string(),
                    state: None,
                    severity: Some("high".to_string()),
                    claim: "State is not checked".to_string(),
                    category: "bug".to_string(),
                    location: "src/callback.rs:10".to_string(),
                    author: String::new(),
                    stances: vec![("agent_b".to_string(), "confirmed".to_string())],
                }],
                include_closed: false,
            },
        )
        .unwrap();

    assert_eq!(created.len(), 1);
    let child = &created[0];
    assert_eq!(child.title, "State is not checked");
    assert_eq!(child.parent_id, Some(parent.id));
    assert_eq!(child.priority, Priority::High);
    assert_eq!(child.tags, ["review", "review:rv1", "finding:f1"]);
    assert_eq!(child.note, "Imported from folio-review");
    assert_eq!(
        child.body,
        "## Review finding\n- review: rv1\n- finding: f1\n- state: open\n- severity: high\n\
         - category: bug\n- location: src/callback.rs:10\n- stances:\n  - agent_b: confirmed"
    );
}

#[test]
fn a_review_import_leaves_out_closed_and_empty_findings() {
    let findings = || {
        vec![
            claimed("Open", "open"),
            claimed("Fixed", "fixed"),
            claimed("Dismissed", "dismissed"),
            claimed("Obsolete", "obsolete"),
            claimed("  ", "open"),
        ]
    };
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");

    assert_eq!(import(&folio, findings(), false), ["Open"]);
    assert_eq!(
        import(&folio, findings(), true),
        ["Fixed", "Dismissed", "Obsolete"]
    );
}

#[test]
fn a_review_import_does_not_repeat_a_finding() {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    let cut_at_a_space = format!("{} and more", "x".repeat(199));
    let findings = || {
        vec![
            claimed("Plain", "open"),
            claimed(" Padded ", "open"),
            claimed(&cut_at_a_space, "open"),
        ]
    };

    assert_eq!(import(&folio, findings(), false).len(), 3);
    assert_eq!(import(&folio, findings(), false), Vec::<String>::new());
}

struct History {
    commits: Vec<&'static str>,
    contained: bool,
}

impl CommitHistory for History {
    fn has_commit(&self, _commit: &str) -> bool {
        self.contained
    }

    fn head_contains(&self, _commit: &str) -> bool {
        self.contained
    }

    fn commits_since(&self, base: &str) -> Vec<String> {
        self.commits
            .iter()
            .map(|commit| format!("{commit} since {base}"))
            .collect()
    }

    fn changes_since(&self, _base: &str) -> Vec<FileChange> {
        [("small.rs", 1), ("large.rs", 9)]
            .map(|(path, lines)| FileChange {
                path: path.to_string(),
                lines,
            })
            .to_vec()
    }
}

const LINEAR: History = History {
    commits: vec![],
    contained: true,
};

fn from_session(session: &str, mode: HandoffMode, uncommitted: &[&str]) -> HandoffRequest {
    let mut provenance = Provenance::new(EntrySource::Cli);
    provenance.set_session(session);
    HandoffRequest {
        project: "acme-web".to_string(),
        ticket: "work".to_string(),
        mode,
        outcome: HandoffOutcome::Succeeded,
        allow_dirty: false,
        checkout: Some(Checkout {
            branch: Some("feat/nav".to_string()),
            head: "0123456789".to_string(),
            uncommitted: uncommitted.iter().map(|path| path.to_string()).collect(),
        }),
        last_message: None,
        provenance,
    }
}

fn note(text: &str) -> HandoffMode {
    HandoffMode::Note(text.to_string())
}

fn written(result: DomainResult<HandedOff>) -> Entry {
    match result.unwrap() {
        HandedOff::Written(entry) => *entry,
        other => panic!("{other:?}"),
    }
}

fn working_folio() -> Folio {
    let folio = folio();
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    folio
}

fn all_handoffs(folio: &Folio) -> Vec<Entry> {
    folio
        .entries_for_ticket("acme-web", "work", EntryKind::Handoff)
        .unwrap()
}

const DRAFT: HandoffMode = HandoffMode::Draft {
    keep_written: false,
};
const HOOK_DRAFT: HandoffMode = HandoffMode::Draft { keep_written: true };

#[test]
fn a_handoff_records_the_checkout_and_the_pull_request() {
    let folio = working_folio();

    let entry = written(folio.hand_off(
        from_session("s1", note("Half done"), &[]),
        &LINEAR,
        || Some("https://example.com/pr/1".to_string()),
    ));

    assert_eq!(entry.body, "Half done");
    assert_eq!(entry.branch, "feat/nav");
    assert_eq!(entry.pr, "https://example.com/pr/1");
    assert_eq!(entry.commit(), Some("0123456789"));
    assert_eq!(entry.outcome(), Some(HandoffOutcome::Succeeded));
    assert!(!entry.is_draft());
}

#[test]
fn a_finished_handoff_refuses_uncommitted_changes() {
    let folio = working_folio();
    let refused = Err(DomainError::UncommittedChanges {
        paths: "a.rs, b.rs".to_string(),
    });

    for mode in [note("Half done"), HandoffMode::Finished] {
        let request = from_session("s1", mode, &["a.rs", "b.rs"]);
        let result = folio.hand_off(request, &LINEAR, || None);
        assert_eq!(result.map(|_| ()), refused);
    }
    assert!(all_handoffs(&folio).is_empty());

    let request = HandoffRequest {
        allow_dirty: true,
        ..from_session("s1", note("Half done"), &["a.rs", "b.rs"])
    };
    let entry = written(folio.hand_off(request, &LINEAR, || None));
    assert_eq!(entry.meta["uncommitted"], "a.rs, b.rs");
    assert!(!entry.meta.contains_key("dirty"));
}

#[test]
fn a_session_keeps_one_draft_until_it_finishes() {
    let folio = working_folio();
    let hand_off = |session: &str, mode: HandoffMode, uncommitted: &[&str]| {
        written(folio.hand_off(from_session(session, mode, uncommitted), &LINEAR, || None))
    };

    let first = hand_off("s1", DRAFT, &["a.rs"]);
    let second = hand_off("s1", DRAFT, &[]);
    let other = hand_off("s2", DRAFT, &[]);

    assert!(first.is_draft());
    assert_eq!(first.meta["dirty"], "true");
    assert_eq!(second.id, first.id);
    assert!(!second.meta.contains_key("dirty"));
    assert_ne!(other.id, first.id);

    let finished = hand_off("s1", HandoffMode::Finished, &[]);
    assert_eq!(finished.id, first.id);
    assert!(!finished.is_draft());
    assert_eq!(all_handoffs(&folio).len(), 2);
}

#[test]
fn a_note_does_not_replace_the_draft_of_its_session() {
    let folio = working_folio();
    let hand_off = |mode: HandoffMode| {
        written(folio.hand_off(from_session("s1", mode, &[]), &LINEAR, || None))
    };

    let draft = hand_off(DRAFT);
    let finished = hand_off(note("Done"));

    assert_ne!(draft.id, finished.id);
    assert_eq!(all_handoffs(&folio).len(), 2);
}

#[test]
fn a_hook_leaves_the_handoff_that_its_session_wrote() {
    let folio = working_folio();
    let hand_off = |session: &str, mode: HandoffMode| {
        folio
            .hand_off(from_session(session, mode, &[]), &LINEAR, || None)
            .unwrap()
    };
    hand_off("s1", note("Done"));

    assert!(matches!(hand_off("s1", HOOK_DRAFT), HandedOff::Kept));
    assert_eq!(all_handoffs(&folio).len(), 1);
    assert!(matches!(hand_off("s2", HOOK_DRAFT), HandedOff::Written(_)));
}

#[test]
fn a_preview_shows_the_evidence_and_writes_nothing() {
    let folio = working_folio();
    folio
        .create_ticket(
            "acme-web",
            NewTicket {
                parent: Some("work".to_string()),
                ..titled("Store state")
            },
        )
        .unwrap();
    let before = HandoffRequest {
        checkout: Some(Checkout {
            branch: Some("main".to_string()),
            head: "fedcba9876".to_string(),
            uncommitted: Vec::new(),
        }),
        ..from_session("s1", note("## Next\n- add a retry test"), &[])
    };
    written(folio.hand_off(before, &LINEAR, || None));
    let preview = |history: History| {
        let request = HandoffRequest {
            last_message: Some("The retry fails".to_string()),
            ..from_session("s2", HandoffMode::Preview, &["a.rs"])
        };
        match folio
            .hand_off(request, &history, || {
                panic!("a preview asks for no pull request")
            })
            .unwrap()
        {
            HandedOff::Preview(body) => body,
            other => panic!("{other:?}"),
        }
    };

    let known = preview(History {
        commits: vec!["abc retry"],
        contained: true,
    });
    assert_eq!(
        known,
        "## State\n\
         - branch: feat/nav @ 0123456\n\
         - commit: abc retry since fedcba9876\n\
         - changed: large.rs (9 lines)\n\
         - changed: small.rs (1 lines)\n\
         - last message: The retry fails\n\
         \n## Next\n\
         - store-state: Store state\n\
         - add a retry test\n\
         \n## Traps\n\
         - uncommitted: a.rs\n\
         - drift: the last handoff was on main, this checkout is on feat/nav\n"
    );
    let rewritten = preview(History {
        commits: vec!["abc retry"],
        contained: false,
    });
    assert!(!rewritten.contains("abc retry"), "{rewritten}");
    assert!(
        rewritten.contains("drift: HEAD does not contain fedcba9 from the last handoff"),
        "{rewritten}"
    );
    assert_eq!(all_handoffs(&folio).len(), 1);
}

fn checkpoint(folio: &Folio, session: &str, uncommitted: &[&str]) -> Option<Entry> {
    let mut provenance = Provenance::new(EntrySource::Cli);
    provenance.set_session(session);
    let checkout = Checkout {
        branch: Some("feat/nav".to_string()),
        head: "0123456789".to_string(),
        uncommitted: uncommitted.iter().map(|path| path.to_string()).collect(),
    };
    folio
        .write_checkpoint("acme-web", "work", Some(checkout), provenance, &LINEAR)
        .unwrap()
}

#[test]
fn a_checkpoint_records_the_open_questions_and_the_files() {
    let folio = working_folio();
    folio
        .create_interview(
            "acme-web",
            NewInterview {
                topic: "Retry rules".to_string(),
                issue: Some("work".to_string()),
                terms: Vec::new(),
                created_by: "tester".to_string(),
            },
        )
        .unwrap();
    for title in ["How many retries?", "How long?"] {
        folio
            .add_question(
                "acme-web",
                "retry-rules",
                NewQuestion {
                    title: title.to_string(),
                    body: String::new(),
                    options: Vec::new(),
                    deps: Vec::new(),
                    round: None,
                },
            )
            .unwrap();
    }
    folio
        .skip_question("acme-web", "retry-rules", "q2")
        .unwrap();

    let log = checkpoint(&folio, "s1", &["retry.rs"]).unwrap();

    assert_eq!(log.kind, EntryKind::Log);
    assert_eq!(log.branch, "feat/nav");
    assert_eq!(log.commit(), Some("0123456789"));
    assert!(log.comes_from(EntrySource::Hook, "s1"));
    assert_eq!(
        log.body,
        "Checkpoint before compaction: feat/nav @ 0123456\n\
         \n## Last verified change\n\
         - no verify run recorded\n\
         \n## Open questions\n\
         - retry-rules q1: How many retries?\n\
         \n## Files touched\n\
         - changed: large.rs (9 lines)\n\
         - changed: small.rs (1 lines)\n\
         - uncommitted: retry.rs"
    );
}

#[test]
fn a_checkpoint_is_not_repeated_until_something_changes() {
    let folio = working_folio();

    assert!(checkpoint(&folio, "s1", &[]).is_some());
    assert!(checkpoint(&folio, "s1", &[]).is_none());
    assert!(checkpoint(&folio, "s2", &[]).is_some());
    assert!(checkpoint(&folio, "s1", &["retry.rs"]).is_some());
}

#[test]
fn a_check_log_is_kept_without_its_secrets_and_only_on_a_log() {
    let memory = Arc::new(Memory::new());
    let folio = folio_on(memory.clone());
    let project = project(&folio);
    ticket(&folio, &project, "Work");
    let write = |kind, title: Option<&str>| {
        folio
            .write_entry(NewEntry {
                origin: EntryOrigin::default(),
                project: "acme-web".to_string(),
                kind,
                ticket: Some("work".to_string()),
                plan: None,
                title: title.map(str::to_string),
                slug: None,
                body: "Run".to_string(),
                tags: Vec::new(),
                outcome: None,
                meta: BTreeMap::new(),
            })
            .unwrap()
    };
    let log = write(EntryKind::Log, None);
    let doc = write(EntryKind::Doc, Some("Doc"));

    let kept = folio
        .keep_check_log(
            "acme-web",
            log.id.as_str(),
            "apps/cli:test",
            "one\nDB_PASSWORD=correcthorse",
        )
        .unwrap();

    assert_eq!((kept.cut, kept.redacted), (false, 1));
    assert_eq!(
        memory.check_logs.lock().unwrap()[&(log.id.clone(), "apps/cli:test".to_string())],
        "one\nDB_PASSWORD=[redacted]"
    );
    assert!(
        folio
            .keep_check_log("acme-web", doc.id.as_str(), "test", "x")
            .is_err()
    );
    assert_eq!(
        folio
            .keep_check_log("acme-web", log.id.as_str(), " ", "x")
            .unwrap_err(),
        DomainError::Required { field: "check" }
    );
}
