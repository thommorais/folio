use folio_domain::{
    DomainError, DomainResult, Entry, EntryFilter, EntryKind, Knowledge, Slug, Ticket, TicketFilter,
    classification::PINNED,
};

use crate::{Folio, KnowledgeFilter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pinned {
    pub kind: &'static str,
    pub id: String,
    pub slug: String,
    pub title: String,
}

impl From<&Ticket> for Pinned {
    fn from(ticket: &Ticket) -> Self {
        Pinned {
            kind: "ticket",
            id: ticket.id.to_string(),
            slug: ticket.slug.to_string(),
            title: ticket.title.clone(),
        }
    }
}

impl From<&Entry> for Pinned {
    fn from(entry: &Entry) -> Self {
        Pinned {
            kind: entry.kind.as_str(),
            id: entry.id.to_string(),
            slug: entry.slug.as_ref().map(Slug::to_string).unwrap_or_default(),
            title: entry.title.clone(),
        }
    }
}

impl From<&Knowledge> for Pinned {
    fn from(note: &Knowledge) -> Self {
        Pinned {
            kind: "knowledge",
            id: note.id.to_string(),
            slug: note.slug.to_string(),
            title: note.title.clone(),
        }
    }
}

fn retagged(tags: &[String], pinned: bool) -> Vec<String> {
    let mut next: Vec<String> = tags.iter().filter(|tag| *tag != PINNED).cloned().collect();
    if pinned {
        next.push(PINNED.to_string());
    }
    next
}

fn found<T>(looked_up: DomainResult<T>) -> DomainResult<Option<T>> {
    match looked_up {
        Ok(record) => Ok(Some(record)),
        Err(DomainError::NotFound(_) | DomainError::Invalid { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}

enum Record {
    Ticket(Box<Ticket>),
    Doc(Box<Entry>),
    Knowledge(Box<Knowledge>),
}

impl Record {
    fn is_pinned(&self) -> bool {
        let tags = match self {
            Record::Ticket(ticket) => &ticket.tags,
            Record::Doc(doc) => &doc.tags,
            Record::Knowledge(note) => &note.tags,
        };
        tags.iter().any(|tag| tag == PINNED)
    }
}

impl Folio {
    pub fn set_pinned(
        &self,
        project_ref: &str,
        reference: &str,
        kind: Option<&str>,
        pinned: bool,
    ) -> DomainResult<Pinned> {
        let project = self.project(project_ref)?;
        let now = self.clock.now();
        let wanted = |name: &str| kind.is_none_or(|kind| kind == name);
        let eligible = |archived: bool| !pinned || !archived;
        let mut matches = Vec::new();
        if wanted("ticket")
            && let Some(ticket) = found(self.ticket(&project, reference))?
            && eligible(ticket.audit.archived)
        {
            matches.push(Record::Ticket(Box::new(ticket)));
        }
        if wanted("doc")
            && let Some(doc) = found(if pinned {
                self.entry_of_kind(&project, EntryKind::Doc, reference)
            } else {
                self.entry_by_ref(&project, reference)
            })?
            && eligible(doc.audit.archived)
        {
            matches.push(Record::Doc(Box::new(doc)));
        }
        if wanted("knowledge")
            && let Some(note) = found(self.knowledge_by_ref(reference))?
            && eligible(note.audit.archived)
        {
            matches.push(Record::Knowledge(Box::new(note)));
        }
        if !pinned && matches.iter().any(Record::is_pinned) {
            matches.retain(Record::is_pinned);
        }
        if matches.len() > 1 {
            return Err(DomainError::Conflict(format!(
                "{reference} names more than one record; add --kind ticket, doc or knowledge"
            )));
        }
        match matches.pop() {
            Some(Record::Ticket(mut ticket)) => {
                ticket.set_tags(retagged(&ticket.tags, pinned), now)?;
                self.tickets.put(self.stamped(&mut *ticket))?;
                Ok(Pinned::from(&*ticket))
            }
            Some(Record::Doc(mut doc)) => {
                doc.set_tags(retagged(&doc.tags, pinned), now)?;
                self.entries.put(self.stamped(&mut *doc))?;
                Ok(Pinned::from(&*doc))
            }
            Some(Record::Knowledge(mut note)) => {
                note.set_tags(retagged(&note.tags, pinned), now)?;
                self.knowledge.put(self.stamped(&mut *note))?;
                Ok(Pinned::from(&*note))
            }
            None => Err(DomainError::NotFound(format!("record {reference}"))),
        }
    }

    pub fn pinned(&self, project_ref: &str) -> DomainResult<Vec<Pinned>> {
        let tags = vec![PINNED.to_string()];
        let tickets = self.list_tickets(
            project_ref,
            &TicketFilter {
                tags: tags.clone(),
                ..Default::default()
            },
        )?;
        let entries = self.list_entries(
            project_ref,
            &EntryFilter {
                tags: tags.clone(),
                ..Default::default()
            },
        )?;
        let notes = self.list_knowledge(&KnowledgeFilter {
            tags,
            ..Default::default()
        })?;
        Ok(tickets
            .iter()
            .map(Pinned::from)
            .chain(entries.iter().map(Pinned::from))
            .chain(notes.iter().map(Pinned::from))
            .collect())
    }
}
