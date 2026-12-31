use std::path::PathBuf;

use super::input::read_text;
use crate::cli::CrystalCommand;
use crate::scope::workspace_root;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: CrystalCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    let found = match command {
        CrystalCommand::Propose {
            title,
            body,
            sources,
        } => vec![folio.propose_crystal(&project, &title, &read_text(&body)?, &sources)?],
        CrystalCommand::List => folio.crystals(&project)?,
        CrystalCommand::Confirm { crystal } => {
            vec![folio.confirm_crystal(&project, &crystal)?]
        }
        CrystalCommand::Dismiss { crystal } => {
            vec![folio.dismiss_crystal(&project, &crystal)?]
        }
    };
    output::crystals(&found);
    Ok(())
}
