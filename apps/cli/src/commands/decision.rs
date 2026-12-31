use std::env;
use std::path::PathBuf;

use folio_adapter_git::git_output;
use folio_application::{DecisionFilter, NewDecision};
use folio_domain::{DecisionContent, DecisionOption, DecisionStatus};

use super::input::paged;
use crate::cli::DecisionCommand;
use crate::failure::Failure;
use crate::{export, output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: DecisionCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        DecisionCommand::Propose {
            title,
            context,
            drivers,
            options,
            chosen,
            outcome,
            why,
            positive,
            negative,
            links,
            issue,
            interview,
            question,
            created_by,
            slug,
        } => {
            let options = options
                .iter()
                .map(|value| parse_decision_option(value))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let content = DecisionContent::create(
                title,
                context,
                drivers,
                options,
                chosen.unwrap_or_default(),
                outcome.unwrap_or_default(),
                why.unwrap_or_default(),
                positive,
                negative,
                links,
            )?;
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let decision = folio.create_decision(
                &project,
                NewDecision {
                    content,
                    issue,
                    interview_id: interview,
                    question_id: question.unwrap_or_default(),
                    supersedes: None,
                    created_by,
                    slug,
                },
            )?;
            output::decision(&decision);
        }
        DecisionCommand::FromInterview {
            interview,
            question,
            created_by,
        } => {
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let decision = folio
                .create_decision_from_interview(&project, &interview, &question, created_by)?;
            output::decision(&decision);
        }
        DecisionCommand::Revise {
            number,
            title,
            context,
            drivers,
            options,
            chosen,
            outcome,
            why,
            positive,
            negative,
            links,
        } => {
            let options = options
                .iter()
                .map(|value| parse_decision_option(value))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let content = DecisionContent::create(
                title,
                context,
                drivers,
                options,
                chosen.unwrap_or_default(),
                outcome.unwrap_or_default(),
                why.unwrap_or_default(),
                positive,
                negative,
                links,
            )?;
            output::decision(&folio.revise_decision(&project, number, content)?);
        }
        DecisionCommand::List {
            status,
            query,
            archive,
            page,
        } => {
            let status = status
                .map(|value| DecisionStatus::parse(&value))
                .transpose()?;
            let decisions = folio.list_decisions(
                &project,
                &DecisionFilter {
                    status,
                    query,
                    archived: archive.filter(),
                },
            )?;
            output::decision_list(&paged(decisions, &page));
        }
        DecisionCommand::Archive { number } => {
            output::decision(&folio.set_decision_archived(&project, number, true)?);
        }
        DecisionCommand::Unarchive { number } => {
            output::decision(&folio.set_decision_archived(&project, number, false)?);
        }
        DecisionCommand::Show { number } => {
            output::decision(&folio.get_decision(&project, number)?);
        }
        DecisionCommand::Accept { number } => {
            output::decision(&folio.accept_decision(&project, number)?);
        }
        DecisionCommand::Reject { number } => {
            output::decision(&folio.reject_decision(&project, number)?);
        }
        DecisionCommand::Deprecate { number } => {
            output::decision(&folio.deprecate_decision(&project, number)?);
        }
        DecisionCommand::History { number } => {
            let mut versions = folio.decision_versions(&project, number)?;
            versions.push(folio.get_decision(&project, number)?);
            output::decision_versions(&versions);
        }
        DecisionCommand::Export { dir } => {
            let folder = match dir {
                Some(folder) => folder,
                None => git_output(".", &["rev-parse", "--show-toplevel"])
                    .map(PathBuf::from)
                    .or_else(|_| env::current_dir())?
                    .join("docs/adr"),
            };
            let decisions = folio.list_decisions(&project, &DecisionFilter::default())?;
            output::decision_export(&folder, &export::write(&folder, &decisions)?);
        }
        DecisionCommand::Supersede { number, by } => {
            output::decision(&folio.supersede_decision(&project, number, by)?);
        }
    }
    Ok(())
}

fn parse_decision_option(value: &str) -> anyhow::Result<DecisionOption> {
    let (key, text) = value
        .split_once('=')
        .ok_or_else(|| Failure::rejected("--option must be key=text"))?;
    Ok(DecisionOption::create(
        key.trim(),
        text.trim(),
        Vec::new(),
        Vec::new(),
    )?)
}
