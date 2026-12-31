use folio_domain::{DomainError, DomainResult, Knowledge, Slug, has_tags};

use crate::{Folio, KnowledgeFilter, KnowledgeUpdate, NewKnowledge};

impl Folio {
    pub fn create_knowledge(&self, input: NewKnowledge) -> DomainResult<Knowledge> {
        let base = match input.slug.as_deref() {
            Some(value) => Slug::parse(value)?,
            None => Slug::from_title(&input.title)?,
        };
        let slug = self.unique_knowledge_slug(base)?;
        let now = self.clock.now();
        let mut note = Knowledge::create(
            self.ids.next(),
            slug,
            input.title,
            input.body,
            input.tags,
            input.meta,
            now,
        )?;
        note.set_symptom(input.symptom, now)?;
        note.set_errors(input.errors, now)?;
        note.set_cause(input.cause, now)?;
        note.set_fix(input.fix, now)?;
        note.set_verification(input.verification, now)?;
        note.set_source(input.source, now)?;
        self.knowledge.put(self.stamped(&mut note))?;
        Ok(note)
    }

    pub fn list_knowledge(&self, filter: &KnowledgeFilter) -> DomainResult<Vec<Knowledge>> {
        let mut notes = self.raw.knowledge.list()?;
        notes.retain(|note| {
            note.audit.is_deleted() == filter.deleted
                && (filter.deleted || filter.archived.keeps(&note.audit))
                && has_tags(&note.tags, &filter.tags)
        });
        if let Some(query) = &filter.query {
            let needle = query.to_lowercase();
            notes.retain(|note| {
                [
                    &note.title,
                    &note.body,
                    &note.symptom,
                    &note.cause,
                    &note.fix,
                    &note.verification,
                    &note.source,
                ]
                .into_iter()
                .chain(&note.errors)
                .any(|text| text.to_lowercase().contains(&needle))
            });
        }
        notes.sort_by_key(|note| std::cmp::Reverse(note.updated_at));
        Ok(notes)
    }

    pub fn update_knowledge(
        &self,
        reference: &str,
        update: KnowledgeUpdate,
    ) -> DomainResult<Knowledge> {
        let mut note = self.knowledge_by_ref(reference)?;
        let before = note.clone();
        let now = self.clock.now();
        if let Some(slug) = update.slug {
            let slug = Slug::parse(&slug)?;
            if let Some(other) = self.raw.knowledge.by_slug(&slug)?
                && other.id != note.id
            {
                return Err(DomainError::Conflict(format!("knowledge {slug} exists")));
            }
            note.set_slug(slug, now);
        }
        if let Some(title) = update.title {
            note.set_title(title, now)?;
        }
        if let Some(body) = update.body {
            note.set_body(body, now)?;
        }
        if let Some(tags) = update.tags {
            note.set_tags(tags, now)?;
        }
        if let Some(symptom) = update.symptom {
            note.set_symptom(symptom, now)?;
        }
        if let Some(errors) = update.errors {
            note.set_errors(errors, now)?;
        }
        if let Some(cause) = update.cause {
            note.set_cause(cause, now)?;
        }
        if let Some(fix) = update.fix {
            note.set_fix(fix, now)?;
        }
        if let Some(verification) = update.verification {
            note.set_verification(verification, now)?;
        }
        if let Some(source) = update.source {
            note.set_source(source, now)?;
        }
        if !update.meta.is_empty() {
            note.meta.extend(update.meta);
            note.updated_at = now;
        }
        self.knowledge.put(self.stamped(&mut note))?;
        if note.slug != before.slug {
            self.knowledge.delete(&before)?;
        }
        Ok(note)
    }

    pub fn set_knowledge_archived(
        &self,
        reference: &str,
        archived: bool,
    ) -> DomainResult<Knowledge> {
        let mut note = self.knowledge_by_ref(reference)?;
        crate::set_archived(&mut note, archived, &self.actor, self.clock.now())?;
        self.knowledge.put(self.stamped(&mut note))?;
        Ok(note)
    }

    pub fn get_knowledge(&self, reference: &str) -> DomainResult<Knowledge> {
        self.knowledge_by_ref(reference)
    }

    fn unique_knowledge_slug(&self, base: Slug) -> DomainResult<Slug> {
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.raw.knowledge.by_slug(&candidate)?.is_some() {
            candidate = crate::resolve::numbered_slug(&base, suffix)?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate knowledge slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }
}
