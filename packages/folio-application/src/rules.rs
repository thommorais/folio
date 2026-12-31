use folio_domain::{DomainResult, EntryFilter, EntryKind, Ticket};

use crate::{Folio, KnowledgeFilter};

const RULE: &str = "rule";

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

impl Folio {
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
