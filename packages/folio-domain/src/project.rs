use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::{DomainError, DomainResult, Id, Slug};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CapturePolicy {
    Off,
    Metadata,
    #[default]
    Full,
}

impl CapturePolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            CapturePolicy::Off => "off",
            CapturePolicy::Metadata => "metadata",
            CapturePolicy::Full => "full",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "off" => Ok(CapturePolicy::Off),
            "metadata" => Ok(CapturePolicy::Metadata),
            "full" => Ok(CapturePolicy::Full),
            other => Err(DomainError::Invalid {
                field: "capture",
                reason: format!("unknown capture policy {other}; use off, metadata or full"),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub id: Id,
    pub slug: Slug,
    pub name: String,
    pub description: String,
    pub client: String,
    pub domain: String,
    pub require_verify: bool,
    pub capture: CapturePolicy,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Project {
    pub fn create(
        id: Id,
        slug: Slug,
        name: impl Into<String>,
        description: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        let name = normalize_text(name.into(), "name", 120)?;
        let description = normalize_optional(description.into(), "description", 4000)?;
        Ok(Self {
            id,
            slug,
            name,
            description,
            client: String::new(),
            domain: String::new(),
            require_verify: false,
            capture: CapturePolicy::default(),
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        })
    }

    pub fn rename(&mut self, name: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.name = normalize_text(name.into(), "name", 120)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_require_verify(&mut self, require_verify: bool, now: DateTime<Utc>) {
        self.require_verify = require_verify;
        self.updated_at = now;
    }

    pub fn set_capture(&mut self, capture: CapturePolicy, now: DateTime<Utc>) {
        self.capture = capture;
        self.updated_at = now;
    }

    pub fn set_description(
        &mut self,
        description: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.description = normalize_optional(description.into(), "description", 4000)?;
        self.updated_at = now;
        Ok(())
    }
}

pub(crate) fn normalize_text(
    value: String,
    field: &'static str,
    max: usize,
) -> DomainResult<String> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(DomainError::Required { field });
    }
    if value.chars().count() > max {
        return Err(DomainError::TooLong { field, max });
    }
    Ok(value)
}

pub(crate) fn normalize_optional(
    value: String,
    field: &'static str,
    max: usize,
) -> DomainResult<String> {
    let value = value.trim().to_string();
    if value.chars().count() > max {
        return Err(DomainError::TooLong { field, max });
    }
    Ok(value)
}

pub fn has_tags(tags: &[String], wanted: &[String]) -> bool {
    wanted
        .iter()
        .map(|tag| tag.trim().to_lowercase())
        .filter(|tag| !tag.is_empty())
        .all(|tag| tags.contains(&tag))
}

pub(crate) fn normalize_tags(tags: Vec<String>) -> DomainResult<Vec<String>> {
    let mut out = Vec::new();
    for tag in tags {
        let tag = tag.trim().to_lowercase();
        if tag.is_empty() {
            continue;
        }
        if tag.chars().count() > 40 {
            return Err(DomainError::TooLong {
                field: "tag",
                max: 40,
            });
        }
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    if out.len() > 24 {
        return Err(DomainError::TooLong {
            field: "tags",
            max: 24,
        });
    }
    Ok(out)
}

crate::audited!(Project);
