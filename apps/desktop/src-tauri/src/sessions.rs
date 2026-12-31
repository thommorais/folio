use chrono::{DateTime, Utc};
use folio_application::{CapturedSession, Folio};
use folio_domain::{DomainResult, Entry, EntryKind, Project, SessionEvent};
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

fn view(folio: &Folio, project: &Project, captured: &CapturedSession) -> SessionDto {
    let session = &captured.session;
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
        capture: captured.capture.as_str(),
    }
}

pub fn list_sessions(folio: &Folio, project: &str) -> DomainResult<Vec<SessionDto>> {
    let project = folio.project_ref(project)?;
    Ok(folio
        .with_capture_levels(&project, folio.list_sessions(&project)?)?
        .iter()
        .map(|session| view(folio, &project, session))
        .collect())
}

pub fn show_session(
    folio: &Folio,
    project: &str,
    reference: &str,
) -> DomainResult<SessionDetailDto> {
    let project = folio.project_ref(project)?;
    let session = folio.session(&project, reference)?;
    let events = folio.events_of(&session)?;
    Ok(SessionDetailDto {
        session: view(
            folio,
            &project,
            &folio.with_capture_level(&project, session)?,
        ),
        events: events.iter().map(SessionEventDto::from).collect(),
    })
}

pub fn attach_session(
    folio: &Folio,
    project: &str,
    reference: &str,
    ticket: &str,
) -> DomainResult<SessionDto> {
    let project = folio.project_ref(project)?;
    let session = folio.attach_session(&project, reference, ticket)?;
    Ok(view(
        folio,
        &project,
        &folio.with_capture_level(&project, session)?,
    ))
}

pub fn summarize_session(folio: &Folio, project: &str, reference: &str) -> DomainResult<Entry> {
    let project = folio.project_ref(project)?;
    folio.summarize_session(&project, reference, EntryKind::Log, None)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use chrono::{TimeZone, Utc};
    use folio_adapter_markdown::MarkdownStore;
    use folio_application::input::{NewEntry, NewTicket};
    use folio_application::ports::{SessionEventStore, SessionStore};
    use folio_domain::{
        DomainError, EntryKind, EntrySource, HandoffOutcome, Id, Provenance, Session, SessionActor,
        SessionEvent, SessionEventKind, SessionStatus, session::CaptureLevel,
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

        let sessions = list_sessions(&workspace.folio, "acme").unwrap();

        let ids: Vec<&str> = sessions
            .iter()
            .map(|row| row.source_session_id.as_str())
            .collect();
        assert_eq!(ids, ["newer", "older"]);
    }

    #[test]
    fn a_session_without_a_transcript_shows_the_handoff_it_wrote() {
        let workspace = workspace();
        let mut session = put_session(&workspace, "abc", 8);
        session.set_capture_level(CaptureLevel::None);
        workspace.store.put(&session).unwrap();
        let mut provenance = Provenance::new(EntrySource::Cli);
        provenance.set_session("abc");
        workspace
            .folio
            .write_entry(NewEntry {
                origin: Default::default(),
                project: "acme".to_string(),
                kind: EntryKind::Handoff,
                ticket: Some(ticket(&workspace)),
                plan: None,
                title: None,
                slug: None,
                body: "State.".to_string(),
                tags: Vec::new(),
                outcome: Some(HandoffOutcome::Succeeded),
                meta: provenance.into(),
            })
            .unwrap();

        let listed = list_sessions(&workspace.folio, "acme").unwrap();
        let shown = show_session(&workspace.folio, "acme", "abc").unwrap();

        assert_eq!(listed[0].capture, "handoff");
        assert_eq!(shown.session.capture, "handoff");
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

        let detail = show_session(&workspace.folio, "acme", "abc").unwrap();

        assert_eq!(detail.events[0].kind, "message");
        assert_eq!(detail.events[0].payload["text"], "hi");
    }

    #[test]
    fn attaches_a_session_to_a_ticket_and_summarizes_it_once() {
        let workspace = workspace();
        put_session(&workspace, "abc", 8);
        let slug = ticket(&workspace);

        let attached = attach_session(&workspace.folio, "acme", "abc", &slug).unwrap();
        let first = summarize_session(&workspace.folio, "acme", "abc").unwrap();
        let second = summarize_session(&workspace.folio, "acme", "abc").unwrap();

        assert_eq!(attached.ticket.as_deref(), Some(slug.as_str()));
        assert_eq!(first.kind, EntryKind::Log);
        assert_eq!(first.id, second.id);
    }

    #[test]
    fn refuses_to_summarize_a_session_without_a_ticket() {
        let workspace = workspace();
        put_session(&workspace, "abc", 8);

        let refused = summarize_session(&workspace.folio, "acme", "abc");

        assert!(matches!(refused, Err(DomainError::Invalid { .. })));
    }
}
