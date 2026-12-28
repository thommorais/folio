use folio_domain::{DomainResult, EntryKind, Id};

use crate::Folio;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    pub id: Id,
    pub detached: usize,
    pub deleted: usize,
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
        let project = self.project(reference)?;
        for claim in self.claims.list(&project.id)? {
            self.claims.remove(&claim.ticket_id)?;
        }
        self.projects.delete(&project)?;
        Ok(Removal::new(project.id))
    }

    pub fn delete_ticket(&self, project_ref: &str, reference: &str) -> DomainResult<Removal> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, reference)?;
        let now = self.clock.now();
        let mut removal = Removal::new(ticket.id.clone());
        for mut other in self.tickets.list(&project.id)? {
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
                removal.detached += 1;
            }
        }
        for mut plan in self.plans.list(&project.id)? {
            if plan.ticket_id.as_ref() == Some(&ticket.id) {
                plan.set_ticket(None, now);
                self.plans.put(self.stamped(&mut plan))?;
                removal.detached += 1;
            }
        }
        for mut decision in self.decisions.list(&project.id)? {
            if decision.issue_id.as_ref() == Some(&ticket.id) {
                decision.set_issue(None, now);
                self.decisions.put(self.stamped(&mut decision))?;
                removal.detached += 1;
            }
        }
        for mut interview in self.interviews.list(&project.id)? {
            if interview.issue_id.as_ref() == Some(&ticket.id) {
                interview.set_issue(None, now);
                self.interviews.put(self.stamped(&mut interview))?;
                removal.detached += 1;
            }
        }
        for mut feedback in self.feedback.list(&project.id)? {
            if feedback.issue_id.as_ref() == Some(&ticket.id) {
                feedback.set_issue(None, now);
                self.feedback.put(self.stamped(&mut feedback))?;
                removal.detached += 1;
            }
        }
        for mut entry in self.entries.list(&project.id)? {
            if entry.ticket_id.as_ref() != Some(&ticket.id) {
                continue;
            }
            if entry.kind.is_addressable() {
                entry.set_ticket(None, now);
                self.entries.put(self.stamped(&mut entry))?;
                removal.detached += 1;
            } else {
                self.entries.delete(&entry)?;
                removal.deleted += 1;
            }
        }
        self.claims.remove(&ticket.id)?;
        self.tickets.delete(&ticket)?;
        self.ticket_events.remove(&project.id, &ticket.id)?;
        Ok(removal)
    }

    pub fn delete_plan(&self, project_ref: &str, reference: &str) -> DomainResult<Removal> {
        let project = self.project(project_ref)?;
        let plan = self.plan(&project, reference)?;
        let now = self.clock.now();
        let mut removal = Removal::new(plan.id.clone());
        for mut ticket in self.tickets.list(&project.id)? {
            if ticket.plan_id.as_ref() == Some(&plan.id) {
                ticket.set_plan(None, now);
                self.tickets.put(self.stamped(&mut ticket))?;
                removal.detached += 1;
            }
        }
        for mut entry in self.entries.list(&project.id)? {
            if entry.plan_id.as_ref() != Some(&plan.id) {
                continue;
            }
            if entry.kind == EntryKind::Log {
                self.entries.delete(&entry)?;
                removal.deleted += 1;
            } else {
                entry.set_plan(None, now);
                self.entries.put(self.stamped(&mut entry))?;
                removal.detached += 1;
            }
        }
        self.plans.delete(&plan)?;
        Ok(removal)
    }

    pub fn delete_entry(
        &self,
        project_ref: &str,
        kind: EntryKind,
        reference: &str,
    ) -> DomainResult<Removal> {
        let project = self.project(project_ref)?;
        let entry = self.entry_of_kind(&project, kind, reference)?;
        self.entries.delete(&entry)?;
        Ok(Removal::new(entry.id))
    }

    pub fn delete_knowledge(&self, reference: &str) -> DomainResult<Removal> {
        let note = self.knowledge_by_ref(reference)?;
        self.knowledge.delete(&note)?;
        Ok(Removal::new(note.id))
    }
}

fn without(ids: &[Id], removed: &Id) -> Vec<Id> {
    ids.iter().filter(|id| *id != removed).cloned().collect()
}
