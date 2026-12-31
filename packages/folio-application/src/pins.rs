use folio_domain::{
    DomainError, DomainResult, Entry, EntryFilter, EntryKind, Knowledge, Project, Slug, Ticket,
    TicketFilter, classification::PINNED,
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

fn untagged(tags: &[String]) -> Vec<String> {
    tags.iter().filter(|tag| *tag != PINNED).cloned().collect()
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
    fn tags(&self) -> &[String] {
        match self {
            Record::Ticket(ticket) => &ticket.tags,
            Record::Doc(doc) => &doc.tags,
            Record::Knowledge(note) => &note.tags,
        }
    }

    fn is_pinned(&self) -> bool {
        self.tags().iter().any(|tag| tag == PINNED)
    }

    fn is_archived(&self) -> bool {
        match self {
            Record::Ticket(ticket) => ticket.audit.archived,
            Record::Doc(doc) => doc.audit.archived,
            Record::Knowledge(note) => note.audit.archived,
        }
    }
}

fn single(mut records: Vec<Record>, reference: &str) -> DomainResult<Record> {
    if records.len() > 1 {
        return Err(DomainError::Conflict(format!(
            "{reference} names more than one record; add --kind ticket, doc or knowledge"
        )));
    }
    records
        .pop()
        .ok_or_else(|| DomainError::NotFound(format!("record {reference}")))
}

impl Folio {
    pub fn pin(
        &self,
        project_ref: &str,
        reference: &str,
        kind: Option<&str>,
    ) -> DomainResult<Pinned> {
        let project = self.project(project_ref)?;
        let doc = self.entry_of_kind(&project, EntryKind::Doc, reference);
        let mut records = self.named(&project, reference, kind, doc)?;
        records.retain(|record| !record.is_archived());
        let record = single(records, reference)?;
        let mut tags = untagged(record.tags());
        tags.push(PINNED.to_string());
        self.retag(record, tags)
    }

    pub fn unpin(
        &self,
        project_ref: &str,
        reference: &str,
        kind: Option<&str>,
    ) -> DomainResult<Pinned> {
        let project = self.project(project_ref)?;
        let entry = self.entry_by_ref(&project, reference);
        let mut records = self.named(&project, reference, kind, entry)?;
        if records.iter().any(Record::is_pinned) {
            records.retain(Record::is_pinned);
        }
        let record = single(records, reference)?;
        let tags = untagged(record.tags());
        self.retag(record, tags)
    }

    fn named(
        &self,
        project: &Project,
        reference: &str,
        kind: Option<&str>,
        entry: DomainResult<Entry>,
    ) -> DomainResult<Vec<Record>> {
        let ticket = found(self.ticket(project, reference))?;
        let note = found(self.knowledge_by_ref(reference))?;
        let records = [
            (
                "ticket",
                ticket.map(|ticket| Record::Ticket(Box::new(ticket))),
            ),
            ("doc", found(entry)?.map(|doc| Record::Doc(Box::new(doc)))),
            (
                "knowledge",
                note.map(|note| Record::Knowledge(Box::new(note))),
            ),
        ];
        Ok(records
            .into_iter()
            .filter(|(name, _)| kind.is_none_or(|kind| kind == *name))
            .filter_map(|(_, record)| record)
            .collect())
    }

    fn retag(&self, record: Record, tags: Vec<String>) -> DomainResult<Pinned> {
        let now = self.clock.now();
        match record {
            Record::Ticket(mut ticket) => {
                ticket.set_tags(tags, now)?;
                self.tickets.put(self.stamped(&mut *ticket))?;
                Ok(Pinned::from(&*ticket))
            }
            Record::Doc(mut doc) => {
                doc.set_tags(tags, now)?;
                self.entries.put(self.stamped(&mut *doc))?;
                Ok(Pinned::from(&*doc))
            }
            Record::Knowledge(mut note) => {
                note.set_tags(tags, now)?;
                self.knowledge.put(self.stamped(&mut *note))?;
                Ok(Pinned::from(&*note))
            }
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
