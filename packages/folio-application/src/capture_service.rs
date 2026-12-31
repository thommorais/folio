use std::path::Path;

use chrono::{DateTime, Duration, Utc};
use folio_domain::session::CaptureLevel;
use folio_domain::{
    CapturePolicy, DomainResult, Id, Project, Session, SessionEvent, SessionEventKind,
    SessionStatus,
};
use serde_json::Value;

use crate::Folio;
use crate::capture::{CaptureSource, IgnoredFiles, ParseOptions, ParsedSession, SessionRef};
use crate::ports::SessionBlobStore;
use crate::snapshots::{
    TurnEnds, WorkTreeState, carry_snapshots, missing, pending_turns, snapshot_event, taken,
};

const FRESH_SECONDS: i64 = 60;
const LIVE_SECONDS: u64 = 60;
const THINKING: &str = "thinking";

pub struct ConsentNotice<'a> {
    pub source: &'a Path,
    pub policy: CapturePolicy,
    pub thinking: bool,
    pub dry_run: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Consent {
    Shown,
    Pending,
}

pub trait ConsentPort {
    fn announce(&self, notice: &ConsentNotice) -> DomainResult<Consent>;
}

pub trait RawArchive {
    fn write(&self, agent: &str, source_session_id: &str, raw: &[u8]) -> DomainResult<()>;
    fn remove(&self, agent: &str, source_session_id: &str) -> DomainResult<()>;
}

pub trait WorkTree {
    fn state(&self, directory: &str) -> Option<WorkTreeState>;
}

#[derive(Clone, Copy)]
pub enum Trigger<'a> {
    Import {
        dry_run: bool,
    },
    Watch {
        interval: Duration,
        watched: &'a [SessionRef],
    },
    ToolUsed,
    TurnFinished {
        at: DateTime<Utc>,
        snapshot: bool,
    },
    Checkpoint,
}

pub struct ImportRequest<'a> {
    pub project: &'a Id,
    pub source: &'a dyn CaptureSource,
    pub origin: &'a Path,
    pub references: &'a [SessionRef],
    pub ticket: Option<&'a str>,
    pub with_thinking: bool,
    pub trigger: Trigger<'a>,
}

pub enum Import {
    Off,
    AwaitingConsent,
    Done {
        sessions: usize,
        events: usize,
        unreadable: Vec<String>,
    },
}

pub struct CaptureService<'a> {
    pub folio: &'a Folio,
    pub blobs: &'a dyn SessionBlobStore,
    pub raw: &'a dyn RawArchive,
    pub consent: &'a dyn ConsentPort,
    pub work_tree: &'a dyn WorkTree,
    pub ignored: &'a dyn IgnoredFiles,
}

struct Known {
    session: Option<Session>,
    events: Vec<SessionEvent>,
}

impl Known {
    fn has_thinking(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.meta.contains_key(THINKING))
            || self
                .events
                .iter()
                .any(|event| event.kind == SessionEventKind::Thinking)
    }
}

