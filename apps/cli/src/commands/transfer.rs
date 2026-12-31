use std::path::{Path, PathBuf};

use folio_adapter_markdown::MarkdownStore;

use crate::scope::{resolve_project, workspace_root};
use crate::{output, runtime, scope, transfer};

pub(super) fn export(
    root: Option<PathBuf>,
    project: Option<String>,
    dir: &Path,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let found = resolve_project(&MarkdownStore::new(root.clone()), &project)?;
    let count = transfer::export(&root, found.slug.as_str(), dir)?;
    output::exported(found.slug.as_str(), count);
    Ok(())
}

pub(super) fn import(root: Option<PathBuf>, dir: &Path) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    output::imported(&transfer::import(&root, dir)?);
    Ok(())
}
