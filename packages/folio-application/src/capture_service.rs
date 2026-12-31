use std::path::Path;

use chrono::{DateTime, Duration, Utc};
use folio_domain::session::{
    CAPTURE, CAPTURED_LATER, CAPTURED_LIVE, CAPTURED_NOTHING, LIVE_CAPTURE,
};
use folio_domain::{
    CapturePolicy, DomainResult, Id, Project, Session, SessionActor, SessionEvent,
    SessionEventKind, SessionStatus,
};
use serde_json::{Value, json};

use crate::capture::{
    CaptureSource, IgnoredFiles, ParseOptions, ParsedSession, SessionRef, touches_files,
};
use crate::ports::{
    Clock, IdSource, ProjectStore, SessionBlobStore, SessionEventStore, SessionStore,
};

const LIVE_SECONDS: u64 = 60;

pub struct ConsentNotice<'a> {
    pub source: &'a Path,
    pub policy: CapturePolicy,
    pub thinking: bool,
    pub dry_run: bool,
}

pub trait ConsentPort {
    fn announce(&self, notice: &ConsentNotice) -> DomainResult<()>;
}

pub trait RawArchive {
    fn write(&self, agent: &str, source_session_id: &str, raw: &[u8]) -> DomainResult<()>;
    fn remove(&self, agent: &str, source_session_id: &str) -> DomainResult<()>;
}

pub struct WorkTreeState {
    pub head: String,
    pub files: Vec<String>,
}

pub trait WorkTree {
    fn state(&self, directory: &str) -> Option<WorkTreeState>;
}

pub trait TicketResolver {
    fn ticket_for(&self, project: &Project, branch: &str) -> DomainResult<Option<Id>>;
}

pub trait CaptureStore: ProjectStore + SessionStore + SessionEventStore + SessionBlobStore {}

impl<T: ProjectStore + SessionStore + SessionEventStore + SessionBlobStore> CaptureStore for T {}

pub struct ImportRequest<'a> {
    pub project: &'a Id,
    pub source: &'a dyn CaptureSource,
    pub origin: &'a Path,
    pub references: &'a [SessionRef],
    pub with_thinking: bool,
    pub dry_run: bool,
    pub live: bool,
}

pub enum Import {
    Off,
    Done { sessions: usize, events: usize },
}

#[derive(Clone, Copy, PartialEq)]
pub enum TurnEnds {
    Confirmed,
    All,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PendingTurn {
    pub end: u32,
    pub worked_at: DateTime<Utc>,
    pub overwritten: bool,
    pub last: bool,
}

pub struct CaptureService<'a, S> {
    pub store: &'a S,
    pub consent: &'a dyn ConsentPort,
    pub raw: &'a dyn RawArchive,
    pub work_tree: &'a dyn WorkTree,
    pub ignored: &'a dyn IgnoredFiles,
    pub tickets: &'a dyn TicketResolver,
    pub clock: &'a dyn Clock,
    pub ids: &'a dyn IdSource,
}

