use std::path::PathBuf;

use folio_domain::relation::RelationKind;

use crate::cli::LinkCommand;
use crate::scope::workspace_root;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: LinkCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        LinkCommand::Add {
            from,
            kind,
            to,
            reason,
        } => {
            let kind = RelationKind::parse(&kind)?;
            output::links(&[folio.link(&project, &from, kind, &to, &reason)?]);
        }
        LinkCommand::List { record } => {
            output::links(&folio.links_of(&project, &record)?);
        }
    }
    Ok(())
}
