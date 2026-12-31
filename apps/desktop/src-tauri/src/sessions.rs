use chrono::{DateTime, Utc};
use folio_application::Folio;
use folio_application::ports::{SessionEventStore, SessionStore};
use folio_domain::{DomainError, DomainResult, Entry, EntryKind, Project, Session, SessionEvent};
use serde::Serialize;

#[derive(Serialize)]
pub struct SessionDto {
    pub id: String,
    pub source_session_id: String,
    pub agent: String,
    pub title: String,
    pub ticket: Option<String>,
    pub git_branch: String,
    pub model: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: &'static str,
    pub event_count: u32,
    pub capture: &'static str,
}

#[derive(Serialize)]
pub struct SessionEventDto {
    pub seq: u32,
    pub kind: &'static str,
    pub actor: &'static str,
    pub at: DateTime<Utc>,
    pub payload: serde_json::Value,
    pub sidechain: bool,
}

impl From<&SessionEvent> for SessionEventDto {
    fn from(event: &SessionEvent) -> Self {
        Self {
            seq: event.seq,
            kind: event.kind.as_str(),
            actor: event.actor.as_str(),
            at: event.at,
            payload: serde_json::from_str(&event.payload).unwrap_or_default(),
            sidechain: event.sidechain,
        }
    }
}

#[derive(Serialize)]
pub struct SessionDetailDto {
    pub session: SessionDto,
    pub events: Vec<SessionEventDto>,
}

fn view(folio: &Folio, project: &Project, session: &Session) -> SessionDto {
    let ticket = session.ticket_id.as_ref().and_then(|id| {
        folio
            .ticket_ref(project, id.as_str())
            .ok()
            .map(|ticket| ticket.slug.to_string())
    });
    SessionDto {
        id: session.id.to_string(),
        source_session_id: session.source_session_id.clone(),
        agent: session.agent.clone(),
        title: session.title.clone(),
        ticket,
        git_branch: session.git_branch.clone(),
        model: session.model.clone(),
        started_at: session.started_at,
        ended_at: session.ended_at,
        status: session.status.as_str(),
        event_count: session.event_count,
        capture: session.capture_level(),
    }
}

fn find(store: &dyn SessionStore, project: &Project, reference: &str) -> DomainResult<Session> {
    store
        .list(&project.id)?
        .into_iter()
        .find(|session| session.source_session_id == reference || session.id.as_str() == reference)
        .ok_or_else(|| DomainError::NotFound(format!("session {reference}")))
}

pub fn list_sessions(
    folio: &Folio,
    store: &dyn SessionStore,
    project: &str,
) -> DomainResult<Vec<SessionDto>> {
    let project = folio.project_ref(project)?;
    let mut sessions = store.list(&project.id)?;
    sessions.sort_by_key(|session| std::cmp::Reverse(session.started_at));
    Ok(sessions
        .iter()
        .map(|session| view(folio, &project, session))
        .collect())
}

pub fn show_session<S: SessionStore + SessionEventStore>(
    folio: &Folio,
    store: &S,
    project: &str,
    reference: &str,
) -> DomainResult<SessionDetailDto> {
    let project = folio.project_ref(project)?;
    let session = find(store, &project, reference)?;
    let events = SessionEventStore::list(store, &session)?;
    Ok(SessionDetailDto {
        session: view(folio, &project, &session),
        events: events.iter().map(SessionEventDto::from).collect(),
    })
}

pub fn attach_session(
    folio: &Folio,
    store: &dyn SessionStore,
    project: &str,
    reference: &str,
    ticket: &str,
) -> DomainResult<SessionDto> {
    let project = folio.project_ref(project)?;
    let mut session = find(store, &project, reference)?;
    let ticket = folio.ticket_ref(&project, ticket)?;
    session.attach(ticket.id, Utc::now());
    store.put(&session)?;
    Ok(view(folio, &project, &session))
}

