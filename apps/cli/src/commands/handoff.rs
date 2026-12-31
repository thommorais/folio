use std::env;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use folio_adapter_git::GitHistory;
use folio_application::{
    EntryOrigin, Folio, HandedOff, HandoffMode, HandoffRequest, NewEntry, Target,
};
use folio_domain::audit::Archived;
use folio_domain::{EntryKind, EntrySource, HandoffOutcome, Id, Status, Ticket};

use super::checkout::{checkout_branch, checkout_of, current_checkout};
use super::input::{paged, project_of, read_text};
use super::provenance::{current_provenance, stamp_model, stamped_provenance};
use crate::cli::{Drafting, HandoffCommand};
use crate::{draft, marker, output, runtime, scope, usage};

const PULL_REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) struct Stop {
    pub(super) root: PathBuf,
    pub(super) project: String,
    pub(super) ticket: String,
    pub(super) mode: HandoffMode,
    pub(super) from: Option<PathBuf>,
    pub(super) outcome: HandoffOutcome,
    pub(super) allow_dirty: bool,
    pub(super) hook_session: Option<String>,
}

pub(super) fn stop(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: String,
    note: Option<String>,
    drafting: Drafting,
    outcome: String,
    allow_dirty: bool,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let mode = match note {
        Some(note) => HandoffMode::Note(read_text(&note)?),
        None if drafting.draft => HandoffMode::Preview,
        None if drafting.auto => HandoffMode::Draft {
            keep_written: false,
        },
        None => HandoffMode::Finished,
    };
    let request = Stop {
        root,
        project,
        ticket,
        mode,
        from: drafting.from,
        outcome: HandoffOutcome::parse(&outcome)?,
        allow_dirty,
        hook_session: None,
    };
    match hand_off(request)? {
        HandedOff::Preview(body) => print!("{body}"),
        HandedOff::Written(entry) if output::is_json() => output::entry(&entry),
        HandedOff::Written(entry) => println!(
            "{}\nnext: folio resume {}",
            entry.id,
            entry.ticket_id.as_ref().map(Id::as_str).unwrap_or_default()
        ),
        HandedOff::Kept => {}
    }
    Ok(())
}

pub(super) fn hand_off(request: Stop) -> anyhow::Result<HandedOff> {
    let Stop {
        root,
        project,
        ticket,
        mode,
        from,
        outcome,
        allow_dirty,
        hook_session,
    } = request;
    let mut provenance = current_provenance();
    let checkout = current_checkout(&root)?;
    let transcript = from.as_deref().map(draft::transcript).transpose()?;
    if let Some(transcript) = &transcript {
        provenance.set_session(&transcript.session);
    }
    let from_hook = hook_session.is_some();
    if let Some(session) = hook_session {
        provenance.set_source(EntrySource::Hook);
        provenance.set_session(session);
    }
    stamp_model(&root, &mut provenance);

    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    Ok(folio.hand_off(
        HandoffRequest {
            project,
            ticket,
            mode,
            outcome,
            allow_dirty,
            checkout,
            last_message: transcript.and_then(|transcript| transcript.last_message),
            provenance,
        },
        &GitHistory::new("."),
        || (!from_hook).then(open_pull_request).flatten(),
    )?)
}

pub(super) fn handoffs(
    root: Option<PathBuf>,
    project: Option<String>,
    command: HandoffCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let reference = match &command {
        HandoffCommand::Write { ticket, .. } => Some((Target::Ticket, ticket.as_str())),
        HandoffCommand::List { ticket, .. } => {
            ticket.as_deref().map(|ticket| (Target::Ticket, ticket))
        }
        HandoffCommand::Archive { handoff } | HandoffCommand::Unarchive { handoff } => {
            Some((Target::Entry(EntryKind::Handoff), handoff.as_str()))
        }
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        HandoffCommand::Write {
            ticket,
            body,
            outcome,
            tags,
        } => {
            let input = NewEntry {
                origin: EntryOrigin {
                    branch: checkout_branch(&root).unwrap_or_default(),
                    ..Default::default()
                },
                project,
                kind: EntryKind::Handoff,
                ticket: Some(ticket),
                plan: None,
                title: None,
                slug: None,
                body: read_text(&body)?,
                tags,
                outcome: Some(HandoffOutcome::parse(&outcome)?),
                meta: stamped_provenance(&root).into(),
            };
            output::entry(&folio.write_entry(input)?);
        }
        HandoffCommand::List {
            ticket,
            all,
            archived,
            page,
        } => {
            let shown = Archived::from_flags(all, archived);
            let mut handoffs = match ticket {
                Some(ticket) => folio.entries_for_ticket(&project, &ticket, EntryKind::Handoff)?,
                None => folio.list_handoffs(&project, all || archived, shown)?,
            };
            handoffs.retain(|handoff| shown.keeps(&handoff.audit));
            output::entry_list(&paged(handoffs, &page));
        }
        HandoffCommand::Archive { handoff } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Handoff, &handoff)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), true)?);
        }
        HandoffCommand::Unarchive { handoff } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Handoff, &handoff)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), false)?);
        }
    }
    Ok(())
}

pub(super) fn resume(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: Option<String>,
    compact: bool,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let Some(ticket) = ticket else {
        let project = project_of(&root, project, None)?;
        output::overview(&runtime::build(root).overview(&project)?);
        return Ok(());
    };
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let folio = runtime::build(root.clone());
    let resume = folio.resume(&project, &ticket)?;
    let text = if compact && !output::is_json() {
        Some(output::resume_compact(&resume))
    } else {
        output::resume(&resume);
        None
    };
    usage::resumed(&root, resume.ticket.id.as_str(), text.as_deref());
    if let Some(bound) = other_bound_ticket(&root, &folio, &resume.ticket) {
        eprintln!(
            "folio: this checkout is bound to {}; to work on this ticket, run `folio session start --ticket {}`",
            bound.slug, resume.ticket.slug
        );
    }
    Ok(())
}

fn other_bound_ticket(root: &Path, folio: &Folio, resumed: &Ticket) -> Option<Ticket> {
    let checkout = checkout_of(&env::current_dir().ok()?);
    let binding = marker::get(root, &checkout).ok()??;
    let project = folio.locate(None, Target::Ticket, &binding.ticket).ok()?;
    let bound = folio.ticket_ref(&project, &binding.ticket).ok()?;
    let is_open = !matches!(bound.status, Status::Done | Status::Cancelled);
    (is_open && bound.id != resumed.id).then_some(bound)
}

pub(super) fn open_pull_request() -> Option<String> {
    let mut child = std::process::Command::new("gh")
        .args(["pr", "view", "--json", "url"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + PULL_REQUEST_TIMEOUT;
    while child.try_wait().ok()?.is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    let view: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    view["url"].as_str().map(str::to_string)
}
