use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::project::{normalize_optional, normalize_text};
use crate::{DomainError, DomainResult, Id, Slug};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DecisionStatus {
    Proposed,
    Accepted,
    Rejected,
    Deprecated,
    Superseded,
}

impl DecisionStatus {
    pub const ALL: [DecisionStatus; 5] = [
        DecisionStatus::Proposed,
        DecisionStatus::Accepted,
        DecisionStatus::Rejected,
        DecisionStatus::Deprecated,
        DecisionStatus::Superseded,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            DecisionStatus::Proposed => "proposed",
            DecisionStatus::Accepted => "accepted",
            DecisionStatus::Rejected => "rejected",
            DecisionStatus::Deprecated => "deprecated",
            DecisionStatus::Superseded => "superseded",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "proposed" => Ok(DecisionStatus::Proposed),
            "accepted" => Ok(DecisionStatus::Accepted),
            "rejected" => Ok(DecisionStatus::Rejected),
            "deprecated" => Ok(DecisionStatus::Deprecated),
            "superseded" => Ok(DecisionStatus::Superseded),
            other => Err(DomainError::Invalid {
                field: "decision_status",
                reason: format!("unknown decision status {other}"),
            }),
        }
    }

    pub fn in_force(self) -> bool {
        matches!(self, DecisionStatus::Accepted)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionOption {
    pub key: String,
    pub text: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
}

impl DecisionOption {
    pub fn create(
        key: impl Into<String>,
        text: impl Into<String>,
        pros: Vec<String>,
        cons: Vec<String>,
    ) -> DomainResult<Self> {
        let key = normalize_text(key.into(), "option key", 40)?;
        let text = normalize_text(text.into(), "option text", 4000)?;
        Ok(Self {
            key,
            text,
            pros: normalize_list(pros, "option pros")?,
            cons: normalize_list(cons, "option cons")?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionContent {
    pub title: String,
    pub context: String,
    pub drivers: Vec<String>,
    pub options: Vec<DecisionOption>,
    pub chosen: String,
    pub outcome: String,
    pub why: String,
    pub positive: Vec<String>,
    pub negative: Vec<String>,
    pub links: Vec<String>,
}

impl DecisionContent {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        title: impl Into<String>,
        context: impl Into<String>,
        drivers: Vec<String>,
        options: Vec<DecisionOption>,
        chosen: impl Into<String>,
        outcome: impl Into<String>,
        why: impl Into<String>,
        positive: Vec<String>,
        negative: Vec<String>,
        links: Vec<String>,
    ) -> DomainResult<Self> {
        let content = Self {
            title: normalize_text(title.into(), "title", 200)?,
            context: normalize_optional(context.into(), "context", 20_000)?,
            drivers: normalize_list(drivers, "drivers")?,
            options,
            chosen: normalize_optional(chosen.into(), "chosen", 200)?,
            outcome: normalize_optional(outcome.into(), "outcome", 4000)?,
            why: normalize_optional(why.into(), "why", 20_000)?,
            positive: normalize_list(positive, "positive")?,
            negative: normalize_list(negative, "negative")?,
            links: normalize_list(links, "links")?,
        };
        content.validate()?;
        Ok(content)
    }

    pub fn validate(&self) -> DomainResult<()> {
        normalize_text(self.title.clone(), "title", 200)?;
        let mut seen = Vec::new();
        for option in &self.options {
            if seen.contains(&option.key) {
                return Err(DomainError::Conflict(format!(
                    "duplicate option key {}",
                    option.key
                )));
            }
            seen.push(option.key.clone());
        }
        if !self.chosen.is_empty() && !self.options.iter().any(|option| option.key == self.chosen) {
            return Err(DomainError::Invalid {
                field: "chosen",
                reason: "chosen must name one of the options".to_string(),
            });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub id: Id,
    pub project_id: Id,
    pub number: u32,
    pub slug: Slug,
    pub content: DecisionContent,
    pub status: DecisionStatus,
    pub version: u32,
    pub issue_id: Option<Id>,
    pub interview_id: Option<String>,
    pub question_id: String,
    pub supersedes: Option<Id>,
    pub superseded_by: Option<Id>,
    pub superseded_at: Option<DateTime<Utc>>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Decision {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        number: u32,
        slug: Slug,
        content: DecisionContent,
        issue_id: Option<Id>,
        interview_id: Option<String>,
        question_id: impl Into<String>,
        supersedes: Option<Id>,
        created_by: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        if number == 0 {
            return Err(DomainError::Invalid {
                field: "number",
                reason: "decision numbers start at 1".to_string(),
            });
        }
        content.validate()?;
        Ok(Self {
            id,
            project_id,
            number,
            slug,
            content,
            status: DecisionStatus::Proposed,
            version: 1,
            issue_id,
            interview_id,
            question_id: question_id.into().trim().to_string(),
            supersedes,
            superseded_by: None,
            superseded_at: None,
            decided_at: None,
            created_by: created_by.into(),
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        })
    }

    pub fn reference(&self) -> String {
        format!("ADR-{:04}", self.number)
    }

    pub fn revise(&mut self, content: DecisionContent, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != DecisionStatus::Proposed {
            return Err(DomainError::Conflict(
                "only a proposed decision can be revised".to_string(),
            ));
        }
        content.validate()?;
        self.content = content;
        self.version += 1;
        self.updated_at = now;
        Ok(())
    }

    pub fn accept(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != DecisionStatus::Proposed {
            return Err(DomainError::Conflict(
                "only a proposed decision can be accepted".to_string(),
            ));
        }
        self.status = DecisionStatus::Accepted;
        self.decided_at = Some(now);
        self.updated_at = now;
        Ok(())
    }

    pub fn reject(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != DecisionStatus::Proposed {
            return Err(DomainError::Conflict(
                "only a proposed decision can be rejected".to_string(),
            ));
        }
        self.status = DecisionStatus::Rejected;
        self.decided_at = Some(now);
        self.updated_at = now;
        Ok(())
    }

    pub fn deprecate(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != DecisionStatus::Accepted {
            return Err(DomainError::Conflict(
                "only an accepted decision can be deprecated".to_string(),
            ));
        }
        self.status = DecisionStatus::Deprecated;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_issue(&mut self, issue_id: Option<Id>, now: DateTime<Utc>) {
        self.issue_id = issue_id;
        self.updated_at = now;
    }

    pub fn supersede(&mut self, by: Id, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != DecisionStatus::Accepted && self.status != DecisionStatus::Deprecated {
            return Err(DomainError::Conflict(
                "only an accepted or deprecated decision can be superseded".to_string(),
            ));
        }
        if by == self.id {
            return Err(DomainError::Invalid {
                field: "superseded_by",
                reason: "a decision cannot supersede itself".to_string(),
            });
        }
        self.status = DecisionStatus::Superseded;
        self.superseded_by = Some(by);
        self.superseded_at = Some(now);
        self.updated_at = now;
        Ok(())
    }
}

fn normalize_list(values: Vec<String>, field: &'static str) -> DomainResult<Vec<String>> {
    let mut out = Vec::new();
    for value in values {
        let value = value.trim().to_string();
        if value.is_empty() {
            continue;
        }
        if value.chars().count() > 4000 {
            return Err(DomainError::TooLong { field, max: 4000 });
        }
        if !out.contains(&value) {
            out.push(value);
        }
    }
    if out.len() > 50 {
        return Err(DomainError::TooLong { field, max: 50 });
    }
    Ok(out)
}

crate::audited!(Decision);
