use std::path::PathBuf;

use folio_application::{NewPlan, PlanUpdate, Target};
use folio_domain::{PlanFilter, PlanStatus};

use super::input::{paged, project_of, reference_or_none, refuse_empty};
use crate::cli::PlanCommand;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: PlanCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let reference = match &command {
        PlanCommand::Create { .. } | PlanCommand::List { .. } | PlanCommand::Restore { .. } => None,
        PlanCommand::Show { plan }
        | PlanCommand::Update { plan, .. }
        | PlanCommand::Archive { plan }
        | PlanCommand::Unarchive { plan }
        | PlanCommand::Delete { plan } => Some((Target::Plan, plan.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        PlanCommand::Create {
            title,
            goal,
            ticket,
            status,
            tags,
        } => {
            let input = NewPlan {
                title,
                goal,
                ticket,
                status: PlanStatus::parse(&status)?,
                tags,
            };
            output::plan(&folio.create_plan(&project, input)?);
        }
        PlanCommand::List {
            status,
            ticket,
            archive,
            deleted,
            page,
        } => {
            let project_record = folio.project_ref(&project)?;
            let filter = PlanFilter {
                statuses: status
                    .iter()
                    .map(|value| PlanStatus::parse(value))
                    .collect::<folio_domain::DomainResult<Vec<_>>>()?,
                ticket_id: match ticket.as_deref() {
                    Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                    None => None,
                },
                archived: archive.filter(),
                deleted,
            };
            output::plan_list(&paged(folio.list_plans(&project, &filter)?, &page));
        }
        PlanCommand::Restore { plan } => {
            output::plan(&folio.restore_plan(&project, &plan)?);
        }
        PlanCommand::Archive { plan } => {
            output::plan(&folio.set_plan_archived(&project, &plan, true)?);
        }
        PlanCommand::Unarchive { plan } => {
            output::plan(&folio.set_plan_archived(&project, &plan, false)?);
        }
        PlanCommand::Show { plan } => {
            output::plan(&folio.get_plan(&project, &plan)?);
        }
        PlanCommand::Update {
            plan,
            title,
            goal,
            status,
            ticket,
            tags,
        } => {
            let update = PlanUpdate {
                title,
                goal,
                ticket: ticket.map(reference_or_none),
                status: status.as_deref().map(PlanStatus::parse).transpose()?,
                tags,
            };
            refuse_empty(&update)?;
            output::plan(&folio.update_plan(&project, &plan, update)?);
        }
        PlanCommand::Delete { plan } => {
            output::removal(&folio.delete_plan(&project, &plan)?);
        }
    }
    Ok(())
}
