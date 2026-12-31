use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::project::{has_tags, normalize_optional, normalize_tags, normalize_text};
use crate::ticket_event::{TicketEvent, TicketEventKind};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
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

    pub fn is_question(self) -> bool {
        matches!(
            self,
            Wayfinder::Research | Wayfinder::Prototype | Wayfinder::Grilling
        )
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
    pub started_at: Option<DateTime<Utc>>,
    pub closed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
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
            started_at: None,
            closed_at: None,
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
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
        self.stamp_lifecycle(now);
        self.updated_at = now;
        Ok(())
    }

    pub fn backfill(&mut self, events: &[TicketEvent]) -> bool {
        let mut events: Vec<&TicketEvent> = events.iter().collect();
        events.sort_by_key(|event| event.at);
        let moves = || {
            events.iter().filter(|event| {
                matches!(
                    event.kind,
                    TicketEventKind::Status | TicketEventKind::Resolved
                )
            })
        };
        let before = (
            self.started_at,
            self.closed_at,
            self.audit.archived_at,
            self.audit.archived_by.clone(),
        );
        if self.started_at.is_none() {
            self.started_at = moves()
                .find(|event| event.to == Status::InProgress.as_str())
                .map(|event| event.at);
        }
        if self.closed_at.is_none() && self.status.is_terminal() {
            self.closed_at = moves()
                .rfind(|event| event.to == self.status.as_str())
                .map(|event| event.at);
        }
        if self.audit.archived && self.audit.archived_at.is_none() {
            let archive = events
                .iter()
                .rfind(|event| event.kind == TicketEventKind::Archived);
            if let Some(archive) = archive {
                self.audit.archived_at = Some(archive.at);
                if self.audit.archived_by.is_empty() {
                    self.audit.archived_by = archive.actor.trim().to_string();
                }
            }
        }
        before
            != (
                self.started_at,
                self.closed_at,
                self.audit.archived_at,
                self.audit.archived_by.clone(),
            )
    }

    fn stamp_lifecycle(&mut self, now: DateTime<Utc>) {
        if self.status == Status::InProgress && self.started_at.is_none() {
            self.started_at = Some(now);
        }
        if self.status.is_terminal() {
            self.closed_at.get_or_insert(now);
        } else {
            self.closed_at = None;
        }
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
        self.stamp_lifecycle(now);
        self.updated_at = now;
        Ok(())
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
    pub deleted: bool,
}

