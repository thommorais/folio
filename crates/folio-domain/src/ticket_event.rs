use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::{DomainError, DomainResult, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TicketEventKind {
    Created,
    Status,
    Note,
    Updated,
    Resolved,
    Archived,
    Unarchived,
    Claim,
    Released,
}

impl TicketEventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TicketEventKind::Created => "created",
            TicketEventKind::Status => "status",
            TicketEventKind::Note => "note",
            TicketEventKind::Updated => "updated",
            TicketEventKind::Resolved => "resolved",
            TicketEventKind::Archived => "archived",
            TicketEventKind::Unarchived => "unarchived",
            TicketEventKind::Claim => "claim",
            TicketEventKind::Released => "released",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "created" => Ok(TicketEventKind::Created),
            "status" => Ok(TicketEventKind::Status),
            "note" => Ok(TicketEventKind::Note),
            "updated" => Ok(TicketEventKind::Updated),
            "resolved" => Ok(TicketEventKind::Resolved),
            "archived" => Ok(TicketEventKind::Archived),
            "unarchived" => Ok(TicketEventKind::Unarchived),
            "claim" => Ok(TicketEventKind::Claim),
            "released" => Ok(TicketEventKind::Released),
            other => Err(DomainError::Invalid {
                field: "ticket_event_kind",
                reason: format!("unknown ticket event kind {other}"),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketEvent {
    pub id: Id,
    pub project_id: Id,
    pub ticket_id: Id,
    pub kind: TicketEventKind,
    pub from: String,
    pub to: String,
    pub actor: String,
    pub source: String,
    pub agent: String,
    pub at: DateTime<Utc>,
    pub meta: BTreeMap<String, String>,
}

impl TicketEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        ticket_id: Id,
        kind: TicketEventKind,
        from: impl Into<String>,
        to: impl Into<String>,
        actor: impl Into<String>,
        source: impl Into<String>,
        agent: impl Into<String>,
        at: DateTime<Utc>,
        meta: BTreeMap<String, String>,
    ) -> Self {
        Self {
            id,
            project_id,
            ticket_id,
            kind,
            from: from.into(),
            to: to.into(),
            actor: actor.into(),
            source: source.into(),
            agent: agent.into(),
            at,
            meta,
        }
    }
}
