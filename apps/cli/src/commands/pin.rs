use std::path::PathBuf;

use crate::scope::workspace_root;
use crate::{output, runtime, scope};

pub(super) fn pin(
    root: Option<PathBuf>,
    project: Option<String>,
    reference: Option<String>,
    kind: Option<String>,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    let pins = match reference {
        Some(reference) => vec![folio.pin(&project, &reference, kind.as_deref())?],
        None => folio.pinned(&project)?,
    };
    output::pins(&pins);
    Ok(())
}

pub(super) fn unpin(
    root: Option<PathBuf>,
    project: Option<String>,
    reference: &str,
    kind: Option<String>,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    output::pins(&[folio.unpin(&project, reference, kind.as_deref())?]);
    Ok(())
}