impl<S: CaptureStore> CaptureService<'_, S> {
    pub fn import(&self, request: &ImportRequest) -> DomainResult<Import> {
        let project = ProjectStore::get(self.store, request.project)?;
        if project.capture == CapturePolicy::Off {
            return Ok(Import::Off);
        }
        self.consent.announce(&ConsentNotice {
            source: request.origin,
            policy: project.capture,
            thinking: request.with_thinking,
            dry_run: request.dry_run,
        })?;
        let options = ParseOptions {
            with_thinking: request.with_thinking,
            ignored: Some(self.ignored),
        };
        let mut events = 0;
        for reference in request.references {
            let parsed = request.source.parse(reference, options)?;
            events += self.record(&project, reference, parsed, request)?;
        }
        Ok(Import::Done {
            sessions: request.references.len(),
            events,
        })
    }

    fn record(
        &self,
        project: &Project,
        reference: &SessionRef,
        parsed: ParsedSession,
        request: &ImportRequest,
    ) -> DomainResult<usize> {
        let mut session = self.session_for(project, &parsed)?;
        let live = is_live(reference);
        let was_live = session.capture_level() == LIVE_CAPTURE;
        let previous_count = session.event_count as usize;
        session.cwd = parsed.cwd;
        session.git_branch = parsed.git_branch;
        session.git_base = parsed.git_base;
        session.model = parsed.model;
        session.started_at = parsed.started_at;
        session.ended_at = parsed.ended_at.filter(|_| !live);
        session.status = if live {
            SessionStatus::Live
        } else {
            parsed.status
        };
        session.meta = parsed.meta;
        let metadata_only = project.capture == CapturePolicy::Metadata;
        session.title = if metadata_only {
            parsed.source_session_id.clone()
        } else {
            parsed.title
        };
        let mut events = parsed.events;
        if !metadata_only {
            let taken = SessionEventStore::list(self.store, &session).unwrap_or_default();
            for mut snapshot in taken
                .into_iter()
                .filter(|event| event.kind == SessionEventKind::Snapshot)
            {
                snapshot.seq = events.len() as u32 + 1;
                events.push(snapshot);
            }
        }
        let kept_live = was_live && events.len() >= previous_count;
        let captured = match project.capture {
            CapturePolicy::Metadata => CAPTURED_NOTHING,
            _ if (request.live && live) || kept_live => CAPTURED_LIVE,
            _ => CAPTURED_LATER,
        };
        session
            .meta
            .insert(CAPTURE.to_string(), captured.to_string());
        session.set_event_count(events.len(), parsed.ended_at.unwrap_or(parsed.started_at));
        if request.dry_run {
            return Ok(events.len());
        }
        SessionStore::put(self.store, &session)?;
        if metadata_only {
            SessionEventStore::replace(self.store, &session, &[])?;
            self.store.retain_blobs(&session, &[])?;
            self.raw.remove(parsed.agent, &parsed.source_session_id)?;
        } else {
            for blob in &parsed.blobs {
                self.store.put_blob(&session, &blob.id, &blob.bytes)?;
            }
            SessionEventStore::replace(self.store, &session, &events)?;
            let kept: Vec<&str> = parsed.blobs.iter().map(|blob| blob.id.as_str()).collect();
            self.store.retain_blobs(&session, &kept)?;
            self.raw
                .write(parsed.agent, &parsed.source_session_id, &parsed.raw)?;
        }
        Ok(events.len())
    }

    fn session_for(&self, project: &Project, parsed: &ParsedSession) -> DomainResult<Session> {
        let existing =
            self.store
                .by_source(&project.id, parsed.agent, &parsed.source_session_id)?;
        let mut session = match existing {
            Some(session) => session,
            None => Session::create(
                self.ids.next(),
                project.id.clone(),
                parsed.agent,
                parsed.source_session_id.clone(),
                parsed.title.clone(),
                parsed.cwd.clone(),
                parsed.git_branch.clone(),
                parsed.git_base.clone(),
                parsed.model.clone(),
                parsed.started_at,
                parsed.status,
                parsed.meta.clone(),
            )?,
        };
        if session.ticket_id.is_none() {
            session.ticket_id = self.tickets.ticket_for(project, &parsed.git_branch)?;
        }
        Ok(session)
    }

    pub fn close_quiet_sessions(
        &self,
        project: &Id,
        agent: &str,
        references: &[SessionRef],
    ) -> DomainResult<()> {
        for mut session in SessionStore::list(self.store, project)? {
            if session.status != SessionStatus::Live || session.agent != agent {
                continue;
            }
            let Some(reference) = references
                .iter()
                .find(|reference| reference.source_session_id == session.source_session_id)
            else {
                continue;
            };
            if is_live(reference) {
                continue;
            }
            let ended = SessionEventStore::list(self.store, &session)?
                .last()
                .map(|event| event.at)
                .or_else(|| Some(modified(reference)?.into()))
                .unwrap_or_else(|| self.clock.now());
            session.finish(SessionStatus::Ended, ended);
            SessionStore::put(self.store, &session)?;
        }
        Ok(())
    }

    pub fn snapshot(&self, session: &mut Session) -> DomainResult<bool> {
        if !self.keeps_content(session)? {
            return Ok(false);
        }
        let Some(state) = self.work_tree.state(&session.cwd) else {
            return Ok(false);
        };
        let turn = SessionEventStore::list(self.store, session)?
            .iter()
            .rev()
            .find(|event| event.kind == SessionEventKind::TurnEnd)
            .map(|event| event.seq);
        self.append_snapshot(session, taken(&state, turn))?;
        Ok(true)
    }

    pub fn snapshot_turns(
        &self,
        session: &mut Session,
        ends: TurnEnds,
        fresh_for: Duration,
    ) -> DomainResult<()> {
        if !self.keeps_content(session)? {
            return Ok(());
        }
        let events = SessionEventStore::list(self.store, session)?;
        for turn in pending_turns(&events, ends) {
            let just_stopped = ends == TurnEnds::All && turn.last;
            let fresh = self.clock.now() - turn.worked_at <= fresh_for;
            let state = if turn.overwritten || !(just_stopped || fresh) {
                None
            } else {
                self.work_tree.state(&session.cwd)
            };
            let payload = match state {
                Some(state) => taken(&state, Some(turn.end)),
                None => json!({"turn_seq": turn.end, "missing": true}),
            };
            self.append_snapshot(session, payload)?;
        }
        Ok(())
    }

    fn keeps_content(&self, session: &Session) -> DomainResult<bool> {
        let project = ProjectStore::get(self.store, &session.project_id)?;
        Ok(project.capture == CapturePolicy::Full)
    }

    fn append_snapshot(&self, session: &mut Session, payload: Value) -> DomainResult<()> {
        let events = SessionEventStore::list(self.store, session)?;
        let now = self.clock.now();
        let seq = events.last().map_or(0, |event| event.seq) + 1;
        let event = SessionEvent::create(
            seq,
            SessionEventKind::Snapshot,
            SessionActor::Tool,
            now,
            payload.to_string(),
            format!("snapshot:{now}#{seq}"),
            0,
            None,
            false,
            "derived",
            "",
        )?;
        self.store.append(session, std::slice::from_ref(&event))?;
        session.set_event_count(events.len() + 1, now);
        SessionStore::put(self.store, session)
    }
}

