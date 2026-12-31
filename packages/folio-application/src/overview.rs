use std::cmp::Reverse;
use std::collections::HashMap;

use folio_domain::{
    DomainResult, Entry, EntryKind, Id, Project, Startable, Status, Ticket, startable,
};

use crate::Folio;

pub const NEXT: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

impl Progress {
    pub(crate) fn of<'a>(tickets: impl IntoIterator<Item = &'a Ticket>) -> Self {
        let mut progress = Self::default();
        for ticket in tickets {
            progress.done += usize::from(ticket.status == Status::Done);
            progress.total += usize::from(ticket.status != Status::Cancelled);
        }
        progress
    }
}

#[derive(Clone, Debug)]
pub struct Underway {
    pub ticket: Ticket,
    pub state: String,
}

#[derive(Clone, Debug)]
pub struct Held {
    pub ticket: Ticket,
    pub blockers: Vec<Ticket>,
}

#[derive(Clone, Debug)]
pub struct Feature {
    pub ticket: Ticket,
    pub progress: Progress,
}

#[derive(Clone, Debug)]
pub struct Overview {
    pub project: Project,
    pub progress: Progress,
    pub in_progress: Vec<Underway>,
    pub blocked: Vec<Held>,
    pub features: Vec<Feature>,
    pub can_start: usize,
    pub next: Vec<Startable>,
}

pub fn first_prose_line(body: &str) -> &str {
    body.lines()
        .find(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .unwrap_or_default()
        .trim()
}

impl Folio {
    pub fn overview(&self, project_ref: &str) -> DomainResult<Overview> {
        let project = self.project(project_ref)?;
        let mut tickets = self.tickets.list(&project.id)?;
        tickets.retain(|ticket| !ticket.audit.archived);
        tickets
            .sort_by_cached_key(|ticket| (Reverse(ticket.priority), ticket.title.to_lowercase()));
        let handoffs = latest_handoffs(self.entries.list(&project.id)?);
        let unfinished: HashMap<&Id, &Ticket> = tickets
            .iter()
            .filter(|ticket| !ticket.status.is_terminal())
            .map(|ticket| (&ticket.id, ticket))
            .collect();
        let mut children: HashMap<&Id, Vec<&Ticket>> = HashMap::new();
        for ticket in &tickets {
            if let Some(parent) = &ticket.parent_id {
                children.entry(parent).or_default().push(ticket);
            }
        }
        let mut in_progress = Vec::new();
        let mut blocked = Vec::new();
        let mut features = Vec::new();
        for ticket in tickets.iter().filter(|ticket| !ticket.status.is_terminal()) {
            if ticket.status == Status::InProgress {
                let state = if ticket.note.is_empty() {
                    handoffs
                        .get(&ticket.id)
                        .map_or("", |handoff| first_prose_line(&handoff.body))
                } else {
                    &ticket.note
                };
                in_progress.push(Underway {
                    ticket: ticket.clone(),
                    state: state.to_string(),
                });
            }
            let blockers: Vec<Ticket> = ticket
                .depends_on
                .iter()
                .filter_map(|id| unfinished.get(id).copied().cloned())
                .collect();
            if ticket.status == Status::Blocked || !blockers.is_empty() {
                blocked.push(Held {
                    ticket: ticket.clone(),
                    blockers,
                });
            }
            if let Some(children) = children.get(&ticket.id) {
                features.push(Feature {
                    ticket: ticket.clone(),
                    progress: Progress::of(children.iter().copied()),
                });
            }
        }
        let mut next = startable(&tickets, None);
        let can_start = next.len();
        next.truncate(NEXT);
        Ok(Overview {
            progress: Progress::of(&tickets),
            in_progress,
            blocked,
            features,
            can_start,
            next,
            project,
        })
    }
}

fn latest_handoffs(entries: Vec<Entry>) -> HashMap<Id, Entry> {
    let mut latest: HashMap<Id, Entry> = HashMap::new();
    for entry in entries {
        if entry.kind != EntryKind::Handoff || entry.audit.archived {
            continue;
        }
        let Some(ticket) = entry.ticket_id.clone() else {
            continue;
        };
        let rank = |entry: &Entry| (!entry.is_draft(), entry.created_at);
        if latest
            .get(&ticket)
            .is_none_or(|known| rank(&entry) > rank(known))
        {
            latest.insert(ticket, entry);
        }
    }
    latest
}
