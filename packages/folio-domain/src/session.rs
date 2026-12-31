use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::{DomainError, DomainResult, Entry, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SessionStatus {
    Live,
    Ended,
    Incomplete,
}

impl SessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionStatus::Live => "live",
            SessionStatus::Ended => "ended",
            SessionStatus::Incomplete => "incomplete",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "live" => Ok(SessionStatus::Live),
            "ended" => Ok(SessionStatus::Ended),
            "incomplete" => Ok(SessionStatus::Incomplete),
            other => Err(DomainError::Invalid {
                field: "session_status",
                reason: format!("unknown session status {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SessionEventKind {
    SessionStart,
    SessionEnd,
    TurnStart,
    TurnEnd,
    Message,
    Thinking,
    ToolCall,
    ToolResult,
    FileChange,
    Snapshot,
    Commit,
    System,
}

impl SessionEventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionEventKind::SessionStart => "session.start",
            SessionEventKind::SessionEnd => "session.end",
            SessionEventKind::TurnStart => "turn.start",
            SessionEventKind::TurnEnd => "turn.end",
            SessionEventKind::Message => "message",
            SessionEventKind::Thinking => "thinking",
            SessionEventKind::ToolCall => "tool.call",
            SessionEventKind::ToolResult => "tool.result",
            SessionEventKind::FileChange => "file.change",
            SessionEventKind::Snapshot => "snapshot",
            SessionEventKind::Commit => "commit",
            SessionEventKind::System => "system",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "session.start" => Ok(SessionEventKind::SessionStart),
            "session.end" => Ok(SessionEventKind::SessionEnd),
            "turn.start" => Ok(SessionEventKind::TurnStart),
            "turn.end" => Ok(SessionEventKind::TurnEnd),
            "message" => Ok(SessionEventKind::Message),
            "thinking" => Ok(SessionEventKind::Thinking),
            "tool.call" => Ok(SessionEventKind::ToolCall),
            "tool.result" => Ok(SessionEventKind::ToolResult),
            "file.change" => Ok(SessionEventKind::FileChange),
            "snapshot" => Ok(SessionEventKind::Snapshot),
            "commit" => Ok(SessionEventKind::Commit),
            "system" => Ok(SessionEventKind::System),
            other => Err(DomainError::Invalid {
                field: "session_event_kind",
                reason: format!("unknown session event kind {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SessionActor {
    User,
    Agent,
    Tool,
    System,
}

impl SessionActor {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionActor::User => "user",
            SessionActor::Agent => "agent",
            SessionActor::Tool => "tool",
            SessionActor::System => "system",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "user" => Ok(SessionActor::User),
            "agent" => Ok(SessionActor::Agent),
            "tool" => Ok(SessionActor::Tool),
            "system" => Ok(SessionActor::System),
            other => Err(DomainError::Invalid {
                field: "session_actor",
                reason: format!("unknown session actor {other}"),
            }),
        }
    }
}

const CAPTURE: &str = "capture";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureLevel {
    Live,
    Imported,
    Handoff,
    None,
    Unknown,
}

impl CaptureLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            CaptureLevel::Live => "live",
            CaptureLevel::Imported => "imported",
            CaptureLevel::Handoff => "handoff",
            CaptureLevel::None => "none",
            CaptureLevel::Unknown => "unknown",
        }
    }

    fn read(value: &str) -> Self {
        match value {
            "live" => CaptureLevel::Live,
            "imported" => CaptureLevel::Imported,
            "none" => CaptureLevel::None,
            _ => CaptureLevel::Unknown,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: Id,
    pub project_id: Id,
    pub ticket_id: Option<Id>,
    pub agent: String,
    pub source_session_id: String,
    pub title: String,
    pub cwd: String,
    pub git_branch: String,
    pub git_base: String,
    pub model: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: SessionStatus,
    pub event_count: u32,
    pub meta: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Session {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        agent: impl Into<String>,
        source_session_id: impl Into<String>,
        title: impl Into<String>,
        cwd: impl Into<String>,
        git_branch: impl Into<String>,
        git_base: impl Into<String>,
        model: impl Into<String>,
        started_at: DateTime<Utc>,
        status: SessionStatus,
        meta: BTreeMap<String, String>,
    ) -> DomainResult<Self> {
        let source_session_id = source_session_id.into();
        if source_session_id.trim().is_empty() {
            return Err(DomainError::Required {
                field: "source_session_id",
            });
        }
        Ok(Self {
            id,
            project_id,
            ticket_id: None,
            agent: agent.into(),
            source_session_id,
            title: title.into(),
            cwd: cwd.into(),
            git_branch: git_branch.into(),
            git_base: git_base.into(),
            model: model.into(),
            started_at,
            ended_at: None,
            status,
            event_count: 0,
            meta,
            created_at: started_at,
            updated_at: started_at,
            audit: Audit::default(),
        })
    }

    pub fn storage_key(&self) -> String {
        session_storage_key(&self.agent, &self.source_session_id)
    }

    pub fn attach(&mut self, ticket: Id, now: DateTime<Utc>) {
        self.ticket_id = Some(ticket);
        self.updated_at = now;
    }

    pub fn detach(&mut self, now: DateTime<Utc>) {
        self.ticket_id = None;
        self.updated_at = now;
    }

    pub fn capture_level(&self) -> CaptureLevel {
        self.meta
            .get(CAPTURE)
            .map_or(CaptureLevel::Imported, |value| CaptureLevel::read(value))
    }

    pub fn capture_level_beside(&self, handoffs: &[Entry]) -> CaptureLevel {
        let wrote_handoff = || {
            handoffs.iter().any(|handoff| {
                !handoff.is_draft() && handoff.session() == Some(self.source_session_id.as_str())
            })
        };
        match self.capture_level() {
            CaptureLevel::None if wrote_handoff() => CaptureLevel::Handoff,
            level => level,
        }
    }

    pub fn set_capture_level(&mut self, level: CaptureLevel) {
        self.meta
            .insert(CAPTURE.to_string(), level.as_str().to_string());
    }

    pub fn finish(&mut self, status: SessionStatus, ended_at: DateTime<Utc>) {
        self.status = status;
        self.ended_at = Some(ended_at);
        self.updated_at = ended_at;
    }

    pub fn set_event_count(&mut self, count: usize, now: DateTime<Utc>) {
        self.event_count = count as u32;
        self.updated_at = now;
    }
}

pub const CLAUDE_CODE: &str = "claude-code";

pub fn session_storage_key(agent: &str, source_session_id: &str) -> String {
    let source = file_name_of(source_session_id);
    if agent == CLAUDE_CODE {
        source
    } else {
        format!("{}.{source}", file_name_of(agent))
    }
}

fn file_name_of(value: &str) -> String {
    let name: String = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() {
        "session".to_string()
    } else {
        name
    }
}

pub fn find_session(sessions: Vec<Session>, reference: &str) -> DomainResult<Session> {
    if let Some(session) = sessions
        .iter()
        .find(|session| session.id.as_str() == reference)
    {
        return Ok(session.clone());
    }
    let mut named: Vec<Session> = sessions
        .into_iter()
        .filter(|session| session.source_session_id == reference)
        .collect();
    match named.len() {
        0 => Err(DomainError::NotFound(format!("session {reference}"))),
        1 => Ok(named.remove(0)),
        _ => Err(DomainError::Conflict(format!(
            "several sessions are named {reference}; pass one of these ids: {}",
            named
                .iter()
                .map(|session| format!("{} ({})", session.id, session.agent))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEvent {
    pub seq: u32,
    pub kind: SessionEventKind,
    pub actor: SessionActor,
    pub at: DateTime<Utc>,
    pub payload: String,
    pub source_key: String,
    pub block_index: u32,
    pub parent_uuid: Option<String>,
    pub sidechain: bool,
    pub source_type: String,
    pub raw_hash: String,
}

impl SessionEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        seq: u32,
        kind: SessionEventKind,
        actor: SessionActor,
        at: DateTime<Utc>,
        payload: impl Into<String>,
        source_key: impl Into<String>,
        block_index: u32,
        parent_uuid: Option<String>,
        sidechain: bool,
        source_type: impl Into<String>,
        raw_hash: impl Into<String>,
    ) -> DomainResult<Self> {
        if seq == 0 {
            return Err(DomainError::Invalid {
                field: "seq",
                reason: "session event sequence starts at 1".to_string(),
            });
        }
        let payload = payload.into();
        if payload.chars().count() > 131_072 {
            return Err(DomainError::TooLong {
                field: "session event payload",
                max: 131_072,
            });
        }
        Ok(Self {
            seq,
            kind,
            actor,
            at,
            payload,
            source_key: source_key.into(),
            block_index,
            parent_uuid,
            sidechain,
            source_type: source_type.into(),
            raw_hash: raw_hash.into(),
        })
    }
}

crate::audited!(Session);

#[cfg(test)]
mod tests {
    use super::session_storage_key;

    #[test]
    fn claude_sessions_keep_their_path_and_no_id_can_imitate_another_agent() {
        assert_eq!(session_storage_key("claude-code", "abc"), "abc");
        assert_eq!(session_storage_key("codex", "abc"), "codex.abc");
        assert_eq!(session_storage_key("claude-code", "codex.abc"), "codex_abc");
    }
}
