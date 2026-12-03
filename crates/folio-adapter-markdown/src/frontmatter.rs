use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use folio_domain::{
    DomainError, DomainResult, Entry, EntryKind, Id, Knowledge, Plan, PlanStatus, Priority,
    Project, Size, Slug, Status, Ticket,
};
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frontmatter {
    #[serde(default = "schema_version")]
    pub schema: u32,
    pub id: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub goal: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, String>,
    #[serde(default)]
    pub archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn schema_version() -> u32 {
    SCHEMA_VERSION
}

impl Frontmatter {
    pub fn project(project: &Project) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: project.id.to_string(),
            kind: "project".to_string(),
            project: None,
            slug: Some(project.slug.to_string()),
            title: String::new(),
            name: project.name.clone(),
            description: project.description.clone(),
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            parent: None,
            plan: None,
            ticket: None,
            depends_on: Vec::new(),
            tags: Vec::new(),
            note: None,
            resolution: None,
            outcome: None,
            meta: BTreeMap::new(),
            archived: project.archived,
            created_at: project.created_at,
            updated_at: project.updated_at,
        }
    }

    pub fn ticket(ticket: &Ticket) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: ticket.id.to_string(),
            kind: "ticket".to_string(),
            project: Some(ticket.project_id.to_string()),
            slug: Some(ticket.slug.to_string()),
            title: ticket.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: String::new(),
            status: Some(ticket.status.as_str().to_string()),
            priority: Some(ticket.priority.as_str().to_string()),
            size: ticket.size.map(Size::points),
            parent: ticket.parent_id.as_ref().map(ToString::to_string),
            plan: ticket.plan_id.as_ref().map(ToString::to_string),
            ticket: None,
            depends_on: ticket.depends_on.iter().map(ToString::to_string).collect(),
            tags: ticket.tags.clone(),
            note: non_empty(&ticket.note),
            resolution: non_empty(&ticket.resolution),
            outcome: None,
            meta: BTreeMap::new(),
            archived: ticket.archived,
            created_at: ticket.created_at,
            updated_at: ticket.updated_at,
        }
    }

    pub fn plan(plan: &Plan) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: plan.id.to_string(),
            kind: "plan".to_string(),
            project: Some(plan.project_id.to_string()),
            slug: Some(plan.slug.to_string()),
            title: plan.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: plan.goal.clone(),
            status: Some(plan.status.as_str().to_string()),
            priority: None,
            size: None,
            parent: None,
            plan: None,
            ticket: plan.ticket_id.as_ref().map(ToString::to_string),
            depends_on: Vec::new(),
            tags: plan.tags.clone(),
            note: None,
            resolution: None,
            outcome: None,
            meta: BTreeMap::new(),
            archived: false,
            created_at: plan.created_at,
            updated_at: plan.updated_at,
        }
    }

    pub fn entry(entry: &Entry) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: entry.id.to_string(),
            kind: entry.kind.as_str().to_string(),
            project: Some(entry.project_id.to_string()),
            slug: entry.slug.as_ref().map(ToString::to_string),
            title: entry.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            parent: None,
            plan: entry.plan_id.as_ref().map(ToString::to_string),
            ticket: entry.ticket_id.as_ref().map(ToString::to_string),
            depends_on: Vec::new(),
            tags: entry.tags.clone(),
            note: None,
            resolution: None,
            outcome: entry.outcome().map(|outcome| outcome.as_str().to_string()),
            meta: entry.meta.clone(),
            archived: false,
            created_at: entry.created_at,
            updated_at: entry.updated_at,
        }
    }

    pub fn knowledge(note: &Knowledge) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            id: note.id.to_string(),
            kind: "knowledge".to_string(),
            project: None,
            slug: Some(note.slug.to_string()),
            title: note.title.clone(),
            name: String::new(),
            description: String::new(),
            goal: String::new(),
            status: None,
            priority: None,
            size: None,
            parent: None,
            plan: None,
            ticket: None,
            depends_on: Vec::new(),
            tags: note.tags.clone(),
            note: None,
            resolution: None,
            outcome: None,
            meta: note.meta.clone(),
            archived: false,
            created_at: note.created_at,
            updated_at: note.updated_at,
        }
    }

    pub fn into_project(self) -> DomainResult<Project> {
        if self.kind != "project" {
            return Err(invalid_kind("project", &self.kind));
        }
        let slug = self.slug_slug()?;
        let mut project = Project::create(
            Id::parse(&self.id)?,
            slug,
            self.name,
            self.description,
            self.created_at,
        )?;
        project.archived = self.archived;
        project.updated_at = self.updated_at;
        Ok(project)
    }

    pub fn into_ticket(self, body: String) -> DomainResult<Ticket> {
        if self.kind != "ticket" {
            return Err(invalid_kind("ticket", &self.kind));
        }
        let project_id = required_id(self.project.as_deref(), "project")?;
        let slug = self.slug_slug()?;
        let priority = match self.priority.as_deref() {
            Some(value) => Priority::parse(value)?,
            None => Priority::Medium,
        };
        let size = match self.size {
            Some(value) => Some(Size::parse(value)?),
            None => None,
        };
        let parent_id = match self.parent.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let plan_id = match self.plan.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let depends_on = self
            .depends_on
            .iter()
            .map(|value| Id::parse(value))
            .collect::<DomainResult<Vec<_>>>()?;
        let mut ticket = Ticket::create(
            Id::parse(&self.id)?,
            project_id,
            slug,
            self.title,
            body,
            priority,
            size,
            parent_id,
            plan_id,
            self.tags,
            self.note.unwrap_or_default(),
            self.created_at,
        )?;
        ticket.status = match self.status.as_deref() {
            Some(value) => Status::parse(value)?,
            None => Status::Open,
        };
        ticket.resolution = self.resolution.unwrap_or_default();
        ticket.depends_on = depends_on;
        ticket.archived = self.archived;
        ticket.updated_at = self.updated_at;
        Ok(ticket)
    }

    pub fn into_plan(self) -> DomainResult<Plan> {
        if self.kind != "plan" {
            return Err(invalid_kind("plan", &self.kind));
        }
        let project_id = required_id(self.project.as_deref(), "project")?;
        let slug = self.slug_slug()?;
        let ticket_id = match self.ticket.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let status = match self.status.as_deref() {
            Some(value) => PlanStatus::parse(value)?,
            None => PlanStatus::Draft,
        };
        let mut plan = Plan::create(
            Id::parse(&self.id)?,
            project_id,
            ticket_id,
            slug,
            self.title,
            self.goal,
            status,
            self.tags,
            self.created_at,
        )?;
        plan.updated_at = self.updated_at;
        Ok(plan)
    }

    pub fn into_entry(self, body: String) -> DomainResult<Entry> {
        let kind = EntryKind::parse(&self.kind)?;
        let project_id = required_id(self.project.as_deref(), "project")?;
        let ticket_id = match self.ticket.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let plan_id = match self.plan.as_deref() {
            Some(value) => Some(Id::parse(value)?),
            None => None,
        };
        let slug = match self.slug.as_deref() {
            Some(value) => Some(Slug::parse(value)?),
            None => None,
        };
        let mut meta = self.meta;
        if let Some(outcome) = self.outcome {
            meta.insert("outcome".to_string(), outcome);
        }
        let mut entry = Entry::create(
            Id::parse(&self.id)?,
            project_id,
            ticket_id,
            plan_id,
            kind,
            slug,
            self.title,
            body,
            self.tags,
            meta,
            self.created_at,
        )?;
        entry.updated_at = self.updated_at;
        Ok(entry)
    }

    pub fn into_knowledge(self, body: String) -> DomainResult<Knowledge> {
        if self.kind != "knowledge" {
            return Err(invalid_kind("knowledge", &self.kind));
        }
        let slug = self.slug_slug()?;
        let mut note = Knowledge::create(
            Id::parse(&self.id)?,
            slug,
            self.title,
            body,
            self.tags,
            self.meta,
            self.created_at,
        )?;
        note.updated_at = self.updated_at;
        Ok(note)
    }

    pub fn slug_slug(&self) -> DomainResult<Slug> {
        let value = self
            .slug
            .as_deref()
            .ok_or(DomainError::Required { field: "slug" })?;
        Slug::parse(value)
    }
}

fn non_empty(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn required_id(value: Option<&str>, field: &'static str) -> DomainResult<Id> {
    let value = value.ok_or(DomainError::Required { field })?;
    Id::parse(value)
}

fn invalid_kind(expected: &str, actual: &str) -> DomainError {
    DomainError::Storage(format!("expected {expected} record, found {actual}"))
}
