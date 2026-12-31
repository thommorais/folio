use std::path::PathBuf;

use anyhow::bail;
use folio_application::ProjectUpdate;
use folio_domain::CapturePolicy;

use super::input::{archived_flag, refuse_empty};
use crate::cli::ProjectCommand;
use crate::failure::Failure;
use crate::{output, runtime, scope};

pub(super) fn run(root: Option<PathBuf>, command: ProjectCommand) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        ProjectCommand::Create { name, description } => {
            let project = folio.create_project(&name, &description)?;
            output::project(&project);
        }
        ProjectCommand::List { deleted } => {
            let projects = if deleted {
                folio.list_deleted_projects()?
            } else {
                folio.list_projects()?
            };
            output::project_list(&projects);
        }
        ProjectCommand::Restore { project } => {
            output::project(&folio.restore_project(&project)?);
        }
        ProjectCommand::Archive { project } => {
            output::project(&folio.set_project_archived(&project, true)?);
        }
        ProjectCommand::Unarchive { project } => {
            output::project(&folio.set_project_archived(&project, false)?);
        }
        ProjectCommand::Show { project } => {
            output::project(&folio.get_project(&project)?);
        }
        ProjectCommand::Rename { project, name } => {
            output::project(&folio.rename_project(&project, &name)?);
        }
        ProjectCommand::Update {
            project,
            name,
            description,
            require_verify,
            no_require_verify,
            capture,
            archive,
            unarchive,
        } => {
            let update = ProjectUpdate {
                name,
                description,
                require_verify: (require_verify || no_require_verify).then_some(require_verify),
                capture: capture
                    .map(|value| CapturePolicy::parse(&value))
                    .transpose()?,
                archived: archived_flag(archive, unarchive)?,
            };
            refuse_empty(&update)?;
            output::project(&folio.update_project(&project, update)?);
        }
        ProjectCommand::Delete { project, yes } => {
            if !yes {
                bail!(Failure::rejected(
                    "refusing to delete a project and its contents without --yes"
                ));
            }
            output::removal(&folio.delete_project(&project)?);
        }
    }
    Ok(())
}
