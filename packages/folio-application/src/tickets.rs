use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{DateTime, Utc};
use folio_domain::{
    DomainError, DomainResult, Entry, EntryKind, Id, Project, Slug, Status, Ticket, TicketEvent,
    TicketEventKind, TicketFilter, VerifyRun,
};

use crate::{Folio, NewTicket, TicketUpdate};

impl Folio {
    pub fn create_ticket(&self, project_ref: &str, input: NewTicket) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let slug = match input.slug.as_deref() {
            Some(value) => {
                let slug = Slug::parse(value)?;
                if self.raw.tickets.by_slug(&project.id, &slug)?.is_some() {
                    return Err(DomainError::Conflict(format!("ticket {slug} exists")));
                }
                slug
            }
            None => self.unique_ticket_slug(&project, Slug::from_title(&input.title)?)?,
        };
        let parent_id = match input.parent.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let plan_id = match input.plan.as_deref() {
            Some(reference) => Some(self.plan(&project, reference)?.id),
            None => None,
        };
        let depends_on = self.ticket_ids(&project, &input.depends_on)?;
        let now = self.clock.now();
        let mut ticket = Ticket::create(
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
        ticket.set_assignee(input.assignee, now)?;
        ticket.set_external_ref(input.external_ref, now)?;
        ticket.set_due_date(input.due_date, now);
        ticket.set_wayfinder(input.wayfinder, now);
        ticket.set_depends_on(depends_on, now);
        if let Some(status) = input.status {
            ticket.set_status(status, now)?;
        }
        self.tickets.put(self.stamped(&mut ticket))?;
        self.record_ticket_event(
            &ticket,
            TicketEventKind::Created,
            "",
            ticket.slug.as_str(),
            BTreeMap::new(),
        )?;
        Ok(ticket)
    }

    pub fn list_tickets(
        &self,
        project_ref: &str,
        filter: &TicketFilter,
    ) -> DomainResult<Vec<Ticket>> {
        let project = self.project(project_ref)?;
        let mut tickets = self.raw.tickets.list(&project.id)?;
        tickets.retain(|ticket| filter.matches(ticket));
        tickets.sort_by(|left, right| {
            status_rank(left.status)
                .cmp(&status_rank(right.status))
                .then(priority_rank(right.priority).cmp(&priority_rank(left.priority)))
                .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
        });
        Ok(tickets)
    }