fn taken(state: &WorkTreeState, turn: Option<u32>) -> Value {
    json!({
        "base_commit": state.head,
        "dirty": !state.files.is_empty(),
        "files": state.files,
        "turn_seq": turn,
    })
}

pub fn pending_turns(events: &[SessionEvent], ends: TurnEnds) -> Vec<PendingTurn> {
    let payloads: Vec<Value> = events
        .iter()
        .map(|event| serde_json::from_str(&event.payload).unwrap_or(Value::Null))
        .collect();
    let edits: Vec<u32> = events
        .iter()
        .zip(&payloads)
        .filter(|(event, payload)| {
            event.kind == SessionEventKind::ToolCall
                && payload["name"].as_str().is_some_and(touches_files)
        })
        .map(|(event, _)| event.seq)
        .collect();
    let snapshots: Vec<u32> = events
        .iter()
        .zip(&payloads)
        .filter(|(event, _)| event.kind == SessionEventKind::Snapshot)
        .filter_map(|(_, payload)| u32::try_from(payload["turn_seq"].as_u64()?).ok())
        .collect();
    let turns: Vec<(u32, DateTime<Utc>)> = events
        .iter()
        .zip(&payloads)
        .filter(|(event, payload)| {
            event.kind == SessionEventKind::TurnEnd
                && !(ends == TurnEnds::Confirmed && payload["status"] == "open")
        })
        .map(|(event, _)| (event.seq, event.at))
        .collect();
    let mut previous = 0;
    let mut pending = Vec::new();
    for (index, (end, closed_at)) in turns.iter().copied().enumerate() {
        let covered = snapshots
            .iter()
            .copied()
            .filter(|seq| *seq > previous && *seq <= end)
            .max()
            .unwrap_or(0);
        let touched = edits
            .iter()
            .any(|seq| *seq > previous && *seq >= covered && *seq < end);
        if touched {
            pending.push(PendingTurn {
                end,
                worked_at: events
                    .iter()
                    .rfind(|event| event.seq > previous && event.seq < end)
                    .map_or(closed_at, |event| event.at),
                overwritten: edits.iter().any(|seq| *seq > end),
                last: index + 1 == turns.len(),
            });
        }
        previous = end;
    }
    pending
}

fn modified(reference: &SessionRef) -> Option<std::time::SystemTime> {
    std::fs::metadata(&reference.path).ok()?.modified().ok()
}

fn is_live(reference: &SessionRef) -> bool {
    modified(reference)
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|elapsed| elapsed.as_secs() < LIVE_SECONDS)
}
