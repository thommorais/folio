use std::path::PathBuf;

use folio_adapter_git::GitSync;
use folio_application::ports::SyncPort;

use crate::cli::SyncCommand;
use crate::{output, runtime, scope};

pub(super) fn run(root: Option<PathBuf>, command: SyncCommand) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let git = GitSync::new(root.clone());
    match command {
        SyncCommand::Status => {
            output::sync_status(&git.status()?);
        }
        SyncCommand::Init => {
            output::sync_report(&git.init()?);
        }
        SyncCommand::Pull => {
            let _lock = runtime::lock(root)?;
            output::sync_report(&git.pull()?);
        }
        SyncCommand::Commit { message } => {
            let _lock = runtime::lock(root)?;
            output::sync_report(&git.commit(&message)?);
        }
        SyncCommand::Push => {
            let _lock = runtime::lock(root)?;
            output::sync_report(&git.push()?);
        }
        SyncCommand::Auto { message } => {
            let _lock = runtime::lock(root)?;
            let message =
                message.unwrap_or_else(|| format!("sync: {}", chrono::Utc::now().to_rfc3339()));
            output::sync_report(&git.auto(&message)?);
        }
    }
    Ok(())
}
