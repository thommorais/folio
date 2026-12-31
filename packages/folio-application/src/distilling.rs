use std::collections::BTreeMap;

use folio_domain::{DecisionContent, DomainError, DomainResult, EntryKind, Slug};

use crate::Folio;
use crate::input::{EntryOrigin, NewDecision, NewEntry, NewKnowledge};

pub const ATTRIBUTIONS: [&str; 3] = ["human-decision", "agent-suggestion", "mixed"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateKind {
    Decision,
    Doc,
    Knowledge,
}

impl CandidateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CandidateKind::Decision => "decision",
            CandidateKind::Doc => "doc",
            CandidateKind::Knowledge => "knowledge",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub kind: CandidateKind,
    pub title: String,
    pub body: String,
    pub attribution: String,
    pub meta: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct Proposal {
    pub candidate: Candidate,
    pub exists: bool,
}

impl Folio {
    pub fn distill(
        &self,
        project_ref: &str,
        session: &str,
        candidates: Vec<Candidate>,
        apply: bool,
    ) -> DomainResult<Vec<Proposal>> {
        let project = self.project(project_ref)?;
        for candidate in &candidates {
            check(candidate)?;
        }
        let link = format!("session {session}");
        let decisions = self.decisions.list(&project.id)?;
        let entries = self.raw.entries.list(&project.id)?;
        let knowledge = self.raw.knowledge.list()?;
        let from_here = |meta: &BTreeMap<String, String>| {
            meta.get("source").is_some_and(|source| source == "distill")
                && meta.get("session").is_some_and(|value| value == session)
        };
        let mut proposals: Vec<Proposal> = Vec::new();
        for candidate in candidates {
            let title = candidate.title.trim();
            let exists = proposals.iter().any(|proposal| {
                proposal.candidate.kind == candidate.kind
                    && proposal.candidate.title.trim() == title
            }) || match candidate.kind {
                CandidateKind::Decision => decisions.iter().any(|decision| {
                    decision.content.title == title && decision.content.links.contains(&link)
                }),
                CandidateKind::Doc => entries.iter().any(|entry| {
                    entry.kind == EntryKind::Doc && entry.title == title && from_here(&entry.meta)
                }),
                CandidateKind::Knowledge => knowledge
                    .iter()
                    .any(|note| note.title == title && from_here(&note.meta)),
            };
            proposals.push(Proposal { candidate, exists });
        }
        if apply {
            for proposal in proposals.iter().filter(|proposal| !proposal.exists) {
                self.accept(project.slug.as_str(), session, &proposal.candidate)?;
            }
        }
        Ok(proposals)
    }

    fn accept(&self, project: &str, session: &str, candidate: &Candidate) -> DomainResult<()> {
        let mut meta = candidate.meta.clone();
        meta.insert("source".to_string(), "distill".to_string());
        meta.insert("session".to_string(), session.to_string());
        meta.insert("attribution".to_string(), candidate.attribution.clone());
        match candidate.kind {
            CandidateKind::Decision => {
                let context = format!(
                    "{}\n\nAttribution: {}",
                    candidate.body.trim(),
                    candidate.attribution
                );
                let content = DecisionContent::create(
                    candidate.title.clone(),
                    context,
                    Vec::new(),
                    Vec::new(),
                    "",
                    "",
                    "",
                    Vec::new(),
                    Vec::new(),
                    vec![format!("session {session}")],
                )?;
                self.create_decision(
                    project,
                    NewDecision {
                        content,
                        issue: None,
                        interview_id: None,
                        question_id: String::new(),
                        supersedes: None,
                        created_by: self.actor.clone(),
                        slug: None,
                    },
                )?;
            }
            CandidateKind::Doc => {
                self.write_entry(NewEntry {
                    origin: EntryOrigin::default(),
                    project: project.to_string(),
                    kind: EntryKind::Doc,
                    ticket: None,
                    plan: None,
                    title: Some(candidate.title.clone()),
                    slug: None,
                    body: candidate.body.clone(),
                    tags: Vec::new(),
                    outcome: None,
                    meta,
                })?;
            }
            CandidateKind::Knowledge => {
                self.create_knowledge(NewKnowledge {
                    title: candidate.title.clone(),
                    body: candidate.body.clone(),
                    meta,
                    ..NewKnowledge::default()
                })?;
            }
        }
        Ok(())
    }
}

fn check(candidate: &Candidate) -> DomainResult<()> {
    let invalid = |field, reason: String| Err(DomainError::Invalid { field, reason });
    let title = candidate.title.trim();
    if title.is_empty() || title.chars().count() > 200 {
        return invalid(
            "title",
            "every candidate needs a title of up to 200".to_string(),
        );
    }
    Slug::from_title(title)?;
    if candidate.body.trim().is_empty() || candidate.body.chars().count() > 19_000 {
        return invalid("body", format!("{title}: give a body of up to 19000"));
    }
    if !ATTRIBUTIONS.contains(&candidate.attribution.as_str()) {
        return invalid(
            "attribution",
            format!("{title}: use {}", ATTRIBUTIONS.join(", ")),
        );
    }
    if candidate.kind == CandidateKind::Decision && !candidate.meta.is_empty() {
        return invalid(
            "meta",
            format!("{title}: a decision takes no unit_type or importance"),
        );
    }
    Ok(())
}
