use chrono::{DateTime, Utc};

use crate::{DomainError, DomainResult, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationKind {
    Replaces,
    Enriches,
    Confirms,
    Challenges,
}

impl RelationKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RelationKind::Replaces => "replaces",
            RelationKind::Enriches => "enriches",
            RelationKind::Confirms => "confirms",
            RelationKind::Challenges => "challenges",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value {
            "replaces" => Ok(RelationKind::Replaces),
            "enriches" => Ok(RelationKind::Enriches),
            "confirms" => Ok(RelationKind::Confirms),
            "challenges" => Ok(RelationKind::Challenges),
            other => Err(DomainError::Invalid {
                field: "relation",
                reason: format!("use replaces, enriches, confirms or challenges, got {other}"),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    pub id: Id,
    pub from: Id,
    pub to: Id,
    pub kind: RelationKind,
    pub reason: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}
