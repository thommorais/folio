use chrono::{DateTime, Utc};
use folio_domain::{Project, Ticket};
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
    pub tags: Vec<String>,
    pub archived: bool,
    pub updated_at: DateTime<Utc>,
}

impl From<&Ticket> for TicketDto {
    fn from(ticket: &Ticket) -> Self {
        Self {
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
            tags: ticket.tags.clone(),
            archived: ticket.archived,
            updated_at: ticket.updated_at,
        }
    }
}
