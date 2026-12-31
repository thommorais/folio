use folio_domain::{DomainError, DomainResult, Entry, EntryKind, Id, Plan, Project, Slug, Ticket};

use crate::Folio;

impl Folio {
    pub(crate) fn project(&self, reference: &str) -> DomainResult<Project> {
        let reference = reference.trim();
        if reference.is_empty() {
            return Err(DomainError::Required { field: "project" });
        }
        if let Ok(slug) = Slug::parse(reference)
            && let Some(project) = self.projects.by_slug(&slug)?
        {
            return Ok(project);
        }
        self.projects.get(&Id::parse(reference)?)
    }

    pub(crate) fn ticket(&self, project: &Project, reference: &str) -> DomainResult<Ticket> {
        let reference = reference.trim();
        if reference.is_empty() {
            return Err(DomainError::Required { field: "ticket" });
        }
        if let Ok(slug) = Slug::parse(reference)
            && let Some(ticket) = self.tickets.by_slug(&project.id, &slug)?
        {
            return Ok(ticket);
        }
        let ticket = self.tickets.get(&Id::parse(reference)?)?;
        if ticket.project_id != project.id {
            return Err(DomainError::NotFound(format!("ticket {reference}")));
        }
        Ok(ticket)
    }

    pub(crate) fn plan(&self, project: &Project, reference: &str) -> DomainResult<Plan> {
        let reference = reference.trim();
        if reference.is_empty() {
            return Err(DomainError::Required { field: "plan" });
        }
        if let Ok(slug) = Slug::parse(reference)
            && let Some(plan) = self.plans.by_slug(&project.id, &slug)?
        {
            return Ok(plan);
        }
        let plan = self.plans.get(&Id::parse(reference)?)?;
        if plan.project_id != project.id {
            return Err(DomainError::NotFound(format!("plan {reference}")));
        }
        Ok(plan)
    }

    pub(crate) fn entry_by_ref(&self, project: &Project, reference: &str) -> DomainResult<Entry> {
        let reference = reference.trim();
        if reference.is_empty() {
            return Err(DomainError::Required { field: "entry" });
        }
        if let Ok(slug) = Slug::parse(reference) {
            for kind in [EntryKind::Doc, EntryKind::Journal] {
                if let Some(entry) = self.entries.by_slug(&project.id, kind, &slug)? {
                    return Ok(entry);
                }
            }
        }
        let entry = self.entries.get(&Id::parse(reference)?)?;
        if entry.project_id != project.id {
            return Err(DomainError::NotFound(format!("entry {reference}")));
        }
        Ok(entry)
    }

    pub(crate) fn entry_of_kind(
        &self,
        project: &Project,
        kind: EntryKind,
        reference: &str,
    ) -> DomainResult<Entry> {
        if let Ok(slug) = Slug::parse(reference.trim())
            && let Some(entry) = self.entries.by_slug(&project.id, kind, &slug)?
        {
            return Ok(entry);
        }
        let entry = self.entry_by_ref(project, reference)?;
        if entry.kind != kind {
            return Err(DomainError::NotFound(format!(
                "{} {reference}",
                kind.as_str()
            )));
        }
        Ok(entry)
    }

    pub(crate) fn knowledge_by_ref(
        &self,
        reference: &str,
    ) -> DomainResult<folio_domain::Knowledge> {
        let reference = reference.trim();
        if reference.is_empty() {
            return Err(DomainError::Required { field: "knowledge" });
        }
        if let Ok(slug) = Slug::parse(reference)
            && let Some(note) = self.knowledge.by_slug(&slug)?
        {
            return Ok(note);
        }
        self.knowledge.get(&Id::parse(reference)?)
    }

    pub(crate) fn unique_project_slug(&self, base: Slug) -> DomainResult<Slug> {
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.raw.projects.by_slug(&candidate)?.is_some() {
            candidate = numbered_slug(&base, suffix)?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate project slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }

    pub(crate) fn unique_ticket_slug(&self, project: &Project, base: Slug) -> DomainResult<Slug> {
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.raw.tickets.by_slug(&project.id, &candidate)?.is_some() {
            candidate = numbered_slug(&base, suffix)?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate ticket slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }

    pub(crate) fn unique_plan_slug(&self, project: &Project, base: Slug) -> DomainResult<Slug> {
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.raw.plans.by_slug(&project.id, &candidate)?.is_some() {
            candidate = numbered_slug(&base, suffix)?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate plan slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }

    pub(crate) fn unique_entry_slug(
        &self,
        project: &Project,
        kind: EntryKind,
        base: Slug,
    ) -> DomainResult<Slug> {
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self
            .raw
            .entries
            .by_slug(&project.id, kind, &candidate)?
            .is_some()
        {
            candidate = numbered_slug(&base, suffix)?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate entry slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }
}

pub(crate) fn numbered_slug(base: &Slug, suffix: usize) -> DomainResult<Slug> {
    let number = format!("-{suffix}");
    let kept: String = base.as_str().chars().take(80 - number.len()).collect();
    Slug::parse(&format!("{}{number}", kept.trim_end_matches('-')))
}
