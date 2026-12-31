use folio_domain::{DomainResult, Entry, EntryKind, EntrySource, Provenance, QuestionStatus};

use crate::evidence::{Checkout, Evidence, checkpoint};
use crate::ports::CommitHistory;
use crate::{EntryOrigin, Folio, NewEntry, Resume};

impl Folio {
    pub fn write_checkpoint(
        &self,
        project_ref: &str,
        ticket_ref: &str,
        checkout: Option<Checkout>,
        mut provenance: Provenance,
        history: &dyn CommitHistory,
    ) -> DomainResult<Option<Entry>> {
        let resume = self.resume(project_ref, ticket_ref)?;
        let body = checkpoint(
            &Evidence {
                checkout: checkout.as_ref(),
                previous: finished_handoff(&resume),
                open_children: &resume.open_children,
                verify_run: resume.verify_run.as_ref(),
                last_message: None,
            },
            open_questions(&resume),
            history,
        );
        let last = provenance.session().and_then(|session| {
            resume
                .logs
                .iter()
                .find(|log| log.comes_from(EntrySource::Hook, session))
        });
        if last.is_some_and(|log| log.body.trim_end() == body.trim_end()) {
            return Ok(None);
        }
        provenance.set_source(EntrySource::Hook);
        if let Some(checkout) = &checkout {
            provenance.set_commit(&checkout.head);
        }
        let branch = checkout.and_then(|checkout| checkout.branch);
        self.write_entry(NewEntry {
            origin: EntryOrigin {
                branch: branch.unwrap_or_default(),
                ..Default::default()
            },
            project: project_ref.to_string(),
            kind: EntryKind::Log,
            ticket: Some(resume.ticket.id.to_string()),
            plan: None,
            title: None,
            slug: None,
            body,
            tags: Vec::new(),
            outcome: None,
            meta: provenance.into(),
        })
        .map(Some)
    }
}

fn finished_handoff(resume: &Resume) -> Option<&Entry> {
    resume
        .written_handoff
        .as_ref()
        .or(resume.handoff.as_ref())
        .filter(|handoff| !handoff.is_draft())
}

fn open_questions(resume: &Resume) -> Vec<String> {
    resume
        .interviews
        .iter()
        .flat_map(|interview| {
            interview
                .questions
                .iter()
                .filter(|question| question.status == QuestionStatus::Open)
                .map(|question| format!("{} {}: {}", interview.slug, question.id, question.title))
        })
        .collect()
}
