use folio_domain::{
    Decision, DomainError, DomainResult, Entry, EntryKind, Id, Plan, Project, Slug, Ticket,
};

use crate::Folio;

const LAST_SLUG_NUMBER: usize = 1000;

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

    pub(crate) fn source_by_ref(&self, project: &Project, reference: &str) -> DomainResult<Source> {
        let number = reference
            .trim()
            .strip_prefix("ADR-")
            .and_then(|number| number.parse().ok());
        if let Some(number) = number {
            return self
                .decisions
                .by_number(&project.id, number)?
                .map(|decision| Source::Decision(Box::new(decision)))
                .ok_or_else(|| DomainError::NotFound(format!("decision {reference}")));
        }
        match self.entry_by_ref(project, reference) {
            Ok(entry) => Ok(Source::Entry(Box::new(entry))),
            Err(DomainError::Invalid { .. }) => {
                Err(DomainError::NotFound(format!("record {reference}")))
            }
            Err(error) => Err(error),
        }
    }

    pub(crate) fn unique_project_slug(&self, base: Slug) -> DomainResult<Slug> {
        unique_slug(base, "project", |slug| {
            Ok(self.raw.projects.by_slug(slug)?.is_some())
        })
    }

    pub(crate) fn unique_ticket_slug(&self, project: &Project, base: Slug) -> DomainResult<Slug> {
        unique_slug(base, "ticket", |slug| {
            Ok(self.raw.tickets.by_slug(&project.id, slug)?.is_some())
        })
    }

    pub(crate) fn unique_plan_slug(&self, project: &Project, base: Slug) -> DomainResult<Slug> {
        unique_slug(base, "plan", |slug| {
            Ok(self.raw.plans.by_slug(&project.id, slug)?.is_some())
        })
    }

    pub(crate) fn unique_entry_slug(
        &self,
        project: &Project,
        kind: EntryKind,
        base: Slug,
    ) -> DomainResult<Slug> {
        unique_slug(base, "entry", |slug| {
            Ok(self.raw.entries.by_slug(&project.id, kind, slug)?.is_some())
        })
    }
}

pub(crate) enum Source {
    Decision(Box<Decision>),
    Entry(Box<Entry>),
}

impl Source {
    pub(crate) fn id(&self) -> &Id {
        match self {
            Source::Decision(decision) => &decision.id,
            Source::Entry(entry) => &entry.id,
        }
    }

    pub(crate) fn name(&self) -> String {
        match self {
            Source::Decision(decision) => format!("ADR-{:04}", decision.number),
            Source::Entry(entry) => entry
                .slug
                .as_ref()
                .map_or_else(|| entry.id.to_string(), ToString::to_string),
        }
    }
}

pub(crate) fn unique_slug(
    base: Slug,
    record: &str,
    mut taken: impl FnMut(&Slug) -> DomainResult<bool>,
) -> DomainResult<Slug> {
    if !taken(&base)? {
        return Ok(base);
    }
    for number in 2..=LAST_SLUG_NUMBER {
        let candidate = base.numbered(number)?;
        if !taken(&candidate)? {
            return Ok(candidate);
        }
    }
    Err(DomainError::Conflict(format!(
        "could not allocate {record} slug"
    )))
}
