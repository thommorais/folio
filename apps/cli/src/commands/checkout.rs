use std::fs;
use std::path::{Path, PathBuf};

use folio_adapter_git::git_output;
use folio_application::Checkout;

pub(super) fn current_checkout(workspace: &Path) -> anyhow::Result<Option<Checkout>> {
    if !in_other_checkout(workspace) {
        return Ok(None);
    }
    let Ok(head) = git_output(".", &["rev-parse", "HEAD"]) else {
        return Ok(None);
    };
    Ok(Some(Checkout {
        branch: checkout_branch(workspace),
        head,
        uncommitted: changed_paths()?,
    }))
}

fn changed_paths() -> anyhow::Result<Vec<String>> {
    Ok(git_output(
        ".",
        &["-c", "core.quotepath=off", "status", "--porcelain=v1", "-z"],
    )?
    .split('\0')
    .filter_map(|entry| entry.trim_start().split_once(' '))
    .map(|(_, path)| path.trim_start().to_string())
    .collect())
}

fn in_other_checkout(workspace: &Path) -> bool {
    let Ok(top) = git_output(".", &["rev-parse", "--show-toplevel"]) else {
        return false;
    };
    match (fs::canonicalize(top), fs::canonicalize(workspace)) {
        (Ok(top), Ok(workspace)) => top != workspace,
        _ => false,
    }
}

pub(super) fn checkout_branch(workspace: &Path) -> Option<String> {
    if !in_other_checkout(workspace) {
        return None;
    }
    git_output(".", &["rev-parse", "--abbrev-ref", "HEAD"])
        .ok()
        .filter(|branch| branch != "HEAD")
}

pub(crate) fn checkout_of(directory: &Path) -> PathBuf {
    directory
        .to_str()
        .and_then(|directory| git_output(directory, &["rev-parse", "--show-toplevel"]).ok())
        .map_or_else(|| directory.to_path_buf(), PathBuf::from)
}
