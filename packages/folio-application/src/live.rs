use std::sync::Arc;

use folio_domain::audit::Audited;
use folio_domain::{
    DomainError, DomainResult, Entry, EntryKind, Id, Knowledge, Plan, Project, Slug, Ticket,
};

use crate::ports::{EntryStore, KnowledgeStore, PlanStore, ProjectStore, TicketStore};

pub(crate) struct Live<S: ?Sized>(pub(crate) Arc<S>);

fn found<T: Audited>(record: T, what: &str, id: &Id) -> DomainResult<T> {
    if record.audit().is_deleted() {
        return Err(DomainError::NotFound(format!("{what} {id}")));
    }
    Ok(record)
}

fn shown<T: Audited>(record: Option<T>) -> Option<T> {
    record.filter(|record| !record.audit().is_deleted())
}

fn kept<T: Audited>(mut records: Vec<T>) -> Vec<T> {
    records.retain(|record| !record.audit().is_deleted());
    records
}

impl ProjectStore for Live<dyn ProjectStore> {
    fn put(&self, project: &Project) -> DomainResult<()> {
        self.0.put(project)
    }
    fn get(&self, id: &Id) -> DomainResult<Project> {
        found(self.0.get(id)?, "project", id)
    }
    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Project>> {
        Ok(shown(self.0.by_slug(slug)?))
    }
    fn list(&self) -> DomainResult<Vec<Project>> {
        Ok(kept(self.0.list()?))
    }
    fn delete(&self, project: &Project) -> DomainResult<()> {
        self.0.delete(project)
    }
}

impl TicketStore for Live<dyn TicketStore> {
    fn put(&self, ticket: &Ticket) -> DomainResult<()> {
        self.0.put(ticket)
    }
    fn get(&self, id: &Id) -> DomainResult<Ticket> {
        found(self.0.get(id)?, "ticket", id)
    }
    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Ticket>> {
        Ok(shown(self.0.by_slug(project, slug)?))
    }
    fn list(&self, project: &Id) -> DomainResult<Vec<Ticket>> {
        Ok(kept(self.0.list(project)?))
    }
    fn delete(&self, ticket: &Ticket) -> DomainResult<()> {
        self.0.delete(ticket)
    }
}

impl PlanStore for Live<dyn PlanStore> {
    fn put(&self, plan: &Plan) -> DomainResult<()> {
        self.0.put(plan)
    }
    fn get(&self, id: &Id) -> DomainResult<Plan> {
        found(self.0.get(id)?, "plan", id)
    }
    fn by_slug(&self, project: &Id, slug: &Slug) -> DomainResult<Option<Plan>> {
        Ok(shown(self.0.by_slug(project, slug)?))
    }
    fn list(&self, project: &Id) -> DomainResult<Vec<Plan>> {
        Ok(kept(self.0.list(project)?))
    }
    fn delete(&self, plan: &Plan) -> DomainResult<()> {
        self.0.delete(plan)
    }
}

impl EntryStore for Live<dyn EntryStore> {
    fn put(&self, entry: &Entry) -> DomainResult<()> {
        self.0.put(entry)
    }
    fn get(&self, id: &Id) -> DomainResult<Entry> {
        found(self.0.get(id)?, "entry", id)
    }
    fn by_slug(&self, project: &Id, kind: EntryKind, slug: &Slug) -> DomainResult<Option<Entry>> {
        Ok(shown(self.0.by_slug(project, kind, slug)?))
    }
    fn list(&self, project: &Id) -> DomainResult<Vec<Entry>> {
        Ok(kept(self.0.list(project)?))
    }
    fn delete(&self, entry: &Entry) -> DomainResult<()> {
        self.0.delete(entry)
    }
    fn put_check_log(&self, entry: &Entry, check: &str, log: &str) -> DomainResult<()> {
        self.0.put_check_log(entry, check, log)
    }
}

impl KnowledgeStore for Live<dyn KnowledgeStore> {
    fn put(&self, knowledge: &Knowledge) -> DomainResult<()> {
        self.0.put(knowledge)
    }
    fn get(&self, id: &Id) -> DomainResult<Knowledge> {
        found(self.0.get(id)?, "knowledge", id)
    }
    fn by_slug(&self, slug: &Slug) -> DomainResult<Option<Knowledge>> {
        Ok(shown(self.0.by_slug(slug)?))
    }
    fn list(&self) -> DomainResult<Vec<Knowledge>> {
        Ok(kept(self.0.list()?))
    }
    fn delete(&self, knowledge: &Knowledge) -> DomainResult<()> {
        self.0.delete(knowledge)
    }
}
