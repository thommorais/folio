use folio_domain::audit::Archived;
use folio_domain::{
    DomainError, DomainResult, Entry, EntryKind, HandoffOutcome, Provenance, Ticket,
};

use crate::evidence::{Checkout, Evidence, draft};
use crate::ports::CommitHistory;
use crate::{EntryOrigin, EntryUpdate, Folio, NewEntry};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffMode {
    Note(String),
    Preview,
    Draft { keep_written: bool },
    Finished,
}

#[derive(Clone, Debug)]
pub struct HandoffRequest {
    pub project: String,
    pub ticket: String,
    pub mode: HandoffMode,
    pub outcome: HandoffOutcome,
    pub allow_dirty: bool,
    pub checkout: Option<Checkout>,
    pub last_message: Option<String>,
    pub provenance: Provenance,
}

#[derive(Clone, Debug)]
pub enum HandedOff {
    Preview(String),
    Written(Box<Entry>),
    Kept,
}

struct Earlier {
    draft: Option<Entry>,
    finished: Vec<Entry>,
    session_finished: bool,
}

impl Folio {
    pub fn hand_off(
        &self,
        request: HandoffRequest,
        history: &dyn CommitHistory,
        pull_request: impl FnOnce() -> Option<String>,
    ) -> DomainResult<HandedOff> {
        let provenance = stamped(&request)?;
        let HandoffRequest {
            project,
            ticket,
            mode,
            outcome,
            checkout,
            last_message,
            ..
        } = request;
        let ticket = self.get_ticket(&project, &ticket)?;
        let earlier = self.earlier_handoffs(&project, &ticket, provenance.session())?;
        if mode == (HandoffMode::Draft { keep_written: true }) && earlier.session_finished {
            return Ok(HandedOff::Kept);
        }
        let replaces_draft = matches!(mode, HandoffMode::Draft { .. } | HandoffMode::Finished);
        let is_preview = mode == HandoffMode::Preview;
        let body = match mode {
            HandoffMode::Note(note) => note,
            _ => {
                let resume = self.resume(&project, ticket.id.as_str())?;
                draft(
                    &Evidence {
                        checkout: checkout.as_ref(),
                        previous: earlier
                            .finished
                            .iter()
                            .max_by_key(|handoff| handoff.created_at),
                        open_children: &resume.open_children,
                        verify_run: resume.verify_run.as_ref(),
                        last_message: last_message.as_deref(),
                    },
                    history,
                )
            }
        };
        if is_preview {
            return Ok(HandedOff::Preview(body));
        }
        let branch = checkout.and_then(|checkout| checkout.branch);
        let pr = branch.as_ref().and_then(|_| pull_request());
        let origin = EntryOrigin {
            branch: branch.unwrap_or_default(),
            pr: pr.unwrap_or_default(),
            external_ref: String::new(),
        };
        let meta = provenance.into();
        let entry = match earlier.draft.filter(|_| replaces_draft) {
            Some(existing) => {
                let id = existing.id.as_str();
                self.replace_entry(&project, id, body, meta)?;
                self.update_entry(
                    &project,
                    EntryKind::Handoff,
                    id,
                    EntryUpdate {
                        branch: Some(origin.branch),
                        pr: Some(origin.pr),
                        ..EntryUpdate::default()
                    },
                )?
            }
            None => self.write_entry(NewEntry {
                origin,
                project,
                kind: EntryKind::Handoff,
                ticket: Some(ticket.id.to_string()),
                plan: None,
                title: None,
                slug: None,
                body,
                tags: Vec::new(),
                outcome: Some(outcome),
                meta,
            })?,
        };
        Ok(HandedOff::Written(Box::new(entry)))
    }

    pub fn last_handoff_of_session(
        &self,
        project: &str,
        session: &str,
    ) -> DomainResult<Option<Entry>> {
        Ok(self
            .list_handoffs(project, true, Archived::Include)?
            .into_iter()
            .filter(|handoff| handoff.session() == Some(session) && !handoff.is_draft())
            .max_by_key(|handoff| handoff.created_at))
    }

    fn earlier_handoffs(
        &self,
        project: &str,
        ticket: &Ticket,
        session: Option<&str>,
    ) -> DomainResult<Earlier> {
        let handoffs = self.entries_for_ticket(project, ticket.id.as_str(), EntryKind::Handoff)?;
        let of_session = |handoff: &Entry| session.is_some() && handoff.session() == session;
        let (drafts, finished): (Vec<_>, Vec<_>) = handoffs
            .into_iter()
            .partition(|handoff| of_session(handoff) && handoff.is_draft());
        Ok(Earlier {
            draft: drafts.into_iter().next(),
            session_finished: finished.iter().any(of_session),
            finished,
        })
    }
}

fn stamped(request: &HandoffRequest) -> DomainResult<Provenance> {
    let mut provenance = request.provenance.clone();
    let is_draft = matches!(request.mode, HandoffMode::Draft { .. });
    if let Some(checkout) = &request.checkout {
        provenance.set_commit(&checkout.head);
        if !checkout.uncommitted.is_empty() {
            let paths = checkout.uncommitted.join(", ");
            let is_refused = matches!(request.mode, HandoffMode::Note(_) | HandoffMode::Finished);
            if is_refused && !request.allow_dirty {
                return Err(DomainError::UncommittedChanges { paths });
            }
            provenance.set_uncommitted(paths);
            if is_draft {
                provenance.mark_dirty();
            }
        }
    }
    if is_draft {
        provenance.mark_draft();
    }
    provenance.set_outcome(request.outcome);
    Ok(provenance)
}
