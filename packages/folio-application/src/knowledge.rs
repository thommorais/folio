use folio_domain::{DomainResult, Knowledge, Slug};

use crate::{Folio, NewKnowledge};

impl Folio {
    pub fn create_knowledge(&self, input: NewKnowledge) -> DomainResult<Knowledge> {
        let base = Slug::from_title(&input.title)?;
        let slug = self.unique_knowledge_slug(base)?;
        let now = self.clock.now();
        let note = Knowledge::create(
            self.ids.next(),
            slug,
            input.title,
            input.body,
            input.tags,
            input.meta,
            now,
        )?;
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
        input: NewKnowledge,
    ) -> DomainResult<Knowledge> {
        let mut note = self.knowledge_by_ref(reference)?;
        let now = self.clock.now();
        note.set_title(input.title, now)?;
        note.set_body(input.body, now)?;
        note.set_tags(input.tags, now)?;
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