    pub fn latest_verify_runs(&self, project_ref: &str) -> DomainResult<HashMap<Id, VerifyRun>> {
        let project = self.project(project_ref)?;
        let mut latest: HashMap<Id, VerifyRun> = HashMap::new();
        for entry in self.raw.entries.list(&project.id)? {
            let (Some(run), Some(ticket)) = (entry.verify_run(), entry.ticket_id) else {
                continue;
            };
            if entry.audit.archived || latest.get(&ticket).is_some_and(|seen| seen.at >= run.at) {
                continue;
            }
            latest.insert(ticket, run);
        }
        Ok(latest)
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
        let before = ticket.clone();
        if let Some(expected) = update.expected_updated_at
            && ticket.updated_at != expected
        {
            return Err(DomainError::Conflict(format!(
                "ticket changed at {}",
                ticket.updated_at.to_rfc3339()
            )));
        }
        let now = self.clock.now();
        if let Some(slug) = update.slug {
            let slug = Slug::parse(&slug)?;
            if let Some(other) = self.raw.tickets.by_slug(&project.id, &slug)?
                && other.id != ticket.id
            {
                return Err(DomainError::Conflict(format!("ticket {slug} exists")));
            }
            ticket.set_slug(slug, now);
        }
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
            if let Some(id) = &id {
                self.refuse_cycle(
                    &project,
                    &ticket.id,
                    std::slice::from_ref(id),
                    "parent",
                    |t| t.parent_id.iter().cloned().collect(),
                )?;
            }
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
            crate::set_archived(&mut ticket, archived, &self.actor, now)?;
        }
        if let Some(assignee) = update.assignee {
            ticket.set_assignee(assignee, now)?;
        }
        if let Some(due_date) = update.due_date {
            ticket.set_due_date(due_date, now);
        }
        if let Some(external_ref) = update.external_ref {
            ticket.set_external_ref(external_ref, now)?;
        }
        if let Some(wayfinder) = update.wayfinder {
            ticket.set_wayfinder(wayfinder, now);
        }
        if let Some(references) = update.depends_on {
            let ids = self.ticket_ids(&project, &references)?;
            self.refuse_cycle(&project, &ticket.id, &ids, "depends_on", |t| {
                t.depends_on.clone()
            })?;
            ticket.set_depends_on(ids, now);
        }
        if let Some(references) = update.related_to {
            ticket.set_related_to(self.ticket_ids(&project, &references)?, now);
        }
        self.tickets.put(self.stamped(&mut ticket))?;
        if ticket.slug != before.slug {
            self.tickets.delete(&before)?;
        }
        if ticket.note != before.note {
            self.record_ticket_event(
                &ticket,
                TicketEventKind::Note,
                before.note.as_str(),
                ticket.note.as_str(),
                BTreeMap::new(),
            )?;
        }
        if ticket.audit.archived != before.audit.archived {
            self.record_ticket_event(
                &ticket,
                if ticket.audit.archived {
                    TicketEventKind::Archived
                } else {
                    TicketEventKind::Unarchived
                },
                "",
                "",
                BTreeMap::new(),
            )?;
        }
        let mut changed = Vec::new();
        if ticket.slug != before.slug {
            changed.push("slug");
        }
        if ticket.title != before.title {
            changed.push("title");
        }
        if ticket.body != before.body {
            changed.push("body");
        }
        if ticket.priority != before.priority {
            changed.push("priority");
        }
        if ticket.size != before.size {
            changed.push("size");
        }
        if ticket.parent_id != before.parent_id {
            changed.push("parent");
        }
        if ticket.plan_id != before.plan_id {
            changed.push("plan");
        }
        if ticket.tags != before.tags {
            changed.push("tags");
        }
        if ticket.assignee != before.assignee {
            changed.push("assignee");
        }
        if ticket.due_date != before.due_date {
            changed.push("due_date");
        }
        if ticket.external_ref != before.external_ref {
            changed.push("external_ref");
        }
        if ticket.wayfinder != before.wayfinder {
            changed.push("wayfinder");
        }
        if ticket.depends_on != before.depends_on {
            changed.push("depends_on");
        }
        if ticket.related_to != before.related_to {
            changed.push("related_to");
        }
        if !changed.is_empty() {
            let mut meta = BTreeMap::new();
            meta.insert("fields".to_string(), changed.join(","));
            self.record_ticket_event(&ticket, TicketEventKind::Updated, "", "", meta)?;
        }
        Ok(ticket)
    }

    pub fn set_ticket_status(
        &self,
        project_ref: &str,
        reference: &str,
        status: Status,
    ) -> DomainResult<Ticket> {
        if status == Status::Done {
            self.check_done_gate(project_ref, reference)?;
        }
        self.put_ticket_status(project_ref, reference, status, BTreeMap::new())
    }

    pub fn force_ticket_done(
        &self,
        project_ref: &str,
        reference: &str,
        reason: &str,
    ) -> DomainResult<Ticket> {
        let meta = forced(reason)?;
        self.put_ticket_status(project_ref, reference, Status::Done, meta)
    }

    fn put_ticket_status(
        &self,
        project_ref: &str,
        reference: &str,
        status: Status,
        meta: BTreeMap<String, String>,
    ) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let mut ticket = self.ticket(&project, reference)?;
        let before = ticket.status;
        ticket.set_status(status, self.clock.now())?;
        self.tickets.put(self.stamped(&mut ticket))?;
        self.record_ticket_event(
            &ticket,
            TicketEventKind::Status,
            before.as_str(),
            ticket.status.as_str(),
            meta,
        )?;
        Ok(ticket)
    }

    pub fn check_done_gate(&self, project_ref: &str, reference: &str) -> DomainResult<()> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, reference)?;
        if !project.require_verify || ticket.status == Status::Done {
            return Ok(());
        }
        let entries: Vec<Entry> = self
            .entries
            .list(&project.id)?
            .into_iter()
            .filter(|entry| entry.ticket_id.as_ref() == Some(&ticket.id) && !entry.audit.archived)
            .collect();
        let handed_off = entries
            .iter()
            .filter(|entry| entry.kind == EntryKind::Handoff && !entry.is_draft())
            .map(|entry| entry.created_at)
            .max();
        let run = entries
            .iter()
            .filter_map(Entry::verify_run)
            .filter(|run| handed_off.is_none_or(|at| run.at > at))
            .max_by_key(|run| run.at);
        let reason = match run {
            Some(run) if run.failed > 0 => format!("verify run {} has failed checks", run.id),
            Some(run) if run.passed > 0 => return Ok(()),
            _ => "no passing verify run since the last handoff".to_string(),
        };
        Err(DomainError::Conflict(format!(
            "{reason}; run folio-verify --ticket {}, or pass --force <reason>",
            ticket.slug
        )))
    }

    pub fn resolve_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        answer: &str,
        detail: Option<&str>,
    ) -> DomainResult<Ticket> {
        self.check_done_gate(project_ref, reference)?;
        self.answer_ticket(project_ref, reference, answer, detail)
    }

    pub fn force_resolve_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        answer: &str,
        detail: Option<&str>,
        reason: &str,
    ) -> DomainResult<Ticket> {
        let meta = forced(reason)?;
        let ticket = self.answer_ticket(project_ref, reference, answer, detail)?;
        let status = ticket.status.as_str();
        self.record_ticket_event(&ticket, TicketEventKind::Status, status, status, meta)?;
        Ok(ticket)
    }

    pub(crate) fn answer_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        answer: &str,
        detail: Option<&str>,
    ) -> DomainResult<Ticket> {
        self.close_ticket(project_ref, reference, detail, |ticket, now| {
            ticket.resolve(answer, now)
        })
    }

    pub fn cancel_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        answer: &str,
        detail: Option<&str>,
    ) -> DomainResult<Ticket> {
        self.close_ticket(project_ref, reference, detail, |ticket, now| {
            ticket.cancel(answer, now)
        })
    }

    fn close_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        detail: Option<&str>,
        close: impl FnOnce(&mut Ticket, DateTime<Utc>) -> DomainResult<()>,
    ) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let mut ticket = self.ticket(&project, reference)?;
        if ticket.status == Status::Cancelled {
            return Err(DomainError::Conflict(
                "a cancelled ticket cannot be resolved".to_string(),
            ));
        }
        let now = self.clock.now();
        let before = ticket.status;
        close(&mut ticket, now)?;
        if let Some(detail) = detail {
            let body = detail.trim();
            if !body.is_empty() {
                let mut entry = Entry::create(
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
                self.entries.put(self.stamped(&mut entry))?;
                ticket.set_resolution_entry(entry.id, now);
            }
        }
        self.tickets.put(self.stamped(&mut ticket))?;
        self.record_ticket_event(
            &ticket,
            TicketEventKind::Resolved,
            before.as_str(),
            ticket.status.as_str(),
            BTreeMap::new(),
        )?;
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

    pub fn ticket_frontier(&self, project_ref: &str, reference: &str) -> DomainResult<Vec<Ticket>> {
        let project = self.project(project_ref)?;
        let parent = self.ticket(&project, reference)?;
        let tickets = self.tickets.list(&project.id)?;
        let unfinished: HashSet<Id> = tickets
            .iter()
            .filter(|ticket| !ticket.audit.archived && !ticket.status.is_terminal())
            .map(|ticket| ticket.id.clone())
            .collect();
        let mut frontier: Vec<Ticket> = tickets
            .into_iter()
            .filter(|ticket| {
                ticket.parent_id.as_ref() == Some(&parent.id)
                    && !ticket.audit.archived
                    && matches!(ticket.status, Status::Open | Status::Pending)
                    && ticket.assignee.is_empty()
                    && !ticket.depends_on.iter().any(|id| unfinished.contains(id))
            })
            .collect();
        frontier.sort_by(|left, right| {
            left.created_at
                .cmp(&right.created_at)
                .then(left.id.as_str().cmp(right.id.as_str()))
        });
        Ok(frontier)
    }

    fn ticket_ids(&self, project: &Project, references: &[String]) -> DomainResult<Vec<Id>> {
        references
            .iter()
            .map(|reference| Ok(self.ticket(project, reference)?.id))
            .collect()
    }

    fn refuse_cycle(
        &self,
        project: &Project,
        ticket: &Id,
        targets: &[Id],
        field: &'static str,
        links: impl Fn(&Ticket) -> Vec<Id>,
    ) -> DomainResult<()> {
        let edges: HashMap<Id, Vec<Id>> = self
            .tickets
            .list(&project.id)?
            .iter()
            .map(|other| (other.id.clone(), links(other)))
            .collect();
        let mut seen = HashSet::new();
        let mut queue = targets.to_vec();
        while let Some(id) = queue.pop() {
            if &id == ticket {
                return Err(DomainError::Invalid {
                    field,
                    reason: "it would make the ticket wait on or contain itself".to_string(),
                });
            }
            if seen.insert(id.clone()) {
                queue.extend(edges.get(&id).cloned().unwrap_or_default());
            }
        }
        Ok(())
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

impl Folio {
    pub(crate) fn record_ticket_event(
        &self,
        ticket: &Ticket,
        kind: TicketEventKind,
        from: &str,
        to: &str,
        meta: BTreeMap<String, String>,
    ) -> DomainResult<()> {
        let event = TicketEvent::create(
            self.ids.next(),
            ticket.project_id.clone(),
            ticket.id.clone(),
            kind,
            from,
            to,
            &self.actor,
            "cli",
            "",
            self.clock.now(),
            meta,
        );
        self.ticket_events.append(&event)
    }

    pub fn ticket_events(
        &self,
        project_ref: &str,
        reference: &str,
    ) -> DomainResult<Vec<TicketEvent>> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, reference)?;
        let mut events = self.ticket_events.list(&project.id, &ticket.id)?;
        events.sort_by_key(|event| event.at);
        Ok(events)
    }
}

fn forced(reason: &str) -> DomainResult<BTreeMap<String, String>> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(DomainError::Required { field: "reason" });
    }
    Ok(BTreeMap::from([("forced".to_string(), reason.to_string())]))
}
