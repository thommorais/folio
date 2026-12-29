use chrono::{DateTime, Utc};

use crate::audit::{Archived, Audit};
use crate::project::{normalize_optional, normalize_tags, normalize_text};
use crate::{DomainError, DomainResult, Id, Slug};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanStatus {
    Draft,
    Active,
    Done,
    Abandoned,
}

impl PlanStatus {
    pub const ALL: [PlanStatus; 4] = [
        PlanStatus::Draft,
        PlanStatus::Active,
        PlanStatus::Done,
        PlanStatus::Abandoned,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PlanStatus::Draft => "draft",
            PlanStatus::Active => "active",
            PlanStatus::Done => "done",
            PlanStatus::Abandoned => "abandoned",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "draft" => Ok(PlanStatus::Draft),
            "active" => Ok(PlanStatus::Active),
            "done" => Ok(PlanStatus::Done),
            "abandoned" => Ok(PlanStatus::Abandoned),
            other => Err(DomainError::Invalid {
                field: "plan_status",
                reason: format!("unknown plan status {other}"),
            }),
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, PlanStatus::Done | PlanStatus::Abandoned)
    }
}

#[derive(Clone, Debug, Default)]
pub struct PlanFilter {
    pub statuses: Vec<PlanStatus>,
    pub ticket_id: Option<Id>,
    pub archived: Archived,
    pub deleted: bool,
}

impl PlanFilter {
    pub fn matches(&self, plan: &Plan) -> bool {
        plan.audit.is_deleted() == self.deleted
            && (self.deleted || self.archived.keeps(&plan.audit))
            && (self.statuses.is_empty() || self.statuses.contains(&plan.status))
            && self
                .ticket_id
                .as_ref()
                .is_none_or(|ticket| plan.ticket_id.as_ref() == Some(ticket))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: Id,
    pub project_id: Id,
    pub ticket_id: Option<Id>,
    pub slug: Slug,
    pub title: String,
    pub goal: String,
    pub status: PlanStatus,
    pub tags: Vec<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Plan {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        ticket_id: Option<Id>,
        slug: Slug,
        title: impl Into<String>,
        goal: impl Into<String>,
        status: PlanStatus,
        tags: Vec<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        let title = normalize_text(title.into(), "title", 200)?;
        let goal = normalize_optional(goal.into(), "goal", 4000)?;
        let tags = normalize_tags(tags)?;
        Ok(Self {
            id,
            project_id,
            ticket_id,
            slug,
            title,
            goal,
            status,
            tags,
            created_by: String::new(),
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        })
    }

    pub fn set_title(&mut self, title: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.title = normalize_text(title.into(), "title", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_goal(&mut self, goal: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.goal = normalize_optional(goal.into(), "goal", 4000)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_status(&mut self, status: PlanStatus, now: DateTime<Utc>) {
        self.status = status;
        self.updated_at = now;
    }

    pub fn set_ticket(&mut self, ticket_id: Option<Id>, now: DateTime<Utc>) {
        self.ticket_id = ticket_id;
        self.updated_at = now;
    }

    pub fn set_tags(&mut self, tags: Vec<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.tags = normalize_tags(tags)?;
        self.updated_at = now;
        Ok(())
    }
}

crate::audited!(Plan);
