use std::path::{Path, PathBuf};

use anyhow::bail;
use folio_application::{NewEntry, Target};
use folio_domain::{DomainError, EntryFilter, EntryKind, HandoffOutcome, Provenance};

use super::input::{paged, project_of, read_text, ticket_or_plan};
use super::provenance::stamped_provenance;
use crate::cli::{Evidence, LogCommand, WorklogCommand};
use crate::failure::Failure;
use crate::{output, runtime, scope};

pub(super) fn worklog(
    root: Option<PathBuf>,
    project: Option<String>,
    command: WorklogCommand,
) -> anyhow::Result<()> {
    let (body, ticket, plan, evidence) = match command {
        WorklogCommand::Write {
            body,
            body_flag,
            ticket,
            plan,
            evidence,
        } => (
            body.or(body_flag).unwrap_or_default(),
            ticket,
            plan,
            evidence,
        ),
        WorklogCommand::List {
            ticket,
            plan,
            query,
            archive,
            deleted,
            page,
        } => {
            return logs(
                root,
                project,
                LogCommand::List {
                    ticket,
                    plan,
                    query,
                    archive,
                    deleted,
                    page,
                },
            );
        }
        WorklogCommand::Attach { log, output, check } => {
            return attach(root, project, &log, &check, &output);
        }
        WorklogCommand::Delete { log } => {
            return logs(root, project, LogCommand::Delete { log });
        }
    };
    let root = scope::workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    if ticket.is_some() && plan.is_some() {
        bail!(Failure::rejected("give --ticket or --plan, not both"));
    }
    if ticket.is_none() && plan.is_none() {
        bail!(Failure::rejected("give --ticket or --plan"));
    }
    let selected = scope::optional(&root, project.clone())?;
    let folio = runtime::build(root.clone());
    let project = match (project, ticket_or_plan(ticket.as_deref(), plan.as_deref())) {
        (None, Some((target, reference))) => {
            let nearest = folio.locate(selected.as_deref(), target, reference)?;
            let holds = match target {
                Target::Plan => folio.plan_ref(&nearest, reference).map(|_| ()),
                _ => folio.ticket_ref(&nearest, reference).map(|_| ()),
            };
            match holds {
                Err(DomainError::NotFound(_)) => folio.locate(None, target, reference)?,
                other => {
                    other?;
                    nearest
                }
            }
            .slug
            .to_string()
        }
        _ => scope::needed(selected)?,
    };
    let entry = folio.write_entry(NewEntry {
        origin: Default::default(),
        project,
        kind: EntryKind::Log,
        ticket,
        plan,
        title: None,
        slug: None,
        body: read_text(&body)?,
        tags: Vec::new(),
        outcome: None,
        meta: evidence_provenance(&root, evidence)?.into(),
    })?;
    if output::is_json() {
        output::entry(&entry);
    } else {
        println!("{}", entry.id);
    }
    Ok(())
}

fn attach(
    root: Option<PathBuf>,
    project: Option<String>,
    log: &str,
    check: &str,
    output: &str,
) -> anyhow::Result<()> {
    let text = read_text(output)?;
    let root = scope::workspace_root(root)?;
    let reference = Some((Target::Entry(EntryKind::Log), log));
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let kept = runtime::build(root).keep_check_log(&project, log, check, &text)?;
    output::kept_log(check, kept);
    Ok(())
}