pub fn summarize_session<S: SessionStore + SessionEventStore>(
    folio: &Folio,
    store: &S,
    project: &str,
    reference: &str,
) -> DomainResult<Entry> {
    let project = folio.project_ref(project)?;
    let session = find(store, &project, reference)?;
    let ticket = session.ticket_id.as_ref().ok_or(DomainError::Invalid {
        field: "session ticket",
        reason: "attach the session to a ticket first".to_string(),
    })?;
    let ticket = folio.ticket_ref(&project, ticket.as_str())?;
    let events = SessionEventStore::list(store, &session)?;
    folio.record_session_summary(&project, &ticket, &session, &events, EntryKind::Log, None)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use chrono::{TimeZone, Utc};
    use folio_adapter_markdown::MarkdownStore;
    use folio_application::input::NewTicket;
    use folio_application::ports::{SessionEventStore, SessionStore};
    use folio_domain::{
        DomainError, EntryKind, Id, Session, SessionActor, SessionEvent, SessionEventKind,
        SessionStatus,
    };

    use super::{attach_session, list_sessions, show_session, summarize_session};
    use crate::state;

    struct Workspace {
        _folder: tempfile::TempDir,
        folio: folio_application::Folio,
        store: MarkdownStore,
    }

    fn put_session(workspace: &Workspace, source_id: &str, hour: u32) -> Session {
        let project = workspace.folio.project_ref("acme").unwrap();
        let session = Session::create(
            Id::new(ulid::Ulid::new().to_string()),
            project.id,
            "claude-code",
            source_id,
            "Build retry",
            "/tmp/acme",
            "main",
            "",
            "model",
            Utc.with_ymd_and_hms(2026, 12, 30, hour, 0, 0).unwrap(),
            SessionStatus::Ended,
            BTreeMap::new(),
        )
        .unwrap();
        workspace.store.put(&session).unwrap();
        session
    }

    fn workspace() -> Workspace {
        let folder = tempfile::tempdir().unwrap();
        let folio = state::build(folder.path().to_path_buf());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let store = MarkdownStore::new(folder.path().to_path_buf());
        Workspace {
            _folder: folder,
            folio,
            store,
        }
    }

    fn ticket(workspace: &Workspace) -> String {
        workspace
            .folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Retry".to_string(),
                    ..Default::default()
                },
            )
            .unwrap()
            .slug
            .to_string()
    }

    #[test]
    fn lists_the_newest_session_first() {
        let workspace = workspace();
        put_session(&workspace, "older", 8);
        put_session(&workspace, "newer", 9);

        let sessions = list_sessions(&workspace.folio, &workspace.store, "acme").unwrap();

        let ids: Vec<&str> = sessions
            .iter()
            .map(|row| row.source_session_id.as_str())
            .collect();
        assert_eq!(ids, ["newer", "older"]);
    }

    #[test]
    fn shows_a_session_with_its_events_as_json() {
        let workspace = workspace();
        let session = put_session(&workspace, "abc", 8);
        let event = SessionEvent::create(
            1,
            SessionEventKind::Message,
            SessionActor::User,
            session.started_at,
            r#"{"text":"hi"}"#,
            "u1#0",
            0,
            None,
            false,
            "user",
            "",
        )
        .unwrap();
        workspace.store.replace(&session, &[event]).unwrap();

        let detail = show_session(&workspace.folio, &workspace.store, "acme", "abc").unwrap();

        assert_eq!(detail.events[0].kind, "message");
        assert_eq!(detail.events[0].payload["text"], "hi");
    }

    #[test]
    fn attaches_a_session_to_a_ticket_and_summarizes_it_once() {
        let workspace = workspace();
        put_session(&workspace, "abc", 8);
        let slug = ticket(&workspace);

        let attached =
            attach_session(&workspace.folio, &workspace.store, "acme", "abc", &slug).unwrap();
        let first = summarize_session(&workspace.folio, &workspace.store, "acme", "abc").unwrap();
        let second = summarize_session(&workspace.folio, &workspace.store, "acme", "abc").unwrap();

        assert_eq!(attached.ticket.as_deref(), Some(slug.as_str()));
        assert_eq!(first.kind, EntryKind::Log);
        assert_eq!(first.id, second.id);
    }

    #[test]
    fn refuses_to_summarize_a_session_without_a_ticket() {
        let workspace = workspace();
        put_session(&workspace, "abc", 8);

        let refused = summarize_session(&workspace.folio, &workspace.store, "acme", "abc");

        assert!(matches!(refused, Err(DomainError::Invalid { .. })));
    }
}
