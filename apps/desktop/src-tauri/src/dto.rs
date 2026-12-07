use chrono::{DateTime, Utc};
use folio_domain::{Entry, Project, Ticket};
use serde::Serialize;

#[derive(Serialize)]
pub struct WorkspaceDto {
    pub name: String,
    pub root: String,
    pub projects: usize,
    pub tickets: usize,
}

#[derive(Serialize)]
pub struct ProjectDto {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub client: String,
    pub domain: String,
    pub archived: bool,
}

impl From<&Project> for ProjectDto {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.to_string(),
            slug: project.slug.to_string(),
            name: project.name.clone(),
            description: project.description.clone(),
            client: project.client.clone(),
            domain: project.domain.clone(),
            archived: project.archived,
        }
    }
}

#[derive(Serialize)]
pub struct TicketDto {
    pub id: String,
    pub slug: String,
    pub project_id: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub priority: String,
    pub size: Option<u8>,
    pub note: String,
    pub resolution: String,
    pub parent_id: Option<String>,
    pub plan_id: Option<String>,
    pub depends_on: Vec<String>,
    pub related_to: Vec<String>,
    pub tags: Vec<String>,
    pub assignee: String,
    pub due_date: Option<DateTime<Utc>>,
    pub wayfinder: Option<String>,
    pub archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Ticket> for TicketDto {
    fn from(ticket: &Ticket) -> Self {
        Self {
            id: ticket.id.to_string(),
            slug: ticket.slug.to_string(),
            project_id: ticket.project_id.to_string(),
            title: ticket.title.clone(),
            body: ticket.body.clone(),
            status: ticket.status.as_str().to_string(),
            priority: ticket.priority.as_str().to_string(),
            size: ticket.size.map(folio_domain::Size::points),
            note: ticket.note.clone(),
            resolution: ticket.resolution.clone(),
            parent_id: ticket.parent_id.as_ref().map(ToString::to_string),
            plan_id: ticket.plan_id.as_ref().map(ToString::to_string),
            depends_on: ticket.depends_on.iter().map(ToString::to_string).collect(),
            related_to: ticket.related_to.iter().map(ToString::to_string).collect(),
            tags: ticket.tags.clone(),
            assignee: ticket.assignee.clone(),
            due_date: ticket.due_date,
            wayfinder: ticket.wayfinder.map(|kind| kind.as_str().to_string()),
            archived: ticket.archived,
            created_at: ticket.created_at,
            updated_at: ticket.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct EntryDto {
    pub id: String,
    pub project_id: String,
    pub ticket_id: Option<String>,
    pub plan_id: Option<String>,
    pub kind: String,
    pub slug: Option<String>,
    pub title: String,
    pub body: String,
    pub branch: String,
    pub pr: String,
    pub created_by: String,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Entry> for EntryDto {
    fn from(entry: &Entry) -> Self {
        Self {
            id: entry.id.to_string(),
            project_id: entry.project_id.to_string(),
            ticket_id: entry.ticket_id.as_ref().map(ToString::to_string),
            plan_id: entry.plan_id.as_ref().map(ToString::to_string),
            kind: entry.kind.as_str().to_string(),
            slug: entry.slug.as_ref().map(ToString::to_string),
            title: entry.title.clone(),
            body: entry.body.clone(),
            branch: entry.branch.clone(),
            pr: entry.pr.clone(),
            created_by: entry.created_by.clone(),
            tags: entry.tags.clone(),
            created_at: entry.created_at,
            updated_at: entry.updated_at,
        }
    }
}
