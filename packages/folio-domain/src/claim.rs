use chrono::{DateTime, Utc};

use crate::{DomainError, DomainResult, Id};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub project_id: Id,
    pub ticket_id: Id,
    pub actor: String,
    pub session: String,
    pub until: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl Claim {
    pub fn create(
        project_id: Id,
        ticket_id: Id,
        actor: impl Into<String>,
        session: impl Into<String>,
        until: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        if until <= now {
            return Err(DomainError::Invalid {
                field: "until",
                reason: "claim must end in the future".to_string(),
            });
        }
        Ok(Self {
            project_id,
            ticket_id,
            actor: actor.into(),
            session: session.into(),
            until,
            created_at: now,
        })
    }

    pub fn live(&self, now: DateTime<Utc>) -> bool {
        self.until > now
    }
}
