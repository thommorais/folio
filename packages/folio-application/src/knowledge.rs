use folio_domain::{DomainResult, Knowledge, Slug};

use crate::{Folio, KnowledgeUpdate, NewKnowledge};

impl Folio {
    pub fn create_knowledge(&self, input: NewKnowledge) -> DomainResult<Knowledge> {
        let base = Slug::from_title(&input.title)?;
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
        self.knowledge.put(&note)?;
        Ok(note)
    }

    pub fn list_knowledge(&self) -> DomainResult<Vec<Knowledge>> {
        let mut notes = self.knowledge.list()?;
        notes.sort_by_key(|note| std::cmp::Reverse(note.updated_at));
        Ok(notes)
    }

    pub fn update_knowledge(
        &self,
        reference: &str,
        update: KnowledgeUpdate,
    ) -> DomainResult<Knowledge> {
        let mut note = self.knowledge_by_ref(reference)?;
        let now = self.clock.now();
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
        self.knowledge.put(&note)?;
        Ok(note)
    }

    pub fn get_knowledge(&self, reference: &str) -> DomainResult<Knowledge> {
        self.knowledge_by_ref(reference)
    }

    fn unique_knowledge_slug(&self, base: Slug) -> DomainResult<Slug> {
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.knowledge.by_slug(&candidate)?.is_some() {
            candidate = Slug::parse(&format!("{}-{suffix}", base.as_str()))?;
            suffix += 1;
            if suffix > 1000 {
                return Err(folio_domain::DomainError::Conflict(
                    "could not allocate knowledge slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }
}
