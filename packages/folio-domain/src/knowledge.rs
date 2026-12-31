use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::project::{normalize_optional, normalize_tags, normalize_text};
use crate::provenance::{self, EntrySource};
use crate::{DomainError, DomainResult, Id, Slug};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Knowledge {
    pub id: Id,
    pub slug: Slug,
    pub title: String,
    pub body: String,
    pub symptom: String,
    pub errors: Vec<String>,
    pub cause: String,
    pub fix: String,
    pub verification: String,
    pub source: String,
    pub created_by: String,
    pub tags: Vec<String>,
    pub meta: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Knowledge {
    pub fn comes_from(&self, source: EntrySource, session: &str) -> bool {
        provenance::source(&self.meta) == Some(source)
            && provenance::session(&self.meta) == Some(session)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        slug: Slug,
        title: impl Into<String>,
        body: impl Into<String>,
        tags: Vec<String>,
        meta: BTreeMap<String, String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        let title = normalize_text(title.into(), "title", 200)?;
        let body = body.into().trim().to_string();
        if body.chars().count() > 1_000_000 {
            return Err(DomainError::TooLong {
                field: "body",
                max: 1_000_000,
            });
        }
        let tags = normalize_tags(tags)?;
        Ok(Self {
            id,
            slug,
            title,
            body,
            symptom: String::new(),
            errors: Vec::new(),
            cause: String::new(),
            fix: String::new(),
            verification: String::new(),
            source: String::new(),
            created_by: String::new(),
            tags,
            meta,
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        })
    }

    pub fn set_slug(&mut self, slug: Slug, now: DateTime<Utc>) {
        self.slug = slug;
        self.updated_at = now;
    }

    pub fn set_title(&mut self, title: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.title = normalize_text(title.into(), "title", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_body(&mut self, body: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        let body = body.into().trim().to_string();
        if body.chars().count() > 1_000_000 {
            return Err(DomainError::TooLong {
                field: "body",
                max: 1_000_000,
            });
        }
        self.body = body;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_tags(&mut self, tags: Vec<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.tags = normalize_tags(tags)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_symptom(&mut self, value: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.symptom = normalize_optional(value, "symptom", 1_000_000)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_errors(&mut self, values: Vec<String>, now: DateTime<Utc>) -> DomainResult<()> {
        let mut errors = Vec::new();
        for value in values {
            let value = normalize_optional(value, "errors", 1_000_000)?;
            if !value.is_empty() {
                errors.push(value);
            }
        }
        self.errors = errors;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_cause(&mut self, value: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.cause = normalize_optional(value, "cause", 1_000_000)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_fix(&mut self, value: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.fix = normalize_optional(value, "fix", 1_000_000)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_verification(&mut self, value: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.verification = normalize_optional(value, "verification", 1_000_000)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_source(&mut self, value: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.source = normalize_optional(value, "source", 1_000_000)?;
        self.updated_at = now;
        Ok(())
    }
}

crate::audited!(Knowledge);
