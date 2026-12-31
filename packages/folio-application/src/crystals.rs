use std::collections::BTreeMap;

use folio_domain::{DomainError, DomainResult, Entry, EntryKind, Id, Project};

use crate::Folio;
use crate::input::{EntryOrigin, EntryUpdate, NewEntry};

const IS_CRYSTAL: &str = "is_crystal";
const SOURCES: &str = "crystal_sources";
const STATE: &str = "crystal_state";
const MINIMUM_SOURCES: usize = 3;
const CONFIRMED_IMPORTANCE: &str = "0.9";
const DISMISSED_IMPORTANCE: &str = "0.1";

#[derive(Clone, Debug)]
pub struct Crystal {
    pub doc: Entry,
    pub state: String,
    pub sources: usize,
    pub stale: bool,
}

impl Folio {
    fn source_stamp(&self, project: &Project, reference: &str) -> DomainResult<(Id, u64)> {
        if let Some(number) = reference
            .strip_prefix("ADR-")
            .and_then(|number| number.parse().ok())
        {
            let decision = self
                .decisions
                .by_number(&project.id, number)?
                .ok_or_else(|| DomainError::NotFound(format!("decision {reference}")))?;
            let content = &decision.content;
            let text = [
                decision.status.as_str().to_string(),
                format!("{content:?}"),
            ];
            return Ok((decision.id.clone(), fingerprint(&text)));
        }
        let entry = self.entry_by_ref(project, reference)?;
        Ok((entry.id.clone(), fingerprint(&[&entry.title, &entry.body])))
    }

    fn stamps(&self, project: &Project, references: &[String]) -> DomainResult<String> {
        let mut stamps = BTreeMap::new();
        for reference in references {
            let (id, stamp) = self.source_stamp(project, reference)?;
            let kept = if reference.starts_with("ADR-") {
                reference.clone()
            } else {
                id.to_string()
            };
            stamps.insert(id.to_string(), (kept, stamp));
        }
        if stamps.len() < MINIMUM_SOURCES {
            return Err(DomainError::Invalid {
                field: "source",
                reason: format!("a crystal needs {MINIMUM_SOURCES} different records"),
            });
        }
        Ok(stamps
            .into_values()
            .map(|(reference, stamp)| format!("{reference}={stamp:016x}"))
            .collect::<Vec<_>>()
            .join(","))
    }

    fn crystal_of(&self, project: &Project, doc: Entry) -> Crystal {
        let recorded = doc.meta.get(SOURCES).cloned().unwrap_or_default();
        let sources: Vec<&str> = recorded.split(',').filter(|item| !item.is_empty()).collect();
        let stale = sources.iter().any(|item| {
            item.split_once('=').is_none_or(|(reference, stamp)| {
                self.source_stamp(project, reference)
                    .map_or(true, |(_, current)| format!("{current:016x}") != stamp)
            })
        });
        Crystal {
            state: doc.meta.get(STATE).cloned().unwrap_or_default(),
            sources: sources.len(),
            stale,
            doc,
        }
    }

    pub fn propose_crystal(
        &self,
        project_ref: &str,
        title: &str,
        body: &str,
        sources: &[String],
    ) -> DomainResult<Crystal> {
        let project = self.project(project_ref)?;
        let meta = BTreeMap::from([
            (IS_CRYSTAL.to_string(), "true".to_string()),
            (SOURCES.to_string(), self.stamps(&project, sources)?),
            (STATE.to_string(), "proposed".to_string()),
        ]);
        let doc = self.write_entry(NewEntry {
            origin: EntryOrigin::default(),
            project: project.slug.to_string(),
            kind: EntryKind::Doc,
            ticket: None,
            plan: None,
            title: Some(title.to_string()),
            slug: None,
            body: body.to_string(),
            tags: Vec::new(),
            outcome: None,
            meta,
        })?;
        Ok(self.crystal_of(&project, doc))
    }

    pub fn crystals(&self, project_ref: &str) -> DomainResult<Vec<Crystal>> {
        let project = self.project(project_ref)?;
        let mut docs = self.entries.list(&project.id)?;
        docs.retain(|doc| {
            doc.kind == EntryKind::Doc
                && !doc.audit.is_deleted()
                && !doc.audit.archived
                && doc.meta.get(IS_CRYSTAL).is_some_and(|value| value == "true")
        });
        docs.sort_by_key(|doc| doc.created_at);
        Ok(docs
            .into_iter()
            .map(|doc| self.crystal_of(&project, doc))
            .collect())
    }

    pub fn judge_crystal(
        &self,
        project_ref: &str,
        reference: &str,
        confirm: bool,
    ) -> DomainResult<Crystal> {
        let project = self.project(project_ref)?;
        let doc = self.entry_by_ref(&project, reference)?;
        let Some(recorded) = doc.meta.get(SOURCES) else {
            return Err(DomainError::Invalid {
                field: "crystal",
                reason: format!("{reference} is not a crystal"),
            });
        };
        let mut meta = BTreeMap::new();
        if confirm {
            let references: Vec<String> = recorded
                .split(',')
                .filter_map(|item| item.split_once('='))
                .map(|(reference, _)| reference.to_string())
                .collect();
            meta.insert(SOURCES.to_string(), self.stamps(&project, &references)?);
        }
        let (state, importance) = if confirm {
            ("confirmed", CONFIRMED_IMPORTANCE)
        } else {
            ("dismissed", DISMISSED_IMPORTANCE)
        };
        meta.insert(STATE.to_string(), state.to_string());
        meta.insert("importance".to_string(), importance.to_string());
        let doc = self.update_entry(
            project.slug.as_str(),
            EntryKind::Doc,
            doc.id.as_str(),
            EntryUpdate {
                meta,
                ..EntryUpdate::default()
            },
        )?;
        Ok(self.crystal_of(&project, doc))
    }
}

fn fingerprint<T: AsRef<str>>(parts: &[T]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for part in parts {
        for byte in part.as_ref().trim().bytes().chain([0]) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}
