use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::bail;
use folio_application::{EntryOrigin, EntryUpdate, NewEntry, Target};
use folio_domain::{DomainError, EntryFilter, EntryKind};

use super::checkout::checkout_branch;
use super::handoff::open_pull_request;
use super::input::{
    classified, day_or_time, paged, project_of, read_optional, read_text, reference_or_none,
    refuse_empty,
};
use super::provenance::stamped_provenance;
use crate::cli::EntryCommand;
use crate::failure::Failure;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    kind: EntryKind,
    command: EntryCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let reference = match &command {
        EntryCommand::Create { .. } | EntryCommand::List { .. } | EntryCommand::Restore { .. } => {
            None
        }
        EntryCommand::Show { entry }
        | EntryCommand::Append { entry, .. }
        | EntryCommand::Update { entry, .. }
        | EntryCommand::Archive { entry }
        | EntryCommand::Unarchive { entry }
        | EntryCommand::Delete { entry } => Some((Target::Entry(kind), entry.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        EntryCommand::Create {
            title,
            body,
            ticket,
            plan,
            slug,
            tags,
            branch,
            pr,
            external_ref,
            classify,
        } => {
            refuse_origin(kind, &[&branch, &pr, &external_ref])?;
            let origin = if kind == EntryKind::Journal {
                entry_origin(&root, branch, pr, external_ref)
            } else {
                EntryOrigin::default()
            };
            let input = NewEntry {
                origin,
                project,
                kind,
                ticket,
                plan,
                title: Some(title),
                slug,
                body: read_text(&body)?,
                tags,
                outcome: None,
                meta: classified(stamped_provenance(&root).into(), &classify)?,
            };
            output::entry(&folio.write_entry(input)?);
        }
        EntryCommand::List {
            ticket,
            query,
            plan,
            tags,
            branch,
            external_ref,
            since,
            until,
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
                kind: Some(kind),
                ticket_id,
                plan_id,
                tags,
                query,
                branch,
                external_ref,
                since: since
                    .as_deref()
                    .map(|value| day_or_time(value, false))
                    .transpose()?,
                until: until
                    .as_deref()
                    .map(|value| day_or_time(value, true))
                    .transpose()?,
                archived: archive.filter(),
                deleted,
            };
            output::entry_list(&paged(folio.list_entries(&project, &filter)?, &page));
        }
        EntryCommand::Restore { entry } => {
            output::entry(&folio.restore_entry(&project, kind, &entry)?);
        }
        EntryCommand::Archive { entry } => {
            let found = folio.get_entry_of_kind(&project, kind, &entry)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), true)?);
        }
        EntryCommand::Unarchive { entry } => {
            let found = folio.get_entry_of_kind(&project, kind, &entry)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), false)?);
        }
        EntryCommand::Show { entry } => {
            let found = match folio.get_entry_of_kind(&project, kind, &entry) {
                Err(DomainError::NotFound(_)) => folio.get_entry(&project, &entry)?,
                other => other?,
            };
            output::entry(&found);
        }
        EntryCommand::Append {
            entry,
            section,
            section_flag,
        } => {
            let section = read_text(&section.or(section_flag).unwrap_or_default())?;
            output::entry(&folio.append_entry(&project, kind, &entry, &section)?);
        }
        EntryCommand::Update {
            entry,
            slug,
            title,
            body,
            ticket,
            tags,
            branch,
            pr,
            external_ref,
            classify,
        } => {
            refuse_origin(kind, &[&branch, &pr, &external_ref])?;
            let update = EntryUpdate {
                meta: classified(BTreeMap::new(), &classify)?,
                slug,
                title,
                body: read_optional(body)?,
                ticket: ticket.map(reference_or_none),
                tags,
                branch,
                pr,
                external_ref,
            };
            refuse_empty(&update)?;
            output::entry(&folio.update_entry(&project, kind, &entry, update)?);
        }
        EntryCommand::Delete { entry } => {
            output::removal(&folio.delete_entry(&project, kind, &entry)?);
        }
    }
    Ok(())
}

fn refuse_origin(kind: EntryKind, values: &[&Option<String>]) -> anyhow::Result<()> {
    if kind != EntryKind::Journal && values.iter().any(|value| value.is_some()) {
        bail!(Failure::rejected(
            "--branch, --pr and --external-ref belong to a journal entry"
        ));
    }
    Ok(())
}

fn entry_origin(
    workspace: &Path,
    branch: Option<String>,
    pr: Option<String>,
    external_ref: Option<String>,
) -> EntryOrigin {
    let checkout = checkout_branch(workspace);
    let pr = pr.unwrap_or_else(|| match checkout {
        Some(_) => open_pull_request().unwrap_or_default(),
        None => String::new(),
    });
    EntryOrigin {
        branch: branch.or(checkout).unwrap_or_default(),
        pr,
        external_ref: external_ref.unwrap_or_default(),
    }
}