impl TicketFilter {
    pub fn matches(&self, ticket: &Ticket) -> bool {
        if ticket.audit.is_deleted() != self.deleted {
            return false;
        }
        if !self.deleted && self.only_archived && !ticket.audit.archived {
            return false;
        }
        if !self.deleted && !self.include_archived && !self.only_archived && ticket.audit.archived {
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

crate::audited!(Ticket);

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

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

    fn event(kind: TicketEventKind, to: &str, actor: &str, hour: u32) -> TicketEvent {
        TicketEvent {
            id: Id::new(format!("e{hour}")),
            project_id: Id::new("p1"),
            ticket_id: Id::new("t1"),
            kind,
            from: String::new(),
            to: to.to_string(),
            actor: actor.to_string(),
            source: "cli".to_string(),
            agent: String::new(),
            at: at(hour),
            meta: BTreeMap::new(),
        }
    }

    fn old(status: Status, archived: bool) -> Ticket {
        let mut ticket = ticket();
        ticket.status = status;
        ticket.audit.archived = archived;
        ticket
    }

    #[test]
    fn backfills_times_from_status_history() {
        let mut ticket = old(Status::Done, false);
        let events = [
            event(TicketEventKind::Status, "in_progress", "ann", 3),
            event(TicketEventKind::Status, "open", "ann", 4),
            event(TicketEventKind::Status, "in_progress", "ann", 5),
            event(TicketEventKind::Status, "done", "ann", 6),
            event(TicketEventKind::Status, "in_progress", "ann", 7),
            event(TicketEventKind::Resolved, "done", "ann", 8),
        ];

        assert!(ticket.backfill(&events));

        assert_eq!(ticket.started_at, Some(at(3)));
        assert_eq!(ticket.closed_at, Some(at(8)));
        assert_eq!(ticket.updated_at, now());
    }

    #[test]
    fn backfills_the_last_archive_and_its_actor() {
        let mut ticket = old(Status::Open, true);
        let events = [
            event(TicketEventKind::Archived, "", "ann", 3),
            event(TicketEventKind::Unarchived, "", "bob", 4),
            event(TicketEventKind::Archived, "", "bob", 5),
        ];

        assert!(ticket.backfill(&events));

        assert_eq!(ticket.audit.archived_at, Some(at(5)));
        assert_eq!(ticket.audit.archived_by, "bob");
        assert_eq!(ticket.closed_at, None);
    }

    #[test]
    fn backfill_leaves_fields_empty_without_a_matching_event() {
        let mut ticket = old(Status::Cancelled, true);
        let events = [event(TicketEventKind::Status, "done", "ann", 3)];

        assert!(!ticket.backfill(&events));

        assert_eq!(ticket.started_at, None);
        assert_eq!(ticket.closed_at, None);
        assert_eq!(ticket.audit.archived_at, None);
    }

    #[test]
    fn backfill_keeps_values_that_are_set() {
        let mut ticket = old(Status::Done, true);
        ticket.started_at = Some(at(1));
        ticket.closed_at = Some(at(2));
        ticket.audit.archived_at = Some(at(2));
        ticket.audit.archived_by = "carol".to_string();
        let events = [
            event(TicketEventKind::Status, "in_progress", "ann", 3),
            event(TicketEventKind::Status, "done", "ann", 4),
            event(TicketEventKind::Archived, "", "ann", 5),
        ];

        assert!(!ticket.backfill(&events));

        assert_eq!(ticket.started_at, Some(at(1)));
        assert_eq!(ticket.closed_at, Some(at(2)));
        assert_eq!(ticket.audit.archived_by, "carol");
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

    fn at(hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 4, hour, 0, 0).unwrap()
    }

    #[test]
    fn a_new_ticket_has_no_lifecycle_times() {
        let ticket = ticket();
        assert_eq!(ticket.started_at, None);
        assert_eq!(ticket.closed_at, None);
    }

    #[test]
    fn started_at_keeps_the_first_move_to_in_progress() {
        let mut ticket = ticket();
        ticket.set_status(Status::InProgress, at(1)).unwrap();
        ticket.set_status(Status::Open, at(2)).unwrap();
        ticket.set_status(Status::InProgress, at(3)).unwrap();
        assert_eq!(ticket.started_at, Some(at(1)));
    }

    #[test]
    fn closed_at_is_set_when_the_ticket_is_done() {
        let mut ticket = ticket();
        ticket.set_status(Status::Done, at(1)).unwrap();
        assert_eq!(ticket.closed_at, Some(at(1)));
    }

    #[test]
    fn resolve_and_cancel_set_closed_at() {
        let mut resolved = ticket();
        resolved.resolve("done", at(1)).unwrap();
        assert_eq!(resolved.closed_at, Some(at(1)));

        let mut cancelled = ticket();
        cancelled.cancel("dropped", at(2)).unwrap();
        assert_eq!(cancelled.closed_at, Some(at(2)));
    }

    #[test]
    fn reopening_a_done_ticket_clears_closed_at() {
        let mut ticket = ticket();
        ticket.set_status(Status::Done, at(1)).unwrap();
        ticket.set_status(Status::InProgress, at(2)).unwrap();
        assert_eq!(ticket.closed_at, None);
    }

    #[test]
    fn closing_again_keeps_the_first_close_time() {
        let mut ticket = ticket();
        ticket.set_status(Status::Done, at(1)).unwrap();
        ticket.set_status(Status::Cancelled, at(2)).unwrap();
        assert_eq!(ticket.closed_at, Some(at(1)));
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
