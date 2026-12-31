use folio_domain::classification::{HELD_RULE, RULE};
use folio_domain::{
    DomainError, DomainResult, Entry, EntryFilter, EntryKind, Id, Ticket, has_tags,
};

use crate::{Folio, KnowledgeFilter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub level: &'static str,
    pub title: String,
    pub text: String,
    pub overrides: Vec<&'static str>,
}

fn apply(rules: &mut Vec<Rule>, level: &'static str, title: String, text: String) {
    let same = (!title.is_empty())
        .then(|| {
            rules
                .iter_mut()
                .find(|rule| rule.title.eq_ignore_ascii_case(&title))
        })
        .flatten();
    match same {
        Some(winner) if winner.level != level => winner.overrides.push(level),
        _ => rules.push(Rule {
            level,
            title,
            text,
            overrides: Vec::new(),
        }),
    }
}

fn swapped(tags: &[String], from: &str, to: &str) -> Vec<String> {
    let mut next: Vec<String> = tags
        .iter()
        .filter(|tag| *tag != from && *tag != to)
        .cloned()
        .collect();
    next.push(to.to_string());
    next
}

impl Folio {
    pub fn hold_rules(&self, project: &Id) -> DomainResult<Vec<Entry>> {
        let rule = [RULE.to_string()];
        let is_rule = |entry: &Entry| has_tags(&entry.tags, &rule);
        let mut held = Vec::new();
        for mut entry in self.raw.entries.list(project)?.into_iter().filter(is_rule) {
            entry.tags = swapped(&entry.tags, RULE, HELD_RULE);
            self.raw.entries.put(&entry)?;
            held.push(entry);
        }
        if let Some(entry) = self.raw.entries.list(project)?.into_iter().find(is_rule) {
            return Err(DomainError::Invalid {
                field: "import",
                reason: format!("rule {} is not stored under its own name", entry.title),
            });
        }
        Ok(held)
    }

    pub fn held_rules(&self, project_ref: &str) -> DomainResult<Vec<Entry>> {
        self.list_entries(
            project_ref,
            &EntryFilter {
                tags: vec![HELD_RULE.to_string()],
                ..Default::default()
            },
        )
    }

    pub fn accept_rule(&self, project_ref: &str, reference: &str) -> DomainResult<Entry> {
        let project = self.project(project_ref)?;
        let mut doc = self.entry_of_kind(&project, EntryKind::Doc, reference)?;
        if !doc.tags.iter().any(|tag| tag == HELD_RULE) {
            return Err(DomainError::Invalid {
                field: "rule",
                reason: format!("{reference} is not a held rule"),
            });
        }
        doc.set_tags(swapped(&doc.tags, HELD_RULE, RULE), self.clock.now())?;
        self.entries.put(self.stamped(&mut doc))?;
        Ok(doc)
    }

    pub fn standing_rules(
        &self,
        project_ref: &str,
        ticket: Option<&Ticket>,
        flags: &[String],
    ) -> DomainResult<Vec<Rule>> {
        let mut rules = Vec::new();
        for text in flags {
            apply(&mut rules, "flag", String::new(), text.clone());
        }
        let mut docs = self.list_entries(
            project_ref,
            &EntryFilter {
                tags: vec![RULE.to_string()],
                ..Default::default()
            },
        )?;
        docs.retain(|entry| entry.kind == EntryKind::Doc);
        docs.sort_by(|left, right| left.title.cmp(&right.title));
        let own = ticket.map(|ticket| &ticket.id);
        for doc in docs.iter().filter(|doc| doc.ticket_id.is_some()) {
            if doc.ticket_id.as_ref() == own {
                apply(&mut rules, "ticket", doc.title.clone(), doc.body.clone());
            }
        }
        for doc in docs.iter().filter(|doc| doc.ticket_id.is_none()) {
            apply(&mut rules, "project", doc.title.clone(), doc.body.clone());
        }
        let mut notes = self.list_knowledge(&KnowledgeFilter {
            tags: vec![RULE.to_string()],
            ..Default::default()
        })?;
        notes.sort_by(|left, right| left.title.cmp(&right.title));
        for note in notes {
            apply(&mut rules, "global", note.title, note.body);
        }
        Ok(rules)
    }
}
