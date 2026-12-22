use chrono::{DateTime, Utc};

use crate::project::{has_tags, normalize_optional, normalize_tags, normalize_text};
use crate::{DomainError, DomainResult, Id, Slug};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Open,
    InProgress,
    Blocked,
    Pending,
    Done,
    Cancelled,
}

impl Status {
    pub const ALL: [Status; 6] = [
        Status::Open,
        Status::InProgress,
        Status::Blocked,
        Status::Pending,
        Status::Done,
        Status::Cancelled,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::InProgress => "in_progress",
            Status::Blocked => "blocked",
            Status::Pending => "pending",
            Status::Done => "done",
            Status::Cancelled => "cancelled",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "open" => Ok(Status::Open),
            "in_progress" => Ok(Status::InProgress),
            "blocked" => Ok(Status::Blocked),
            "pending" => Ok(Status::Pending),
            "done" => Ok(Status::Done),
            "cancelled" => Ok(Status::Cancelled),
            other => Err(DomainError::Invalid {
                field: "status",
                reason: format!("unknown status {other}"),
            }),
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Status::Done | Status::Cancelled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
}

impl Priority {
    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "low" => Ok(Priority::Low),
            "medium" => Ok(Priority::Medium),
            "high" => Ok(Priority::High),
            other => Err(DomainError::Invalid {
                field: "priority",
                reason: format!("unknown priority {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wayfinder {
    Map,
    Research,
    Prototype,
    Grilling,
    Task,
}

impl Wayfinder {
    pub fn as_str(self) -> &'static str {
        match self {
            Wayfinder::Map => "map",
            Wayfinder::Research => "research",
            Wayfinder::Prototype => "prototype",
            Wayfinder::Grilling => "grilling",
            Wayfinder::Task => "task",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value
            .trim()
            .strip_prefix("wayfinder:")
            .unwrap_or(value.trim())
        {
            "map" => Ok(Wayfinder::Map),
            "research" => Ok(Wayfinder::Research),
            "prototype" => Ok(Wayfinder::Prototype),
            "grilling" => Ok(Wayfinder::Grilling),
            "task" => Ok(Wayfinder::Task),
            other => Err(DomainError::Invalid {
                field: "wayfinder",
                reason: format!("unknown wayfinder type {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Size {
    One,
    Two,
    Three,
    Five,
    Eight,
}

impl Size {
    pub fn points(self) -> u8 {
        match self {
            Size::One => 1,
            Size::Two => 2,
            Size::Three => 3,
            Size::Five => 5,
            Size::Eight => 8,
        }
    }

    pub fn parse(value: u8) -> DomainResult<Self> {
        match value {
            1 => Ok(Size::One),
            2 => Ok(Size::Two),
            3 => Ok(Size::Three),
            5 => Ok(Size::Five),
            8 => Ok(Size::Eight),
            other => Err(DomainError::Invalid {
                field: "size",
                reason: format!("size must be 1, 2, 3, 5 or 8, got {other}"),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub id: Id,
    pub project_id: Id,
    pub slug: Slug,
    pub title: String,
    pub body: String,
    pub status: Status,
    pub priority: Priority,
    pub size: Option<Size>,
    pub parent_id: Option<Id>,
    pub plan_id: Option<Id>,
    pub depends_on: Vec<Id>,
    pub tags: Vec<String>,
    pub note: String,
    pub resolution: String,
    pub assignee: String,
    pub due_date: Option<DateTime<Utc>>,
    pub external_ref: String,
    pub position: i64,
    pub wayfinder: Option<Wayfinder>,
    pub related_to: Vec<Id>,
    pub created_by: String,
    pub resolution_entry: Option<Id>,
    pub archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Ticket {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: Id,
        project_id: Id,
        slug: Slug,
        title: impl Into<String>,
        body: impl Into<String>,
        priority: Priority,
        size: Option<Size>,
        parent_id: Option<Id>,
        plan_id: Option<Id>,
        tags: Vec<String>,
        note: impl Into<String>,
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
        let note = normalize_optional(note.into(), "note", 200)?;
        let tags = normalize_tags(tags)?;
        Ok(Self {
            id,
            project_id,
            slug,
            title,
            body,
            status: Status::Open,
            priority,
            size,
            parent_id,
            plan_id,
            depends_on: Vec::new(),
            tags,
            note,
            resolution: String::new(),
            assignee: String::new(),
            due_date: None,
            external_ref: String::new(),
            position: 0,
            wayfinder: None,
            related_to: Vec::new(),
            created_by: String::new(),
            resolution_entry: None,
            archived: false,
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

    pub fn set_priority(&mut self, priority: Priority, now: DateTime<Utc>) {
        self.priority = priority;
        self.updated_at = now;
    }

    pub fn set_size(&mut self, size: Option<Size>, now: DateTime<Utc>) {
        self.size = size;
        self.updated_at = now;
    }

    pub fn set_note(&mut self, note: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.note = normalize_optional(note.into(), "note", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_tags(&mut self, tags: Vec<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.tags = normalize_tags(tags)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_slug(&mut self, slug: Slug, now: DateTime<Utc>) {
        self.slug = slug;
        self.updated_at = now;
    }

    pub fn set_related_to(&mut self, related_to: Vec<Id>, now: DateTime<Utc>) {
        let mut unique = Vec::new();
        for id in related_to {
            if id != self.id && !unique.contains(&id) {
                unique.push(id);
            }
        }
        self.related_to = unique;
        self.updated_at = now;
    }

    pub fn set_parent(&mut self, parent_id: Option<Id>, now: DateTime<Utc>) {
        self.parent_id = parent_id;
        self.updated_at = now;
    }

    pub fn set_plan(&mut self, plan_id: Option<Id>, now: DateTime<Utc>) {
        self.plan_id = plan_id;
        self.updated_at = now;
    }

    pub fn set_depends_on(&mut self, depends_on: Vec<Id>, now: DateTime<Utc>) {
        let mut unique = Vec::new();
        for id in depends_on {
            if id != self.id && !unique.contains(&id) {
                unique.push(id);
            }
        }
        self.depends_on = unique;
        self.updated_at = now;
    }

    pub fn set_assignee(
        &mut self,
        assignee: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.assignee = normalize_optional(assignee.into(), "assignee", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_external_ref(
        &mut self,
        external_ref: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.external_ref = normalize_optional(external_ref.into(), "external_ref", 200)?;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_due_date(&mut self, due_date: Option<DateTime<Utc>>, now: DateTime<Utc>) {
        self.due_date = due_date;
        self.updated_at = now;
    }

    pub fn set_wayfinder(&mut self, wayfinder: Option<Wayfinder>, now: DateTime<Utc>) {
        self.wayfinder = wayfinder;
        self.updated_at = now;
    }

    pub fn set_status(&mut self, status: Status, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status == Status::Cancelled && status != Status::Cancelled {
            return Err(DomainError::Conflict(
                "a cancelled ticket cannot be reopened".to_string(),
            ));
        }
        if self.status == status {
            return Ok(());
        }
        if self.status.is_terminal() && !status.is_terminal() {
            self.resolution.clear();
            self.resolution_entry = None;
        }
        self.status = status;
        self.updated_at = now;
        Ok(())
    }

    pub fn resolve(&mut self, answer: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.close(answer, Status::Done, now)
    }

    pub fn set_resolution_entry(&mut self, entry: Id, now: DateTime<Utc>) {
        self.resolution_entry = Some(entry);
        self.updated_at = now;
    }

    pub fn cancel(&mut self, answer: impl Into<String>, now: DateTime<Utc>) -> DomainResult<()> {
        self.close(answer, Status::Cancelled, now)
    }

    fn close(
        &mut self,
        answer: impl Into<String>,
        status: Status,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.resolution = normalize_text(answer.into(), "resolution", 300)?;
        self.status = status;
        self.updated_at = now;
        Ok(())
    }

    pub fn set_archived(&mut self, archived: bool, now: DateTime<Utc>) {
        self.archived = archived;
        self.updated_at = now;
    }

    pub fn progress(&self, children: &[Ticket]) -> (usize, usize) {
        let live: Vec<&Ticket> = children
            .iter()
            .filter(|child| child.status != Status::Cancelled)
            .collect();
        let done = live
            .iter()
            .filter(|child| child.status == Status::Done)
            .count();
        (done, live.len())
    }
}

#[derive(Clone, Debug, Default)]
pub struct TicketFilter {
    pub statuses: Vec<Status>,
    pub parent_id: Option<Id>,
    pub plan_id: Option<Id>,
    pub tags: Vec<String>,
    pub query: Option<String>,
    pub assignee: Option<String>,
    pub priority: Option<Priority>,
    pub include_archived: bool,
    pub only_archived: bool,
}

impl TicketFilter {
    pub fn matches(&self, ticket: &Ticket) -> bool {
        if self.only_archived && !ticket.archived {
            return false;
        }
        if !self.include_archived && !self.only_archived && ticket.archived {
            return false;
        }
        if let Some(priority) = self.priority
            && ticket.priority != priority
        {
            return false;
        }
        if !self.statuses.is_empty() && !self.statuses.contains(&ticket.status) {
            return false;
        }
        if let Some(parent) = &self.parent_id
            && ticket.parent_id.as_ref() != Some(parent)
        {
            return false;
        }
        if let Some(plan) = &self.plan_id
            && ticket.plan_id.as_ref() != Some(plan)
        {
            return false;
        }
        if let Some(assignee) = &self.assignee
            && ticket.assignee.to_lowercase() != assignee.trim().to_lowercase()
        {
            return false;
        }
        if !has_tags(&ticket.tags, &self.tags) {
            return false;
        }
        if let Some(query) = &self.query {
            let needle = query.to_lowercase();
            let haystack =
                format!("{} {} {}", ticket.title, ticket.body, ticket.note).to_lowercase();
            if !haystack.contains(&needle) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap()
    }

    fn ticket() -> Ticket {
        Ticket::create(
            Id::new("t1"),
            Id::new("p1"),
            Slug::parse("ticket-one").unwrap(),
            "Ticket one",
            "Body",
            Priority::High,
            Some(Size::Three),
            None,
            None,
            vec!["bug".to_string()],
            "where it stands",
            now(),
        )
        .unwrap()
    }

    #[test]
    fn cancelled_cannot_reopen() {
        let mut ticket = ticket();
        ticket.set_status(Status::Cancelled, now()).unwrap();
        assert!(ticket.set_status(Status::Open, now()).is_err());
    }

    #[test]
    fn resolve_finishes_ticket() {
        let mut ticket = ticket();
        ticket.resolve("done", now()).unwrap();
        assert_eq!(ticket.status, Status::Done);
        assert_eq!(ticket.resolution, "done");
    }

    #[test]
    fn filter_matches_note() {
        let ticket = ticket();
        let filter = TicketFilter {
            query: Some("stands".to_string()),
            ..TicketFilter::default()
        };
        assert!(filter.matches(&ticket));
    }
}