fn evidence_provenance(root: &Path, evidence: Evidence) -> anyhow::Result<Provenance> {
    let mut provenance = stamped_provenance(root);
    if let (Some(run_id), Some(passed), Some(failed)) =
        (evidence.run_id, evidence.passed, evidence.failed)
    {
        provenance.set_verify_run(run_id, passed, failed, evidence.checks)?;
        if let Some(at) = evidence.ran_at {
            provenance.set_ran_at(at);
        }
    }
    Ok(provenance)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn note(
    root: Option<PathBuf>,
    body: String,
    project: Option<String>,
    ticket: Option<String>,
    plan: Option<String>,
    kind: Option<String>,
    title: Option<String>,
    tags: Vec<String>,
    outcome: Option<String>,
    resolve: bool,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    if let Some(ticket) = ticket.as_deref().filter(|_| resolve) {
        let closed = folio.resolve_ticket(&project, ticket, &read_text(&body)?, None)?;
        output::ticket(&closed);
        return Ok(());
    }
    let kind = match kind.as_deref() {
        Some("auto") | None if title.is_some() => EntryKind::Doc,
        Some("auto") | None if outcome.is_some() => EntryKind::Handoff,
        Some("auto") | None if ticket.is_some() || plan.is_some() => EntryKind::Log,
        Some("auto") | None => EntryKind::Journal,
        Some(value) => EntryKind::parse(value)?,
    };
    let outcome = match (kind, outcome) {
        (EntryKind::Handoff, Some(outcome)) => Some(HandoffOutcome::parse(&outcome)?),
        (EntryKind::Handoff, None) => bail!(Failure::rejected(
            "--outcome is required for a handoff note"
        )),
        (_, Some(_)) => bail!(Failure::rejected(
            "--outcome is only valid for a handoff note"
        )),
        (_, None) => None,
    };
    let body = read_text(&body)?;
    let title = match (kind, title) {
        (EntryKind::Journal | EntryKind::Doc, None) => Some(
            body.lines()
                .next()
                .unwrap_or_default()
                .trim()
                .chars()
                .take(200)
                .collect::<String>(),
        ),
        (_, title) => title,
    };
    let entry = folio.write_entry(NewEntry {
        origin: Default::default(),
        project,
        kind,
        ticket,
        plan,
        title,
        slug: None,
        body,
        tags,
        outcome,
        meta: stamped_provenance(&root).into(),
    })?;
    output::entry(&entry);
    Ok(())
}

pub(super) fn logs(
    root: Option<PathBuf>,
    project: Option<String>,
    command: LogCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let reference = match &command {
        LogCommand::Write { ticket, plan, .. } | LogCommand::List { ticket, plan, .. } => {
            ticket_or_plan(ticket.as_deref(), plan.as_deref())
        }
        LogCommand::Restore { .. } => None,
        LogCommand::Delete { log }
        | LogCommand::Archive { log }
        | LogCommand::Unarchive { log } => Some((Target::Entry(EntryKind::Log), log.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        LogCommand::Write {
            body,
            ticket,
            plan,
            tags,
        } => {
            if ticket.is_some() == plan.is_some() {
                bail!(Failure::rejected("pass exactly one of --ticket or --plan"));
            }
            let input = NewEntry {
                origin: Default::default(),
                project,
                kind: EntryKind::Log,
                ticket,
                plan,
                title: None,
                slug: None,
                body: read_text(&body)?,
                tags,
                outcome: None,
                meta: stamped_provenance(&root).into(),
            };
            output::entry(&folio.write_entry(input)?);
        }
        LogCommand::List {
            ticket,
            plan,
            query,
            archive,
            deleted,
            page,
        } => {
            let project_record = folio.project_ref(&project)?;
            let ticket_id = match ticket.as_deref() {
                Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                None => None,
            };
            let plan_id = match plan.as_deref() {
                Some(reference) => Some(folio.plan_ref(&project_record, reference)?.id),
                None => None,
            };
            let filter = EntryFilter {
                kind: Some(EntryKind::Log),
                ticket_id,
                plan_id,
                query,
                archived: archive.filter(),
                deleted,
                ..EntryFilter::default()
            };
            output::entry_list(&paged(folio.list_entries(&project, &filter)?, &page));
        }
        LogCommand::Restore { log } => {
            output::entry(&folio.restore_entry(&project, EntryKind::Log, &log)?);
        }
        LogCommand::Archive { log } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Log, &log)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), true)?);
        }
        LogCommand::Unarchive { log } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Log, &log)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), false)?);
        }
        LogCommand::Delete { log } => {
            output::removal(&folio.delete_entry(&project, EntryKind::Log, &log)?);
        }
    }
    Ok(())
}
