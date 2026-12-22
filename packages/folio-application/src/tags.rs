use std::collections::BTreeMap;

use folio_domain::{DomainResult, EntryKind};

use crate::Folio;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagCount {
    pub tag: String,
    pub tickets: usize,
    pub plans: usize,
    pub journal: usize,
    pub docs: usize,
}

impl TagCount {
    pub fn total(&self) -> usize {
        self.tickets + self.plans + self.journal + self.docs
    }
}

impl Folio {
    pub fn tag_counts(&self, project_ref: &str) -> DomainResult<Vec<TagCount>> {
        let project = self.project(project_ref)?;
        let mut counts: BTreeMap<String, TagCount> = BTreeMap::new();
        let mut add = |tags: &[String], bump: fn(&mut TagCount)| {
            for tag in tags {
                bump(counts.entry(tag.clone()).or_default());
            }
        };
        for ticket in self.tickets.list(&project.id)? {
            add(&ticket.tags, |count| count.tickets += 1);
        }
        for plan in self.plans.list(&project.id)? {
            add(&plan.tags, |count| count.plans += 1);
        }
        for entry in self.entries.list(&project.id)? {
            match entry.kind {
                EntryKind::Journal => add(&entry.tags, |count| count.journal += 1),
                EntryKind::Doc => add(&entry.tags, |count| count.docs += 1),
                _ => {}
            }
        }
        let mut counts: Vec<TagCount> = counts
            .into_iter()
            .map(|(tag, count)| TagCount { tag, ..count })
            .collect();
        counts.sort_by_key(|count| std::cmp::Reverse(count.total()));
        Ok(counts)
    }
}
