use std::collections::BTreeMap;

use folio_domain::{DomainError, DomainResult, Entry, EntryKind, Status, Ticket, TicketFilter};

use crate::{Folio, NewTicket, TicketUpdate};

impl Folio {
    pub fn create_ticket(&self, project_ref: &str, input: NewTicket) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let base = folio_domain::Slug::from_title(&input.title)?;
        let slug = self.unique_ticket_slug(&project, base)?;
        let parent_id = match input.parent.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let plan_id = match input.plan.as_deref() {
            Some(reference) => Some(self.plan(&project, reference)?.id),
            None => None,
        };
        let now = self.clock.now();
        let ticket = Ticket::create(
            self.ids.next(),
            project.id,
            slug,
            input.title,
            input.body,
            input.priority,
            input.size,
            parent_id,
            plan_id,
            input.tags,
            input.note,
            now,
        )?;
        self.tickets.put(&ticket)?;
        Ok(ticket)
    }

    pub fn list_tickets(
        &self,
        project_ref: &str,
        filter: &TicketFilter,
    ) -> DomainResult<Vec<Ticket>> {
        let project = self.project(project_ref)?;
        let mut tickets = self.tickets.list(&project.id)?;
        tickets.retain(|ticket| filter.matches(ticket));
        tickets.sort_by(|left, right| {
            status_rank(left.status)
                .cmp(&status_rank(right.status))
                .then(priority_rank(right.priority).cmp(&priority_rank(left.priority)))
                .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
        });
        Ok(tickets)
    }

    pub fn get_ticket(&self, project_ref: &str, reference: &str) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        self.ticket(&project, reference)
    }

    pub fn update_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        update: TicketUpdate,
    ) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let mut ticket = self.ticket(&project, reference)?;
        if let Some(expected) = update.expected_updated_at
            && ticket.updated_at != expected
        {
            return Err(DomainError::Conflict(format!(
                "ticket changed at {}",
                ticket.updated_at.to_rfc3339()
            )));
        }
        let now = self.clock.now();
        if let Some(title) = update.title {
            ticket.set_title(title, now)?;
        }
        if let Some(body) = update.body {
            ticket.set_body(body, now)?;
        }
        if let Some(priority) = update.priority {
            ticket.set_priority(priority, now);
        }
        if let Some(size) = update.size {
            ticket.set_size(Some(size), now);
        }
        if let Some(note) = update.note {
            ticket.set_note(note, now)?;
        }
        if let Some(tags) = update.tags {
            ticket.set_tags(tags, now)?;
        }
        if let Some(parent) = update.parent {
            let id = match parent {
                Some(reference) => Some(self.ticket(&project, &reference)?.id),
                None => None,
            };
            ticket.set_parent(id, now);
        }
        if let Some(plan) = update.plan {
            let id = match plan {
                Some(reference) => Some(self.plan(&project, &reference)?.id),
                None => None,
            };
            ticket.set_plan(id, now);
        }
        if let Some(archived) = update.archived {
            ticket.set_archived(archived, now);
        }
        self.tickets.put(&ticket)?;
        Ok(ticket)
    }

    pub fn set_ticket_status(
        &self,
        project_ref: &str,
        reference: &str,
        status: Status,
    ) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let mut ticket = self.ticket(&project, reference)?;
        ticket.set_status(status, self.clock.now())?;
        self.tickets.put(&ticket)?;
        Ok(ticket)
    }

    pub fn resolve_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        answer: &str,
        detail: Option<&str>,
    ) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let mut ticket = self.ticket(&project, reference)?;
        if ticket.status == Status::Cancelled {
            return Err(DomainError::Conflict(
                "a cancelled ticket cannot be resolved".to_string(),
            ));
        }
        let now = self.clock.now();
        ticket.resolve(answer, now)?;
        if let Some(detail) = detail {
            let body = detail.trim();
            if !body.is_empty() {
                let entry = Entry::create(
                    self.ids.next(),
                    project.id.clone(),
                    Some(ticket.id.clone()),
                    None,
                    EntryKind::Resolution,
                    None,
                    "",
                    body,
                    Vec::new(),
                    BTreeMap::new(),
                    now,
                )?;
                self.entries.put(&entry)?;
            }
        }
        self.tickets.put(&ticket)?;
        Ok(ticket)
    }

    pub fn ticket_children(
        &self,
        project_ref: &str,
        reference: &str,
        include_terminal: bool,
    ) -> DomainResult<Vec<Ticket>> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, reference)?;
        let mut children = self.tickets.list(&project.id)?;
        children.retain(|child| {
            child.parent_id.as_ref() == Some(&ticket.id)
                && (include_terminal || !child.status.is_terminal())
        });
        children.sort_by(|left, right| {
            status_rank(left.status)
                .cmp(&status_rank(right.status))
                .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
        });
        Ok(children)
    }
}

fn status_rank(status: Status) -> u8 {
    match status {
        Status::InProgress => 0,
        Status::Pending => 1,
        Status::Blocked => 2,
        Status::Open => 3,
        Status::Done => 4,
        Status::Cancelled => 5,
    }
}

fn priority_rank(priority: folio_domain::Priority) -> u8 {
    match priority {
        folio_domain::Priority::High => 3,
        folio_domain::Priority::Medium => 2,
        folio_domain::Priority::Low => 1,
    }
}
