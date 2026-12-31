use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::bail;
use folio_adapter_git::git_output;
use folio_application::{Choice, Folio, Target};
use folio_domain::{CapturePolicy, EntryKind, HandoffOutcome, SessionStatus, Status};

use super::checkout::checkout_of;
use super::provenance::current_provenance;
use crate::cli::SessionCommand;
use crate::failure::Failure;
use crate::marker::Binding;
use crate::scope::{self, resolve_project};
use crate::{marker, output, runtime, usage};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: SessionCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::optional(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        SessionCommand::Start { ticket } => {
            let project = resolve_project(&folio, &scope::needed(project)?)?;
            let checkout = checkout_of(&env::current_dir()?);
            let ticket = match resolve_session_ticket(&root, &folio, &project, &checkout, ticket)? {
                Choice::Found(ticket) => ticket,
                Choice::Several(tickets) => bail!(Failure::rejected(format!(
                    "several tickets are in progress: {}; pass --ticket",
                    tickets
                        .iter()
                        .map(|ticket| ticket.slug.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))),
                Choice::Nothing => bail!(Failure::not_found(
                    "no ticket for this checkout; pass --ticket"
                )),
            };
            marker::set(
                &root,
                &checkout,
                Binding::made_now(ticket.id.as_str(), current_provenance().session()),
            )?;
            let resume = folio.resume(project.slug.as_str(), ticket.slug.as_str())?;
            let text = if output::is_json() {
                output::resume(&resume);
                None
            } else {
                Some(output::resume_compact(&resume))
            };
            usage::resumed(&root, resume.ticket.id.as_str(), text.as_deref());
        }
        SessionCommand::End => {
            let checkout = checkout_of(&env::current_dir()?);
            match marker::take(&root, &checkout)? {
                Some(Binding { ticket: id, .. }) => {
                    let name = folio
                        .locate(None, Target::Ticket, &id)
                        .and_then(|project| folio.ticket_ref(&project, &id))
                        .map_or(id, |ticket| ticket.slug.to_string());
                    println!("ended session on {name}");
                }
                None => println!("no active session"),
            }
        }
        SessionCommand::List { all, live } => {
            let projects = match project.filter(|_| !all) {
                Some(reference) => vec![resolve_project(&folio, &reference)?],
                None => folio.list_projects()?,
            };
            let mut sessions = Vec::new();
            for project in &projects {
                sessions.extend(folio.with_capture_levels(project, folio.list_sessions(project)?)?);
            }
            if live {
                sessions.retain(|listed| listed.session.status == SessionStatus::Live);
            }
            sessions.sort_by_key(|listed| std::cmp::Reverse(listed.session.started_at));
            output::session_list(&sessions);
        }
        SessionCommand::Show { session } => {
            let project = resolve_project(&folio, &scope::needed(project)?)?;
            let session = folio.session(&project, &session)?;
            let events = folio.events_of(&session)?;
            output::session_detail(&folio.with_capture_level(&project, session)?, &events);
        }
        SessionCommand::Attach { session, ticket } => {
            let project = resolve_project(&folio, &scope::needed(project)?)?;
            let session = folio.attach_session(&project, &session, &ticket)?;
            output::session(&folio.with_capture_level(&project, session)?);
        }
        SessionCommand::Summarize {
            session,
            handoff,
            outcome,
        } => {
            let project = resolve_project(&folio, &scope::needed(project)?)?;
            let kind = if handoff {
                EntryKind::Handoff
            } else {
                EntryKind::Log
            };
            let outcome = if handoff {
                Some(HandoffOutcome::parse(
                    outcome.as_deref().unwrap_or("succeeded"),
                )?)
            } else {
                None
            };
            let entry = folio.summarize_session(&project, &session, kind, outcome)?;
            output::entry(&entry);
        }
        SessionCommand::Blob { session, blob } => {
            let project = resolve_project(&folio, &scope::needed(project)?)?;
            let session = folio.session(&project, &session)?;
            let bytes = folio.session_blob(&session, &blob)?;
            std::io::stdout().write_all(&bytes)?;
        }
        SessionCommand::Snapshot { session } => {
            let project = resolve_project(&folio, &scope::needed(project)?)?;
            let mut session = folio.session(&project, &session)?;
            if project.capture != CapturePolicy::Full {
                bail!(Failure::rejected("snapshots need the full capture policy"));
            }
            if !crate::capture::snapshot(&root, &folio, &mut session)? {
                bail!("session working directory is not a usable git repository");
            }
            let events = folio.events_of(&session)?;
            output::session_detail(&folio.with_capture_level(&project, session)?, &events);
        }
    }
    Ok(())
}

pub(crate) fn ticket_handed_off_by(
    session: &str,
    root: &Path,
    folio: &Folio,
    project: &folio_domain::Project,
    checkout: &Path,
) -> anyhow::Result<Option<String>> {
    if env::var("FOLIO_TICKET").is_ok() {
        return Ok(None);
    }
    let Some(handoff) = folio.last_handoff_of_session(project.slug.as_str(), session)? else {
        return Ok(None);
    };
    let is_rebound = marker::get(root, checkout)?
        .is_some_and(|binding| binding.replaces_choice_of(session, handoff.created_at));
    Ok(handoff
        .ticket_id
        .filter(|_| !is_rebound)
        .map(|ticket| ticket.to_string()))
}

pub(crate) fn resolve_session_ticket(
    root: &Path,
    folio: &Folio,
    project: &folio_domain::Project,
    checkout: &Path,
    explicit: Option<String>,
) -> anyhow::Result<Choice> {
    let explicit = explicit.or_else(|| env::var("FOLIO_TICKET").ok());
    if explicit.is_none()
        && let Some(binding) = marker::get(root, checkout)?
        && let Ok(ticket) = folio.ticket_ref(project, &binding.ticket)
        && !matches!(ticket.status, Status::Done | Status::Cancelled)
    {
        return Ok(Choice::Found(Box::new(ticket)));
    }
    let branch = git_output(checkout, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    Ok(folio.choose_ticket(project, explicit.as_deref(), &branch)?)
}
