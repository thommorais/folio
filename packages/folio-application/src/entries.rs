use folio_domain::{DomainError, DomainResult, Entry, EntryFilter, EntryKind, Slug, Status};

use crate::{EntryUpdate, Folio, NewEntry};
use folio_domain::audit::Archived;

impl Folio {
    pub fn write_entry(&self, input: NewEntry) -> DomainResult<Entry> {
        let project = self.project(&input.project)?;
        let ticket_id = match input.ticket.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let plan_id = match input.plan.as_deref() {
            Some(reference) => Some(self.plan(&project, reference)?.id),
            None => None,
        };
        let slug = if input.kind.is_addressable() {
            let base = match input.slug.as_deref() {
                Some(value) => Slug::parse(value)?,
                None => {
                    let title = input.title.as_deref().unwrap_or_default();
                    if title.trim().is_empty() {
                        return Err(DomainError::Required { field: "title" });
                    }
                    Slug::from_title(title)?
                }
            };
            Some(self.unique_entry_slug(&project, input.kind, base)?)
        } else {
            None
        };
        let mut meta = input.meta;
        if let Some(outcome) = input.outcome {
            meta.insert("outcome".to_string(), outcome.as_str().to_string());
        }
        let now = self.clock.now();
        let mut entry = Entry::create(
            self.ids.next(),
            project.id,
            ticket_id,
            plan_id,
            input.kind,
            slug,
            input.title.unwrap_or_default(),
            input.body,
            input.tags,
            meta,
            now,
        )?;
        entry.set_branch(input.origin.branch, now)?;
        entry.set_pr(input.origin.pr, now)?;
        entry.set_external_ref(input.origin.external_ref, now)?;
        self.entries.put(self.stamped(&mut entry))?;
        Ok(entry)
    }

    pub fn list_entries(
        &self,
        project_ref: &str,
        filter: &EntryFilter,
    ) -> DomainResult<Vec<Entry>> {
        let project = self.project(project_ref)?;
        let mut entries = self.raw.entries.list(&project.id)?;
        entries.retain(|entry| filter.matches(entry));
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
        Ok(entries)
    }

    pub fn set_entry_archived(
        &self,
        project_ref: &str,
        reference: &str,
        archived: bool,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut entry = self.entry_by_ref(&project, reference)?;
        crate::set_archived(&mut entry, archived, &self.actor, self.clock.now())?;
        self.entries.put(self.stamped(&mut entry))?;
        Ok(entry)
    }

    pub fn get_entry(&self, project_ref: &str, reference: &str) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        self.entry_by_ref(&project, reference)
    }

    pub fn get_entry_of_kind(
        &self,
        project_ref: &str,
        kind: EntryKind,
        reference: &str,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        self.entry_of_kind(&project, kind, reference)
    }

    pub fn update_entry(
        &self,
        project_ref: &str,
        kind: EntryKind,
        reference: &str,
        update: EntryUpdate,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut entry = self.entry_of_kind(&project, kind, reference)?;
        let before = entry.clone();
        let now = self.clock.now();
        if let Some(slug) = update.slug {
            let slug = Slug::parse(&slug)?;
            if let Some(other) = self.raw.entries.by_slug(&project.id, kind, &slug)?
                && other.id != entry.id
            {
                return Err(DomainError::Conflict(format!(
                    "{} {slug} exists",
                    kind.as_str()
                )));
            }
            entry.set_slug(slug, now);
        }
        if let Some(title) = update.title {
            entry.set_title(title, now)?;
        }
        if let Some(body) = update.body {
            entry.set_body(body, now)?;
        }
        if let Some(ticket) = update.ticket {
            let id = match ticket {
                Some(reference) => Some(self.ticket(&project, &reference)?.id),
                None => None,
            };
            entry.set_ticket(id, now);
        }
        if let Some(tags) = update.tags {
            entry.set_tags(tags, now)?;
        }
        if let Some(branch) = update.branch {
            entry.set_branch(branch, now)?;
        }
        if let Some(pr) = update.pr {
            entry.set_pr(pr, now)?;
        }
        if let Some(external_ref) = update.external_ref {
            entry.set_external_ref(external_ref, now)?;
        }
        if !update.meta.is_empty() {
            entry.meta.extend(update.meta);
            entry.updated_at = now;
        }
        entry.validate()?;
        self.entries.put(self.stamped(&mut entry))?;
        if entry.slug != before.slug {
            self.entries.delete(&before)?;
        }
        Ok(entry)
    }

    pub fn append_entry(
        &self,
        project_ref: &str,
        kind: EntryKind,
        reference: &str,
        section: &str,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut entry = self.entry_of_kind(&project, kind, reference)?;
        entry.append(section, self.clock.now())?;
        self.entries.put(self.stamped(&mut entry))?;
        Ok(entry)
    }

    pub fn replace_entry(
        &self,
        project_ref: &str,
        reference: &str,
        body: String,
        meta: std::collections::BTreeMap<String, String>,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut entry = self.entry_by_ref(&project, reference)?;
        entry.body = body;
        entry.meta = meta;
        entry.updated_at = self.clock.now();
        self.entries.put(self.stamped(&mut entry))?;
        Ok(entry)
    }

    pub fn list_handoffs(
        &self,
        project_ref: &str,
        include_closed: bool,
        archived: Archived,
    ) -> DomainResult<Vec<Entry>> {
        let filter = EntryFilter {
            kind: Some(EntryKind::Handoff),
            archived,
            ..EntryFilter::default()
        };
        let mut handoffs = self.list_entries(project_ref, &filter)?;
        if !include_closed {
            let project = self.project(project_ref)?;
            let tickets = self.tickets.list(&project.id)?;
            handoffs.retain(|handoff| {
                !tickets.iter().any(|ticket| {
                    handoff.ticket_id.as_ref() == Some(&ticket.id)
                        && matches!(ticket.status, Status::Done | Status::Cancelled)
                })
            });
        }
        Ok(handoffs)
    }

    pub fn entries_for_ticket(
        &self,
        project_ref: &str,
        reference: &str,
        kind: EntryKind,
    ) -> DomainResult<Vec<Entry>> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, reference)?;
        let mut entries = self.entries.list(&project.id)?;
        entries.retain(|entry| entry.ticket_id.as_ref() == Some(&ticket.id) && entry.kind == kind);
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
        Ok(entries)
    }
}
