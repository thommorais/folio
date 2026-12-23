use folio_domain::{DomainError, DomainResult, EntryKind, Id, Project, Slug};

use crate::Folio;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Ticket,
    Plan,
    Entry(EntryKind),
}

impl Target {
    fn name(self) -> &'static str {
        match self {
            Self::Ticket => "ticket",
            Self::Plan => "plan",
            Self::Entry(kind) => kind.as_str(),
        }
    }
}

fn found<T>(result: DomainResult<T>) -> DomainResult<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(DomainError::NotFound(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

impl Folio {
    pub fn locate(
        &self,
        selected: Option<&str>,
        target: Target,
        reference: &str,
    ) -> DomainResult<Project> {
        let selected = selected.map(|project| self.project(project)).transpose()?;
        if let Some(project) = &selected
            && self.has_slug(project, target, reference)?
        {
            return Ok(project.clone());
        }
        if let Some(id) = self.project_of_id(target, reference)? {
            return self.projects.get(&id);
        }
        if let Some(project) = selected {
            return Ok(project);
        }
        let mut owners = Vec::new();
        for project in self.projects.list()? {
            if self.has_slug(&project, target, reference)? {
                owners.push(project);
            }
        }
        match owners.len() {
            1 => Ok(owners.remove(0)),
            0 => Err(DomainError::NotFound(format!(
                "{} {reference} in any project",
                target.name()
            ))),
            _ => Err(DomainError::Conflict(format!(
                "several projects have the {} {reference}; pass --project",
                target.name()
            ))),
        }
    }

    fn has_slug(&self, project: &Project, target: Target, reference: &str) -> DomainResult<bool> {
        let Ok(slug) = Slug::parse(reference.trim()) else {
            return Ok(false);
        };
        Ok(match target {
            Target::Ticket => self.tickets.by_slug(&project.id, &slug)?.is_some(),
            Target::Plan => self.plans.by_slug(&project.id, &slug)?.is_some(),
            Target::Entry(kind) => {
                kind.is_addressable() && self.entries.by_slug(&project.id, kind, &slug)?.is_some()
            }
        })
    }

    fn project_of_id(&self, target: Target, reference: &str) -> DomainResult<Option<Id>> {
        let Ok(id) = Id::parse(reference.trim()) else {
            return Ok(None);
        };
        Ok(match target {
            Target::Ticket => found(self.tickets.get(&id))?.map(|ticket| ticket.project_id),
            Target::Plan => found(self.plans.get(&id))?.map(|plan| plan.project_id),
            Target::Entry(_) => found(self.entries.get(&id))?.map(|entry| entry.project_id),
        })
    }
}
