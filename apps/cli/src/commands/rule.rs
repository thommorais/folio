use std::path::PathBuf;

use crate::cli::RuleCommand;
use crate::scope::workspace_root;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: RuleCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        RuleCommand::Held => output::entry_list(&folio.held_rules(&project)?),
        RuleCommand::Accept { doc } => output::entry(&folio.accept_rule(&project, &doc)?),
    }
    Ok(())
}
