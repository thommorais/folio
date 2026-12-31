use std::collections::BTreeMap;

use folio_domain::classification::IMPORTANCE;
use folio_domain::crystal::{CrystalRecord, CrystalSource, CrystalState, MINIMUM_SOURCES};
use folio_domain::{DomainError, DomainResult, Entry, EntryKind, Project};

use crate::Folio;
use crate::input::{EntryOrigin, EntryUpdate, NewEntry};
use crate::resolve::Source;

const CONFIRMED_IMPORTANCE: &str = "0.9";
const DISMISSED_IMPORTANCE: &str = "0.1";

#[derive(Clone, Debug)]
pub struct Crystal {
    pub doc: Entry,
    pub state: CrystalState,
    pub sources: usize,
    pub stale: bool,
}

impl Folio {
    fn stamped_sources<'a>(
        &self,
        project: &Project,
        references: impl Iterator<Item = &'a str>,
    ) -> DomainResult<Vec<CrystalSource>> {
        let mut sources = BTreeMap::new();
        for reference in references {
            let source = self.source_by_ref(project, reference)?;
            sources.insert(
                source.id().to_string(),
                CrystalSource {
                    reference: match &source {
                        Source::Decision(_) => source.name(),
                        Source::Entry(entry) => entry.id.to_string(),
                    },
                    stamp: stamp_of(&source),
                },
            );
        }
        if sources.len() < MINIMUM_SOURCES {
            return Err(DomainError::Invalid {
                field: "source",
                reason: format!("a crystal needs {MINIMUM_SOURCES} different records"),
            });
        }
        Ok(sources.into_values().collect())
    }

    fn crystal_of(&self, project: &Project, doc: Entry) -> DomainResult<Option<Crystal>> {
        let Some(record) = CrystalRecord::read(&doc.meta)? else {
            return Ok(None);
        };
        let stale = record.sources.iter().any(|source| {
            self.source_by_ref(project, &source.reference)
                .map_or(true, |current| stamp_of(&current) != source.stamp)
        });
        Ok(Some(Crystal {
            state: record.state,
            sources: record.sources.len(),
            stale,
            doc,
        }))
    }

    fn crystal(&self, project: &Project, doc: Entry) -> DomainResult<Crystal> {
        let title = doc.title.clone();
        self.crystal_of(project, doc)?
            .ok_or_else(|| DomainError::Invalid {
                field: "crystal",
                reason: format!("{title} is not a crystal"),
            })
    }

    pub fn propose_crystal(
        &self,
        project_ref: &str,
        title: &str,
        body: &str,
        sources: &[String],
    ) -> DomainResult<Crystal> {
        let project = self.project(project_ref)?;
        let record = CrystalRecord {
            state: CrystalState::Proposed,
            sources: self.stamped_sources(&project, sources.iter().map(String::as_str))?,
        };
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
            meta: record.meta(),
        })?;
        self.crystal(&project, doc)
    }

    pub fn crystals(&self, project_ref: &str) -> DomainResult<Vec<Crystal>> {
        let project = self.project(project_ref)?;
        let mut docs = self.entries.list(&project.id)?;
        docs.retain(|doc| doc.kind == EntryKind::Doc && !doc.audit.archived);
        docs.sort_by_key(|doc| doc.created_at);
        docs.into_iter()
            .filter_map(|doc| self.crystal_of(&project, doc).transpose())
            .collect()
    }

    pub fn confirm_crystal(&self, project_ref: &str, reference: &str) -> DomainResult<Crystal> {
        let project = self.project(project_ref)?;
        let (doc, record) = self.crystal_record(&project, reference)?;
        let references = record
            .sources
            .iter()
            .map(|source| source.reference.as_str());
        let judged = CrystalRecord {
            state: CrystalState::Confirmed,
            sources: self.stamped_sources(&project, references)?,
        };
        self.judge(&project, &doc, &judged, CONFIRMED_IMPORTANCE)
    }

    pub fn dismiss_crystal(&self, project_ref: &str, reference: &str) -> DomainResult<Crystal> {
        let project = self.project(project_ref)?;
        let (doc, record) = self.crystal_record(&project, reference)?;
        let judged = CrystalRecord {
            state: CrystalState::Dismissed,
            ..record
        };
        self.judge(&project, &doc, &judged, DISMISSED_IMPORTANCE)
    }

    fn crystal_record(
        &self,
        project: &Project,
        reference: &str,
    ) -> DomainResult<(Entry, CrystalRecord)> {
        let doc = self.entry_by_ref(project, reference)?;
        let record = CrystalRecord::read(&doc.meta)?.ok_or_else(|| DomainError::Invalid {
            field: "crystal",
            reason: format!("{reference} is not a crystal"),
        })?;
        Ok((doc, record))
    }

    fn judge(
        &self,
        project: &Project,
        doc: &Entry,
        record: &CrystalRecord,
        importance: &str,
    ) -> DomainResult<Crystal> {
        let mut meta = record.meta();
        meta.insert(IMPORTANCE.to_string(), importance.to_string());
        let doc = self.update_entry(
            project.slug.as_str(),
            EntryKind::Doc,
            doc.id.as_str(),
            EntryUpdate {
                meta,
                ..EntryUpdate::default()
            },
        )?;
        self.crystal(project, doc)
    }
}

fn stamp_of(source: &Source) -> u64 {
    match source {
        Source::Decision(decision) => {
            fingerprint(&[decision.status.as_str(), &format!("{:?}", decision.content)])
        }
        Source::Entry(entry) => fingerprint(&[&entry.title, &entry.body]),
    }
}

fn fingerprint(parts: &[&str]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for part in parts {
        for byte in part.trim().bytes().chain([0]) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}
