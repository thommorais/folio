use folio_domain::{DomainResult, Entry, EntryFilter, EntryKind, Slug};

use crate::{Folio, NewEntry};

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
                        return Err(folio_domain::DomainError::Required { field: "title" });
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
        let entry = Entry::create(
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
        self.entries.put(&entry)?;
        Ok(entry)
    }

    pub fn list_entries(
        &self,
        project_ref: &str,
        filter: &EntryFilter,
    ) -> DomainResult<Vec<Entry>> {
        let project = self.project(project_ref)?;
        let mut entries = self.entries.list(&project.id)?;
        entries.retain(|entry| filter.matches(entry));
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
        Ok(entries)
    }

    pub fn get_entry(&self, project_ref: &str, reference: &str) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        self.entry_by_ref(&project, reference)
    }

    pub fn append_entry(
        &self,
        project_ref: &str,
        reference: &str,
        section: &str,
    ) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut entry = self.entry_by_ref(&project, reference)?;
        entry.append(section, self.clock.now())?;
        self.entries.put(&entry)?;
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
        self.entries.put(&entry)?;
        Ok(entry)
    }

    pub fn delete_entry(&self, project_ref: &str, reference: &str) -> DomainResult<()> {
        let project = self.project(project_ref)?;
        let entry = self.entry_by_ref(&project, reference)?;
        self.entries.delete(&entry)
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
