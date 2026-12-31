use std::path::{Path, PathBuf};
use std::{env, fs};

use folio_adapter_git::git_output;
use folio_application::Folio;
use folio_domain::Project;
use folio_domain::flags::FlagLimits;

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
    let folio = runtime::build(root.clone());
    let project = resolve_project(&folio, &scope::require(&root, project)?)?;
    let sessions = folio.list_sessions(&project)?;
    let limits = FlagLimits {
        stale_days,
        orphan_days,
        ..Default::default()
    };
    let mut found = folio.flags(project.slug.as_str(), &sessions, limits)?;
    if let Some(branch) = checkout_branch(&root, &folio, &project)? {
        found.extend(folio.drift_flags(project.slug.as_str(), &branch)?);
    }
    output::flags(&found);
    Ok(())
}

fn checkout_branch(
    root: &Path,
    folio: &Folio,
    project: &Project,
) -> anyhow::Result<Option<String>> {
    let directory = env::current_dir()?;
    let bound = scope::select(root, &directory)?
        .map(|selection| scope::short_name(folio, &selection.project))
        .is_some_and(|selected| selected == project.slug.as_str());
    let checkout = checkout_of(&directory);
    let workspace = checkout_of(root);
    Ok(checkout
        .to_str()
        .filter(|_| bound && fs::canonicalize(&checkout).ok() != fs::canonicalize(&workspace).ok())
        .and_then(|path| git_output(path, &["branch", "--show-current"]).ok())
        .filter(|branch| !branch.is_empty()))
}
