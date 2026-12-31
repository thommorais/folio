use chrono::{DateTime, Utc};
use folio_domain::audit::{Audit, Audited};
use folio_domain::{
    DomainError, DomainResult, Entry, EntryKind, Id, Knowledge, Plan, Project, Slug, Ticket,
};

use crate::Folio;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    pub id: Id,
    pub detached: usize,
    pub deleted: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PurgeFilter {
    pub project: Option<String>,
    pub deleted_before: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Purged {
    pub projects: usize,
    pub tickets: Vec<Id>,
    pub plans: usize,
    pub entries: usize,
    pub knowledge: usize,
    pub detached: usize,
}

impl Removal {
    fn new(id: Id) -> Self {
        Self {
            id,
            detached: 0,
            deleted: 0,
        }
    }
}

impl Folio {
    pub fn delete_project(&self, reference: &str) -> DomainResult<Removal> {
        let mut project = self.project(reference)?;
        project.delete(&self.actor, self.clock.now())?;
        self.projects.put(self.stamped(&mut project))?;
        Ok(Removal::new(project.id))
    }

    pub fn delete_ticket(&self, project_ref: &str, reference: &str) -> DomainResult<Removal> {
        let project = self.project(project_ref)?;
        let mut ticket = self.ticket(&project, reference)?;
        ticket.delete(&self.actor, self.clock.now())?;
        self.tickets.put(self.stamped(&mut ticket))?;
        Ok(Removal::new(ticket.id))
    }

    pub fn delete_plan(&self, project_ref: &str, reference: &str) -> DomainResult<Removal> {
        let project = self.project(project_ref)?;
        let mut plan = self.plan(&project, reference)?;
        plan.delete(&self.actor, self.clock.now())?;
        self.plans.put(self.stamped(&mut plan))?;
        Ok(Removal::new(plan.id))
    }

    pub fn delete_entry(
        &self,
        project_ref: &str,
        kind: EntryKind,
        reference: &str,
    ) -> DomainResult<Removal> {
        let project = self.project(project_ref)?;
        let mut entry = self.entry_of_kind(&project, kind, reference)?;
        entry.delete(&self.actor, self.clock.now())?;
        self.entries.put(self.stamped(&mut entry))?;
        Ok(Removal::new(entry.id))
    }

    pub fn delete_knowledge(&self, reference: &str) -> DomainResult<Removal> {
        let mut note = self.knowledge_by_ref(reference)?;
        note.delete(&self.actor, self.clock.now())?;
        self.knowledge.put(self.stamped(&mut note))?;
        Ok(Removal::new(note.id))
    }

    pub fn list_deleted_projects(&self) -> DomainResult<Vec<Project>> {
        let mut projects = self.raw.projects.list()?;
        projects.retain(|project| project.audit.is_deleted());
        Ok(projects)
    }

    pub fn restore_project(&self, reference: &str) -> DomainResult<Project> {
        let mut project = self.any_project(reference)?;
        project.restore(&self.actor, self.clock.now())?;
        self.projects.put(self.stamped(&mut project))?;
        Ok(project)
    }

    pub fn restore_ticket(&self, project_ref: &str, reference: &str) -> DomainResult<Ticket> {
        let project = self.project(project_ref)?;
        let mut ticket = within(
            &project,
            "ticket",
            reference,
            |slug| self.raw.tickets.by_slug(&project.id, slug),
            |id| self.raw.tickets.get(id),
            |ticket| &ticket.project_id,
        )?;
        ticket.restore(&self.actor, self.clock.now())?;
        self.tickets.put(self.stamped(&mut ticket))?;
        Ok(ticket)
    }

    pub fn restore_plan(&self, project_ref: &str, reference: &str) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        let mut plan = within(
            &project,
            "plan",
            reference,
            |slug| self.raw.plans.by_slug(&project.id, slug),
            |id| self.raw.plans.get(id),
            |plan| &plan.project_id,
        )?;
        plan.restore(&self.actor, self.clock.now())?;
        self.plans.put(self.stamped(&mut plan))?;
        Ok(plan)
    }

    pub fn restore_entry(
        &self,
        project_ref: &str,
        kind: EntryKind,
        reference: &str,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut entry = within(
            &project,
            kind.as_str(),
            reference,
            |slug| self.raw.entries.by_slug(&project.id, kind, slug),
            |id| self.raw.entries.get(id),
            |entry| &entry.project_id,
        )?;
        if entry.kind != kind {
            return Err(DomainError::NotFound(format!(
                "{} {reference}",
                kind.as_str()
            )));
        }
        entry.restore(&self.actor, self.clock.now())?;
        self.entries.put(self.stamped(&mut entry))?;
        Ok(entry)
    }

    pub fn restore_knowledge(&self, reference: &str) -> DomainResult<Knowledge> {
        let reference = reference.trim();
        let mut note = match Slug::parse(reference)
            .ok()
            .map(|slug| self.raw.knowledge.by_slug(&slug))
            .transpose()?
            .flatten()
        {
            Some(note) => note,
            None => self.raw.knowledge.get(&Id::parse(reference)?)?,
        };
        note.restore(&self.actor, self.clock.now())?;
        self.knowledge.put(self.stamped(&mut note))?;
        Ok(note)
    }

    pub fn purge(&self, filter: &PurgeFilter) -> DomainResult<Purged> {
        let due = |audit: &Audit| {
            audit
                .deleted_at
                .is_some_and(|at| filter.deleted_before.is_none_or(|cutoff| at <= cutoff))
        };
        let projects = match filter.project.as_deref() {
            Some(reference) => vec![self.any_project(reference)?],
            None => self.raw.projects.list()?,
        };
        let mut purged = Purged::default();
        for project in projects {
            if due(&project.audit) {
                for claim in self.claims.list(&project.id)? {
                    self.claims.remove(&claim.ticket_id)?;
                }
                self.projects.delete(&project)?;
                purged.projects += 1;
                continue;
            }
            if project.audit.is_deleted() {
                continue;
            }
            for ticket in self.raw.tickets.list(&project.id)? {
                if due(&ticket.audit) {
                    self.purge_ticket(&project, &ticket, &mut purged)?;
                }
            }
            for plan in self.raw.plans.list(&project.id)? {
                if due(&plan.audit) {
                    self.purge_plan(&project, &plan, &mut purged)?;
                }
            }
            for entry in self.raw.entries.list(&project.id)? {
                if due(&entry.audit) {
                    self.entries.delete(&entry)?;
                    purged.entries += 1;
                }
            }
        }
        if filter.project.is_none() {
            for note in self.raw.knowledge.list()? {
                if due(&note.audit) {
                    self.knowledge.delete(&note)?;
                    purged.knowledge += 1;
                }
            }
        }
        Ok(purged)
    }

    fn purge_ticket(
        &self,
        project: &Project,
        ticket: &Ticket,
        purged: &mut Purged,
    ) -> DomainResult<()> {
        let now = self.clock.now();
        for mut other in self.raw.tickets.list(&project.id)? {
            let before = other.clone();
            if other.parent_id.as_ref() == Some(&ticket.id) {
                other.set_parent(None, now);
            }
            if other.depends_on.contains(&ticket.id) {
                let kept = without(&other.depends_on, &ticket.id);
                other.set_depends_on(kept, now);
            }
            if other.related_to.contains(&ticket.id) {
                let kept = without(&other.related_to, &ticket.id);
                other.set_related_to(kept, now);
            }
            if other != before {
                self.tickets.put(self.stamped(&mut other))?;
                purged.detached += 1;
            }
        }
        for mut plan in self.raw.plans.list(&project.id)? {
            if plan.ticket_id.as_ref() == Some(&ticket.id) {
                plan.set_ticket(None, now);
                self.plans.put(self.stamped(&mut plan))?;
                purged.detached += 1;
            }
        }
        for mut decision in self.decisions.list(&project.id)? {
            if decision.issue_id.as_ref() == Some(&ticket.id) {
                decision.set_issue(None, now);
                self.decisions.put(self.stamped(&mut decision))?;
                purged.detached += 1;
            }
        }
        for mut interview in self.interviews.list(&project.id)? {
            if interview.issue_id.as_ref() == Some(&ticket.id) {
                interview.set_issue(None, now);
                self.interviews.put(self.stamped(&mut interview))?;
                purged.detached += 1;
            }
        }
        for mut feedback in self.feedback.list(&project.id)? {
            if feedback.issue_id.as_ref() == Some(&ticket.id) {
                feedback.set_issue(None, now);
                self.feedback.put(self.stamped(&mut feedback))?;
                purged.detached += 1;
            }
        }
        for mut entry in self.raw.entries.list(&project.id)? {
            if entry.ticket_id.as_ref() != Some(&ticket.id) {
                continue;
            }
            if entry.kind.is_addressable() {
                entry.set_ticket(None, now);
                self.entries.put(self.stamped(&mut entry))?;
                purged.detached += 1;
            } else {
                self.entries.delete(&entry)?;
                purged.entries += 1;
            }
        }
        for mut session in self.sessions.list(&project.id)? {
            if session.ticket_id.as_ref() == Some(&ticket.id) {
                session.detach(now);
                self.sessions.put(&session)?;
                purged.detached += 1;
            }
        }
        self.claims.remove(&ticket.id)?;
        self.tickets.delete(ticket)?;
        self.ticket_events.remove(&project.id, &ticket.id)?;
        purged.tickets.push(ticket.id.clone());
        Ok(())
    }

    fn purge_plan(&self, project: &Project, plan: &Plan, purged: &mut Purged) -> DomainResult<()> {
        let now = self.clock.now();
        for mut ticket in self.raw.tickets.list(&project.id)? {
            if ticket.plan_id.as_ref() == Some(&plan.id) {
                ticket.set_plan(None, now);
                self.tickets.put(self.stamped(&mut ticket))?;
                purged.detached += 1;
            }
        }
        for mut entry in self.raw.entries.list(&project.id)? {
            if entry.plan_id.as_ref() != Some(&plan.id) {
                continue;
            }
            if entry.kind == EntryKind::Log {
                self.entries.delete(&entry)?;
                purged.entries += 1;
            } else {
                entry.set_plan(None, now);
                self.entries.put(self.stamped(&mut entry))?;
                purged.detached += 1;
            }
        }
        self.plans.delete(plan)?;
        purged.plans += 1;
        Ok(())
    }

    fn any_project(&self, reference: &str) -> DomainResult<Project> {
        let reference = reference.trim();
        if let Ok(slug) = Slug::parse(reference)
            && let Some(project) = self.raw.projects.by_slug(&slug)?
        {
            return Ok(project);
        }
        self.raw.projects.get(&Id::parse(reference)?)
    }
}

fn within<T>(
    project: &Project,
    what: &str,
    reference: &str,
    by_slug: impl Fn(&Slug) -> DomainResult<Option<T>>,
    by_id: impl Fn(&Id) -> DomainResult<T>,
    owner: impl Fn(&T) -> &Id,
) -> DomainResult<T> {
    let reference = reference.trim();
    if let Ok(slug) = Slug::parse(reference)
        && let Some(record) = by_slug(&slug)?
    {
        return Ok(record);
    }
    let record = by_id(&Id::parse(reference)?)?;
    if owner(&record) != &project.id {
        return Err(DomainError::NotFound(format!("{what} {reference}")));
    }
    Ok(record)
}

fn without(ids: &[Id], removed: &Id) -> Vec<Id> {
    ids.iter().filter(|id| *id != removed).cloned().collect()
}
