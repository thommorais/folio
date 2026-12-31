use std::fs;

use chrono::{DateTime, Utc};
use folio_application::ports::RelationStore;
use folio_domain::relation::{Relation, RelationKind};
use folio_domain::{DomainError, DomainResult, Id};
use serde::{Deserialize, Serialize};

use super::{MarkdownStore, io_error, write_atomic};

#[derive(Serialize, Deserialize)]
struct RelationFile {
    id: String,
    from: String,
    to: String,
    kind: String,
    reason: String,
    created_by: String,
    created_at: DateTime<Utc>,
}

impl From<&Relation> for RelationFile {
    fn from(relation: &Relation) -> Self {
        Self {
            id: relation.id.to_string(),
            from: relation.from.to_string(),
            to: relation.to.to_string(),
            kind: relation.kind.as_str().to_string(),
            reason: relation.reason.clone(),
            created_by: relation.created_by.clone(),
            created_at: relation.created_at,
        }
    }
}

impl RelationFile {
    fn into_relation(self) -> DomainResult<Relation> {
        Ok(Relation {
            id: Id::parse(&self.id)?,
            from: Id::parse(&self.from)?,
            to: Id::parse(&self.to)?,
            kind: RelationKind::parse(&self.kind)?,
            reason: self.reason,
            created_by: self.created_by,
            created_at: self.created_at,
        })
    }
}

pub(super) fn parse_relation(text: &str) -> DomainResult<Relation> {
    serde_json::from_str::<RelationFile>(text)
        .map_err(|error| DomainError::Storage(format!("relation record: {error}")))?
        .into_relation()
}

impl RelationStore for MarkdownStore {
    fn put(&self, project: &Id, relation: &Relation) -> DomainResult<()> {
        let path = self
            .project_dir_by_id(project)?
            .join("relations")
            .join(format!("{}.json", relation.id));
        let record = serde_json::to_string_pretty(&RelationFile::from(relation))
            .map_err(|error| DomainError::Storage(error.to_string()))?;
        write_atomic(&path, &format!("{record}\n"))
    }

    fn list(&self, project: &Id) -> DomainResult<Vec<Relation>> {
        let folder = self.project_dir_by_id(project)?.join("relations");
        if !folder.exists() {
            return Ok(Vec::new());
        }
        let mut relations = Vec::new();
        for entry in fs::read_dir(folder).map_err(io_error)? {
            let path = entry.map_err(io_error)?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(io_error)?;
            relations.push(
                parse_relation(&text).map_err(|error| {
                    DomainError::Storage(format!("{}: {error}", path.display()))
                })?,
            );
        }
        Ok(relations)
    }
}
