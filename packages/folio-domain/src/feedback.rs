use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::project::{normalize_optional, normalize_text};
use crate::{DomainError, DomainResult, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedbackKind {
    Doc,
    Thread,
}

impl FeedbackKind {
    pub fn as_str(self) -> &'static str {
        match self {
            FeedbackKind::Doc => "doc",
            FeedbackKind::Thread => "thread",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "doc" => Ok(FeedbackKind::Doc),
            "thread" => Ok(FeedbackKind::Thread),
            other => Err(DomainError::Invalid {
                field: "feedback_kind",
                reason: format!("unknown feedback kind {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedbackStatus {
    Open,
    Resolved,
    Dismissed,
}

impl FeedbackStatus {
    pub const ALL: [FeedbackStatus; 3] = [
        FeedbackStatus::Open,
        FeedbackStatus::Resolved,
        FeedbackStatus::Dismissed,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            FeedbackStatus::Open => "open",
            FeedbackStatus::Resolved => "resolved",
            FeedbackStatus::Dismissed => "dismissed",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "open" => Ok(FeedbackStatus::Open),
            "resolved" => Ok(FeedbackStatus::Resolved),
            "dismissed" => Ok(FeedbackStatus::Dismissed),
            other => Err(DomainError::Invalid {
                field: "feedback_status",
                reason: format!("unknown feedback status {other}"),
            }),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeedbackAnchor {
    pub xpath: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackMessage {
    pub id: String,
    pub author: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackCorrection {
    pub id: String,
    pub author: String,
    pub content: String,
    pub resolved: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Feedback {
    pub id: Id,
    pub project_id: Id,
    pub issue_id: Option<Id>,
    pub kind: FeedbackKind,
    pub page: String,
    pub host: String,
    pub widget_id: String,
    pub anchor: FeedbackAnchor,
    pub author: String,
    pub content: String,
    pub status: FeedbackStatus,
    pub messages: Vec<FeedbackMessage>,
    pub corrections: Vec<FeedbackCorrection>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Feedback {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        issue_id: Option<Id>,
        kind: FeedbackKind,
        page: impl Into<String>,
        host: impl Into<String>,
        widget_id: impl Into<String>,
        anchor: FeedbackAnchor,
        author: impl Into<String>,
        content: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        let content = normalize_optional(content.into(), "feedback content", 20_000)?;
        if kind == FeedbackKind::Doc && content.trim().is_empty() {
            return Err(DomainError::Required {
                field: "feedback content",
            });
        }
        Ok(Self {
            id,
            project_id,
            issue_id,
            kind,
            page: normalize_text(page.into(), "page", 1000)?,
            host: normalize_optional(host.into(), "host", 300)?,
            widget_id: normalize_optional(widget_id.into(), "widget_id", 100)?,
            anchor,
            author: author.into(),
            content,
            status: FeedbackStatus::Open,
            messages: Vec::new(),
            corrections: Vec::new(),
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        })
    }

    pub fn add_message(
        &mut self,
        id: impl Into<String>,
        author: impl Into<String>,
        content: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        if self.status != FeedbackStatus::Open {
            return Err(DomainError::Conflict(
                "cannot add messages to a closed feedback thread".to_string(),
            ));
        }
        self.messages.push(FeedbackMessage {
            id: id.into(),
            author: author.into(),
            content: normalize_text(content.into(), "message", 20_000)?,
            created_at: now,
        });
        self.updated_at = now;
        Ok(())
    }

    pub fn add_correction(
        &mut self,
        id: impl Into<String>,
        author: impl Into<String>,
        content: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.corrections.push(FeedbackCorrection {
            id: id.into(),
            author: author.into(),
            content: normalize_text(content.into(), "correction", 20_000)?,
            resolved: false,
            created_at: now,
        });
        self.updated_at = now;
        Ok(())
    }

    pub fn resolve_correction(&mut self, id: &str, now: DateTime<Utc>) -> DomainResult<()> {
        let correction = self
            .corrections
            .iter_mut()
            .find(|correction| correction.id == id)
            .ok_or_else(|| DomainError::NotFound(format!("correction {id}")))?;
        correction.resolved = true;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_issue(&mut self, issue_id: Option<Id>, now: DateTime<Utc>) {
        self.issue_id = issue_id;
        self.updated_at = now;
    }

    pub fn resolve(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != FeedbackStatus::Open {
            return Err(DomainError::Conflict(
                "feedback is already closed".to_string(),
            ));
        }
        self.status = FeedbackStatus::Resolved;
        self.updated_at = now;
        Ok(())
    }

    pub fn dismiss(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != FeedbackStatus::Open {
            return Err(DomainError::Conflict(
                "feedback is already closed".to_string(),
            ));
        }
        self.status = FeedbackStatus::Dismissed;
        self.updated_at = now;
        Ok(())
    }

    pub fn reopen(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status == FeedbackStatus::Open {
            return Err(DomainError::Conflict(
                "feedback is already open".to_string(),
            ));
        }
        self.status = FeedbackStatus::Open;
        self.updated_at = now;
        Ok(())
    }
}

crate::audited!(Feedback);
