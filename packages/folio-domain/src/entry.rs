use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::audit::{Archived, Audit};
use crate::project::{has_tags, normalize_optional, normalize_tags, normalize_text};
use crate::provenance::{self, EntrySource};
use crate::{CheckResults, DomainError, DomainResult, Id, Slug};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntryKind {
    Journal,
    Doc,
    Log,
    Handoff,
    Resolution,
}

impl EntryKind {
    pub const ALL: [EntryKind; 5] = [
        EntryKind::Journal,
        EntryKind::Doc,
        EntryKind::Log,
        EntryKind::Handoff,
        EntryKind::Resolution,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            EntryKind::Journal => "journal",
            EntryKind::Doc => "doc",
            EntryKind::Log => "log",
            EntryKind::Handoff => "handoff",
            EntryKind::Resolution => "resolution",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "journal" => Ok(EntryKind::Journal),
            "doc" => Ok(EntryKind::Doc),
            "log" => Ok(EntryKind::Log),
            "handoff" => Ok(EntryKind::Handoff),
            "resolution" => Ok(EntryKind::Resolution),
            other => Err(DomainError::Invalid {
                field: "entry_kind",
                reason: format!("unknown entry kind {other}"),
            }),
        }
    }

    pub fn is_addressable(self) -> bool {
        matches!(self, EntryKind::Journal | EntryKind::Doc)
    }

    pub fn folder(self) -> &'static str {
        match self {
            EntryKind::Journal => "journal",
            EntryKind::Doc => "docs",
            EntryKind::Log => "logs",
            EntryKind::Handoff => "handoffs",
            EntryKind::Resolution => "resolutions",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HandoffOutcome {
    Succeeded,
    Failed,
}

impl HandoffOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            HandoffOutcome::Succeeded => "succeeded",
            HandoffOutcome::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "succeeded" => Ok(HandoffOutcome::Succeeded),
            "failed" => Ok(HandoffOutcome::Failed),
            other => Err(DomainError::Invalid {
                field: "outcome",
                reason: format!("outcome must be succeeded or failed, got {other}"),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyRun {
    pub id: String,
    pub passed: u32,
    pub failed: u32,
    pub checks: Option<CheckResults>,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: Id,
    pub project_id: Id,
    pub ticket_id: Option<Id>,
    pub plan_id: Option<Id>,
    pub kind: EntryKind,
    pub slug: Option<Slug>,
    pub title: String,
    pub body: String,
    pub branch: String,
    pub pr: String,
    pub external_ref: String,
    pub created_by: String,
    pub tags: Vec<String>,
    pub meta: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Entry {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        ticket_id: Option<Id>,
        plan_id: Option<Id>,
        kind: EntryKind,
        slug: Option<Slug>,
        title: impl Into<String>,
        body: impl Into<String>,
        tags: Vec<String>,
        meta: BTreeMap<String, String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        let title = normalize_optional(title.into(), "title", 200)?;
        let body = body.into().trim().to_string();
        if body.chars().count() > 1_000_000 {
            return Err(DomainError::TooLong {
                field: "body",
                max: 1_000_000,
            });
        }
        let tags = normalize_tags(tags)?;
        let entry = Self {
            id,
            project_id,
            ticket_id,
            plan_id,
            kind,
            slug,
            title,
            body,
            branch: String::new(),
            pr: String::new(),
            external_ref: String::new(),
            created_by: String::new(),
            tags,
            meta,
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        };
        entry.validate()?;
        Ok(entry)
    }

    pub fn validate(&self) -> DomainResult<()> {
        if self.kind.is_addressable() {
            if self.slug.is_none() {
                return Err(DomainError::Required { field: "slug" });
            }
            normalize_text(self.title.clone(), "title", 200)?;
        }
        match self.kind {
            EntryKind::Log => {
                if self.ticket_id.is_some() == self.plan_id.is_some() {
                    return Err(DomainError::Invalid {
                        field: "target",
                        reason: "a log needs exactly one ticket or plan".to_string(),
                    });
                }
                if self.body.is_empty() {
                    return Err(DomainError::Required { field: "body" });
                }
            }
            EntryKind::Handoff => {
                if self.ticket_id.is_none() {
                    return Err(DomainError::Invalid {
                        field: "ticket",
                        reason: "a handoff belongs to a ticket".to_string(),
                    });
                }
                if self.body.is_empty() {
                    return Err(DomainError::Required { field: "body" });
                }
                let outcome = provenance::outcome(&self.meta)
                    .ok_or(DomainError::Required { field: "outcome" })?;
                HandoffOutcome::parse(outcome)?;
            }
            EntryKind::Resolution => {
                if self.ticket_id.is_none() || self.plan_id.is_some() {
                    return Err(DomainError::Invalid {
                        field: "ticket",
                        reason: "a resolution belongs to a ticket".to_string(),
                    });
                }
                if self.body.is_empty() {
                    return Err(DomainError::Required { field: "body" });
                }
            }
            EntryKind::Journal | EntryKind::Doc => {}
        }
        Ok(())
    }

    pub fn append(&mut self, section: &str, now: DateTime<Utc>) -> DomainResult<()> {
        let section = section.trim();
        if section.is_empty() {
            return Err(DomainError::Required { field: "section" });
        }
        if !self.body.is_empty() {
            self.body.push_str("\n\n");
        }
        self.body.push_str(section);
        provenance::clear_draft(&mut self.meta);
        self.updated_at = now;
        Ok(())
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
        if self.body != body {
            provenance::clear_draft(&mut self.meta);
        }
        self.body = body;
        self.updated_at = now;
        Ok(())
    }

    pub fn replace(
        &mut self,
        body: impl Into<String>,
        meta: BTreeMap<String, String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.set_body(body, now)?;
        self.meta = meta;
        self.validate()
    }

    pub fn set_tags(&mut self, tags: Vec<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.tags = normalize_tags(tags)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_ticket(&mut self, ticket_id: Option<Id>, now: DateTime<Utc>) {
        self.ticket_id = ticket_id;
        self.updated_at = now;
    }

    pub fn set_plan(&mut self, plan_id: Option<Id>, now: DateTime<Utc>) {
        self.plan_id = plan_id;
        self.updated_at = now;
    }

    pub fn set_slug(&mut self, slug: Slug, now: DateTime<Utc>) {
        self.slug = Some(slug);
        self.updated_at = now;
    }

    pub fn set_branch(&mut self, branch: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.branch = normalize_optional(branch, "branch", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_pr(&mut self, pr: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.pr = normalize_optional(pr, "pr", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_external_ref(&mut self, value: String, now: DateTime<Utc>) -> DomainResult<()> {
        self.external_ref = normalize_optional(value, "external_ref", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn verify_run(&self) -> Option<VerifyRun> {
        let run = provenance::verify_run(&self.meta)?;
        Some(VerifyRun {
            id: run.id.to_string(),
            passed: run.passed,
            failed: run.failed,
            checks: run.checks,
            at: run
                .ran_at
                .map_or(self.created_at, |at| at.min(self.created_at)),
        })
    }

    pub fn source(&self) -> Option<EntrySource> {
        provenance::source(&self.meta)
    }

    pub fn agent(&self) -> Option<&str> {
        provenance::agent(&self.meta)
    }

    pub fn session(&self) -> Option<&str> {
        provenance::session(&self.meta)
    }

    pub fn comes_from(&self, source: EntrySource, session: &str) -> bool {
        self.source() == Some(source) && self.session() == Some(session)
    }

    pub fn commit(&self) -> Option<&str> {
        provenance::commit(&self.meta)
    }

    pub fn is_draft(&self) -> bool {
        provenance::is_draft(&self.meta)
    }

    pub fn outcome(&self) -> Option<HandoffOutcome> {
        provenance::outcome(&self.meta).and_then(|value| HandoffOutcome::parse(value).ok())
    }
}

#[derive(Clone, Debug, Default)]
pub struct EntryFilter {
    pub kind: Option<EntryKind>,
    pub ticket_id: Option<Id>,
    pub plan_id: Option<Id>,
    pub tags: Vec<String>,
    pub query: Option<String>,
    pub branch: Option<String>,
    pub external_ref: Option<String>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub archived: Archived,
    pub deleted: bool,
}

impl EntryFilter {
    pub fn matches(&self, entry: &Entry) -> bool {
        if entry.audit.is_deleted() != self.deleted {
            return false;
        }
        if !self.deleted && !self.archived.keeps(&entry.audit) {
            return false;
        }
        if let Some(kind) = self.kind
            && entry.kind != kind
        {
            return false;
        }
        if let Some(ticket) = &self.ticket_id
            && entry.ticket_id.as_ref() != Some(ticket)
        {
            return false;
        }
        if let Some(plan) = &self.plan_id
            && entry.plan_id.as_ref() != Some(plan)
        {
            return false;
        }
        if !has_tags(&entry.tags, &self.tags) {
            return false;
        }
        if let Some(query) = &self.query {
            let needle = query.to_lowercase();
            let haystack = format!("{} {}", entry.title, entry.body).to_lowercase();
            if !haystack.contains(&needle) {
                return false;
            }
        }
        if self
            .branch
            .as_ref()
            .is_some_and(|branch| &entry.branch != branch)
            || self
                .external_ref
                .as_ref()
                .is_some_and(|reference| &entry.external_ref != reference)
        {
            return false;
        }
        if self.since.is_some_and(|since| entry.created_at < since)
            || self.until.is_some_and(|until| entry.created_at > until)
        {
            return false;
        }
        true
    }
}

crate::audited!(Entry);

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap()
    }

    #[test]
    fn log_needs_one_target() {
        let entry = Entry::create(
            Id::new("e1"),
            Id::new("p1"),
            None,
            None,
            EntryKind::Log,
            None,
            "",
            "body",
            Vec::new(),
            BTreeMap::new(),
            now(),
        );
        assert!(entry.is_err());
    }

    #[test]
    fn handoff_needs_outcome() {
        let entry = Entry::create(
            Id::new("e1"),
            Id::new("p1"),
            Some(Id::new("t1")),
            None,
            EntryKind::Handoff,
            None,
            "",
            "body",
            Vec::new(),
            BTreeMap::new(),
            now(),
        );
        assert!(entry.is_err());
    }

    #[test]
    fn doc_needs_slug() {
        let entry = Entry::create(
            Id::new("e1"),
            Id::new("p1"),
            None,
            None,
            EntryKind::Doc,
            None,
            "Doc",
            "body",
            Vec::new(),
            BTreeMap::new(),
            now(),
        );
        assert!(entry.is_err());
    }

    #[test]
    fn an_edit_of_the_text_ends_a_draft() {
        let draft = Entry::create(
            Id::new("e1"),
            Id::new("p1"),
            Some(Id::new("t1")),
            None,
            EntryKind::Handoff,
            None,
            "",
            "body",
            Vec::new(),
            BTreeMap::from([
                ("outcome".to_string(), "succeeded".to_string()),
                ("draft".to_string(), "true".to_string()),
            ]),
            now(),
        )
        .unwrap();
        assert!(draft.is_draft());

        let mut edited = draft.clone();
        edited.set_body("new body", now()).unwrap();
        assert!(!edited.is_draft());

        let mut appended = draft;
        appended.append("more", now()).unwrap();
        assert!(!appended.is_draft());
    }
}
