use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::project::{normalize_tags, normalize_text};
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
}

impl Knowledge {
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
        })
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
}
