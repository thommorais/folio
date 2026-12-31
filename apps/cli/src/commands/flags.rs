use std::path::{Path, PathBuf};
use std::{env, fs};

use folio_adapter_git::git_output;
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::SessionStore;
use folio_domain::TicketFilter;
use folio_domain::flags::{Flag, FlagKind, FlagLimits};

use super::checkout_of;
use crate::{
    output, runtime,
    scope::{self, resolve_project, workspace_root},
};

pub(super) fn list(
    root: Option<PathBuf>,
    project: Option<String>,
    stale_days: i64,
    orphan_days: i64,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let project = resolve_project(&store, &scope::require(&root, project)?)?;
    let folio = runtime::build(root.clone());
    let sessions = SessionStore::list(&store, &project.id)?;
    let limits = FlagLimits {
        stale_days,
        orphan_days,
        ..Default::default()
    };
    let mut found = folio.flags(project.slug.as_str(), &sessions, limits)?;
    found.extend(drift(&root, &folio, &project)?);
    output::flags(&found);
    Ok(())
}

fn drift(
    root: &Path,
    folio: &folio_application::Folio,
    project: &folio_domain::Project,
) -> anyhow::Result<Vec<Flag>> {
    let directory = env::current_dir()?;
    let bound = scope::select(root, &directory)?
        .map(|selection| scope::short_name(root, selection.project))
        .transpose()?
        .is_some_and(|selected| selected == project.slug.as_str());
    let checkout = checkout_of(&directory);
    let workspace = checkout_of(root);
    let Some(current) = checkout
        .to_str()
        .filter(|_| bound && fs::canonicalize(&checkout).ok() != fs::canonicalize(&workspace).ok())
        .and_then(|path| git_output(path, &["branch", "--show-current"]).ok())
        .filter(|branch| !branch.is_empty())
    else {
        return Ok(Vec::new());
    };
    let filter = TicketFilter {
        statuses: vec![folio_domain::Status::InProgress],
        ..Default::default()
    };
    let mut found = Vec::new();
    for ticket in folio.list_tickets(project.slug.as_str(), &filter)? {
        let resume = folio.resume(project.slug.as_str(), ticket.slug.as_str())?;
        let Some(handoff) = resume.handoff else {
            continue;
        };
        if !handoff.branch.is_empty() && handoff.branch != current {
            let branch = &handoff.branch;
            found.push(Flag {
                kind: FlagKind::Drift,
                record: "ticket",
                id: ticket.id.to_string(),
                slug: ticket.slug.to_string(),
                title: ticket.title.clone(),
                reason: format!("handoff was written on {branch}, this checkout is on {current}"),
                at: handoff.created_at,
            });
        }
    }
    Ok(found)
}
