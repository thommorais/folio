use std::collections::HashSet;

use folio_domain::relation::{Relation, RelationKind};
use folio_domain::{DomainError, DomainResult, Id, Project};

use crate::Folio;
use crate::ports::RelationStore;

#[derive(Clone, Debug)]
pub struct Linked {
    pub relation: Relation,
    pub from: String,
    pub to: String,
}

struct Named {
    id: Id,
    name: String,
}

impl Folio {
    fn linkable(&self, project: &Project, reference: &str) -> DomainResult<Named> {
        if let Some(number) = reference
            .strip_prefix("ADR-")
            .and_then(|number| number.parse().ok())
        {
            let decision = self
                .decisions
                .by_number(&project.id, number)?
                .ok_or_else(|| DomainError::NotFound(format!("decision {reference}")))?;
            return Ok(Named {
                id: decision.id,
                name: format!("ADR-{number:04}"),
            });
        }
        let entry = self
            .entry_by_ref(project, reference)
            .map_err(|error| match error {
                DomainError::Invalid { .. } => {
                    DomainError::NotFound(format!("record {reference}"))
                }
                other => other,
            })?;
        Ok(Named {
            name: entry
                .slug
                .as_ref()
                .map_or_else(|| entry.id.to_string(), ToString::to_string),
            id: entry.id,
        })
    }

    pub fn link(
        &self,
        project_ref: &str,
        from: &str,
        kind: RelationKind,
        to: &str,
        reason: &str,
        store: &dyn RelationStore,
    ) -> DomainResult<Linked> {
        let project = self.project(project_ref)?;
        let from = self.linkable(&project, from)?;
        let to = self.linkable(&project, to)?;
        if from.id == to.id {
            return Err(DomainError::Invalid {
                field: "relation",
                reason: "a record cannot link to itself".to_string(),
            });
        }
        if kind == RelationKind::Replaces {
            let known = self.recorded_relations(&project, store)?;
            let mut replaced = vec![from.id.clone()];
            let mut next = 0;
            while next < replaced.len() {
                for relation in &known {
                    if relation.kind == RelationKind::Replaces
                        && relation.to == replaced[next]
                        && !replaced.contains(&relation.from)
                    {
                        replaced.push(relation.from.clone());
                    }
                }
                next += 1;
            }
            if replaced.contains(&to.id) {
                return Err(DomainError::Invalid {
                    field: "relation",
                    reason: "that record already replaces this one".to_string(),
                });
            }
        }
        let relation = Relation {
            id: self.ids.next(),
            from: from.id,
            to: to.id,
            kind,
            reason: reason.trim().to_string(),
            created_by: self.actor.clone(),
            created_at: self.clock.now(),
        };
        store.put(&project.id, &relation)?;
        Ok(Linked {
            relation,
            from: from.name,
            to: to.name,
        })
    }

    fn recorded_relations(
        &self,
        project: &Project,
        store: &dyn RelationStore,
    ) -> DomainResult<Vec<Relation>> {
        let mut relations = store.list(&project.id)?;
        let decisions = self.decisions.list(&project.id)?;
        relations.extend(decisions.iter().filter_map(|decision| {
            Some(Relation {
                id: decision.id.clone(),
                from: decision.superseded_by.clone()?,
                to: decision.id.clone(),
                kind: RelationKind::Replaces,
                reason: "supersedes".to_string(),
                created_by: decision.created_by.clone(),
                created_at: decision.superseded_at.unwrap_or(decision.updated_at),
            })
        }));
        relations.sort_by_key(|relation| relation.created_at);
        Ok(relations)
    }

    pub fn relations(
        &self,
        project_ref: &str,
        store: &dyn RelationStore,
    ) -> DomainResult<Vec<Relation>> {
        let project = self.project(project_ref)?;
        let alive: HashSet<Id> = self
            .entries
            .list(&project.id)?
            .into_iter()
            .filter(|entry| !entry.audit.is_deleted())
            .map(|entry| entry.id)
            .chain(
                self.decisions
                    .list(&project.id)?
                    .into_iter()
                    .filter(|decision| !decision.audit.is_deleted())
                    .map(|decision| decision.id),
            )
            .collect();
        let mut relations = self.recorded_relations(&project, store)?;
        relations.retain(|relation| {
            alive.contains(&relation.from) && alive.contains(&relation.to)
        });
        Ok(relations)
    }

    pub fn links_of(
        &self,
        project_ref: &str,
        reference: &str,
        store: &dyn RelationStore,
    ) -> DomainResult<Vec<Linked>> {
        let project = self.project(project_ref)?;
        let own = self.linkable(&project, reference)?;
        let entries = self.entries.list(&project.id)?;
        let decisions = self.decisions.list(&project.id)?;
        let name = |id: &Id| {
            if let Some(decision) = decisions.iter().find(|decision| &decision.id == id) {
                return format!("ADR-{:04}", decision.number);
            }
            entries
                .iter()
                .find(|entry| &entry.id == id)
                .and_then(|entry| entry.slug.as_ref())
                .map_or_else(|| id.to_string(), ToString::to_string)
        };
        Ok(self
            .relations(project_ref, store)?
            .into_iter()
            .filter(|relation| relation.from == own.id || relation.to == own.id)
            .map(|relation| Linked {
                from: name(&relation.from),
                to: name(&relation.to),
                relation,
            })
            .collect())
    }
}