impl CaptureService<'_> {
    pub fn import(&self, request: &ImportRequest) -> DomainResult<Import> {
        let project = self.folio.projects.get(request.project)?;
        if project.capture == CapturePolicy::Off {
            return Ok(Import::Off);
        }
        let mut announced = [false; 2];
        let mut sessions = 0;
        let mut events = 0;
        let mut unreadable = Vec::new();
        for reference in request.references {
            let session = self.folio.sessions.by_source(
                &project.id,
                request.source.name(),
                &reference.source_session_id,
            )?;
            let known = match self.known(session) {
                Ok(known) => known,
                Err(error) => {
                    unreadable.push(format!(
                        "session {} was not imported because its stored events cannot be read: {error}",
                        reference.source_session_id
                    ));
                    continue;
                }
            };
            let thinking = request.with_thinking
                || (project.capture == CapturePolicy::Full && known.has_thinking());
            if !announced[usize::from(thinking)] {
                let consent = self.consent.announce(&ConsentNotice {
                    source: request.origin,
                    policy: project.capture,
                    thinking,
                    dry_run: matches!(request.trigger, Trigger::Import { dry_run: true }),
                })?;
                if consent == Consent::Pending {
                    return Ok(Import::AwaitingConsent);
                }
                announced[usize::from(thinking)] = true;
            }
            let mut parsed = request.source.parse(
                reference,
                ParseOptions {
                    with_thinking: thinking,
                    ignored: Some(self.ignored),
                },
            )?;
            if thinking {
                parsed.meta.insert(THINKING.to_string(), "true".to_string());
            }
            events += self.record(&project, reference, known, parsed, request)?;
            sessions += 1;
        }
        if let Trigger::Watch { watched, .. } = request.trigger {
            self.close_quiet_sessions(&project, request.source.name(), watched)?;
        }
        Ok(Import::Done {
            sessions,
            events,
            unreadable,
        })
    }

    fn known(&self, session: Option<Session>) -> DomainResult<Known> {
        let events = match &session {
            Some(session) => self.folio.session_events.list(session)?,
            None => Vec::new(),
        };
        Ok(Known { session, events })
    }

    fn record(
        &self,
        project: &Project,
        reference: &SessionRef,
        known: Known,
        mut parsed: ParsedSession,
        request: &ImportRequest,
    ) -> DomainResult<usize> {
        if project.capture == CapturePolicy::Full {
            carry_snapshots(&known.events, &mut parsed.events);
        }
        let count = parsed.events.len();
        let parsed = match project.capture {
            CapturePolicy::Metadata => parsed.without_content(),
            _ => parsed,
        };
        let (was_live, previous_count) = known.session.as_ref().map_or((false, 0), |session| {
            (
                session.capture_level() == CaptureLevel::Live,
                session.event_count as usize,
            )
        });
        let live = is_live(reference);
        let watched_live = !matches!(request.trigger, Trigger::Import { .. });
        let mut session = self.session_of(project, known.session, &parsed, request.ticket)?;
        if live {
            session.ended_at = None;
            session.status = SessionStatus::Live;
        }
        session.set_capture_level(if project.capture == CapturePolicy::Metadata {
            CaptureLevel::None
        } else if (watched_live && live) || (was_live && count >= previous_count) {
            CaptureLevel::Live
        } else {
            CaptureLevel::Imported
        });
        session.set_event_count(count, parsed.ended_at.unwrap_or(parsed.started_at));
        if matches!(request.trigger, Trigger::Import { dry_run: true }) {
            return Ok(count);
        }
        self.store(&session, &parsed)?;
        self.follow_up(project, &mut session, &parsed.events, request.trigger)?;
        Ok(count)
    }

    fn session_of(
        &self,
        project: &Project,
        known: Option<Session>,
        parsed: &ParsedSession,
        ticket: Option<&str>,
    ) -> DomainResult<Session> {
        let mut session = Session::create(
            self.folio.ids.next(),
            project.id.clone(),
            parsed.agent,
            parsed.source_session_id.clone(),
            parsed.title.clone(),
            parsed.cwd.clone(),
            parsed.git_branch.clone(),
            parsed.git_base.clone(),
            parsed.model.clone(),
            parsed.started_at,
            SessionStatus::Ended,
            parsed.meta.clone(),
        )?;
        session.ended_at = parsed.ended_at;
        if let Some(known) = known {
            session.id = known.id;
            session.ticket_id = known.ticket_id;
            session.created_at = known.created_at;
            session.audit = known.audit;
        }
        if session.ticket_id.is_none() {
            session.ticket_id = self
                .folio
                .choose_ticket(project, ticket, &parsed.git_branch)?
                .found()
                .map(|ticket| ticket.id);
        }
        Ok(session)
    }

    fn store(&self, session: &Session, parsed: &ParsedSession) -> DomainResult<()> {
        self.folio.sessions.put(session)?;
        for blob in &parsed.blobs {
            self.blobs.put_blob(session, &blob.id, &blob.bytes)?;
        }
        self.folio.session_events.replace(session, &parsed.events)?;
        let kept: Vec<&str> = parsed.blobs.iter().map(|blob| blob.id.as_str()).collect();
        self.blobs.retain_blobs(session, &kept)?;
        if parsed.raw.is_empty() {
            self.raw.remove(parsed.agent, &parsed.source_session_id)
        } else {
            self.raw
                .write(parsed.agent, &parsed.source_session_id, &parsed.raw)
        }
    }

    fn follow_up(
        &self,
        project: &Project,
        session: &mut Session,
        events: &[SessionEvent],
        trigger: Trigger,
    ) -> DomainResult<()> {
        let fresh = Duration::seconds(FRESH_SECONDS);
        if let Trigger::TurnFinished { at, .. } = trigger {
            session.finish(SessionStatus::Ended, at);
            self.folio.sessions.put(session)?;
        }
        if project.capture != CapturePolicy::Full {
            return Ok(());
        }
        match trigger {
            Trigger::Import { .. }
            | Trigger::ToolUsed
            | Trigger::TurnFinished {
                snapshot: false, ..
            } => Ok(()),
            Trigger::Watch { interval, .. } => {
                let fresh_for = interval.checked_add(&fresh).unwrap_or(Duration::MAX);
                self.snapshot_turns(session, events, TurnEnds::Confirmed, fresh_for)
            }
            Trigger::TurnFinished { .. } => {
                self.snapshot_turns(session, events, TurnEnds::All, fresh)
            }
            Trigger::Checkpoint => self.snapshot_now(session, events).map(|_| ()),
        }
    }

    fn close_quiet_sessions(
        &self,
        project: &Project,
        agent: &str,
        watched: &[SessionRef],
    ) -> DomainResult<()> {
        for mut session in self.folio.sessions.list(&project.id)? {
            if session.status != SessionStatus::Live || session.agent != agent {
                continue;
            }
            let Some(reference) = watched
                .iter()
                .find(|reference| reference.source_session_id == session.source_session_id)
            else {
                continue;
            };
            if is_live(reference) {
                continue;
            }
            let ended = self
                .folio
                .session_events
                .list(&session)
                .ok()
                .and_then(|events| events.last().map(|event| event.at))
                .or_else(|| Some(modified(reference)?.into()))
                .unwrap_or_else(|| self.folio.clock.now());
            session.finish(SessionStatus::Ended, ended);
            self.folio.sessions.put(&session)?;
        }
        Ok(())
    }

    pub fn snapshot(&self, session: &mut Session) -> DomainResult<bool> {
        let project = self.folio.projects.get(&session.project_id)?;
        if project.capture != CapturePolicy::Full {
            return Ok(false);
        }
        let events = self.folio.session_events.list(session)?;
        self.snapshot_now(session, &events)
    }

    fn snapshot_now(&self, session: &mut Session, events: &[SessionEvent]) -> DomainResult<bool> {
        let Some(state) = self.work_tree.state(&session.cwd) else {
            return Ok(false);
        };
        let turn = events
            .iter()
            .rfind(|event| event.kind == SessionEventKind::TurnEnd)
            .map(|event| event.seq);
        self.append_snapshots(session, events, &[taken(&state, turn)])?;
        Ok(true)
    }

    fn snapshot_turns(
        &self,
        session: &mut Session,
        events: &[SessionEvent],
        ends: TurnEnds,
        fresh_for: Duration,
    ) -> DomainResult<()> {
        let now = self.folio.clock.now();
        let payloads: Vec<Value> = pending_turns(events, ends)
            .iter()
            .map(|turn| {
                let just_stopped = ends == TurnEnds::All && turn.last;
                let current = just_stopped || now - turn.worked_at <= fresh_for;
                let state = (current && !turn.overwritten)
                    .then(|| self.work_tree.state(&session.cwd))
                    .flatten();
                match state {
                    Some(state) => taken(&state, Some(turn.end)),
                    None => missing(turn.end),
                }
            })
            .collect();
        self.append_snapshots(session, events, &payloads)
    }

    fn append_snapshots(
        &self,
        session: &mut Session,
        events: &[SessionEvent],
        payloads: &[Value],
    ) -> DomainResult<()> {
        if payloads.is_empty() {
            return Ok(());
        }
        let now = self.folio.clock.now();
        let next = events.last().map_or(0, |event| event.seq) + 1;
        let snapshots = (next..)
            .zip(payloads)
            .map(|(seq, payload)| snapshot_event(seq, now, payload))
            .collect::<DomainResult<Vec<_>>>()?;
        self.folio.session_events.append(session, &snapshots)?;
        session.set_event_count(events.len() + snapshots.len(), now);
        self.folio.sessions.put(session)
    }
}

fn modified(reference: &SessionRef) -> Option<std::time::SystemTime> {
    std::fs::metadata(&reference.path).ok()?.modified().ok()
}

fn is_live(reference: &SessionRef) -> bool {
    modified(reference)
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|elapsed| elapsed.as_secs() < LIVE_SECONDS)
}
