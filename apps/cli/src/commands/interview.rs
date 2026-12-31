use std::path::PathBuf;

use folio_application::{InterviewFilter, NewAnswer, NewInterview, NewQuestion};
use folio_domain::{InterviewOption, InterviewStatus, InterviewTerm};

use super::input::{paged, read_text};
use crate::cli::InterviewCommand;
use crate::failure::Failure;
use crate::{output, patch, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: InterviewCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        InterviewCommand::Create {
            topic,
            issue,
            created_by,
        } => {
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let interview = folio.create_interview(
                &project,
                NewInterview {
                    topic,
                    issue,
                    terms: Vec::new(),
                    created_by,
                },
            )?;
            output::interview(&interview);
        }
        InterviewCommand::List {
            status,
            archive,
            page,
        } => {
            let status = status
                .map(|value| InterviewStatus::parse(&value))
                .transpose()?;
            let interviews = folio.list_interviews(
                &project,
                &InterviewFilter {
                    status,
                    archived: archive.filter(),
                },
            )?;
            output::interview_list(&paged(interviews, &page));
        }
        InterviewCommand::Archive { interview } => {
            output::interview(&folio.set_interview_archived(&project, &interview, true)?);
        }
        InterviewCommand::Unarchive { interview } => {
            output::interview(&folio.set_interview_archived(&project, &interview, false)?);
        }
        InterviewCommand::Show { interview } => {
            output::interview(&folio.get_interview(&project, &interview)?);
        }
        InterviewCommand::AddQuestion {
            interview,
            title,
            body,
            options,
            deps,
            round,
        } => {
            let options = options
                .iter()
                .map(|value| parse_interview_option(value))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let interview = folio.add_question(
                &project,
                &interview,
                NewQuestion {
                    title,
                    body,
                    options,
                    deps,
                    round,
                },
            )?;
            output::interview(&interview);
        }
        InterviewCommand::Answer {
            interview,
            question,
            option,
            text,
        } => {
            let interview = folio.answer_question(
                &project,
                &interview,
                &question,
                NewAnswer { option, text },
            )?;
            output::interview(&interview);
        }
        InterviewCommand::Skip {
            interview,
            question,
        } => {
            let interview = folio.skip_question(&project, &interview, &question)?;
            output::interview(&interview);
        }
        InterviewCommand::Complete { interview } => {
            let interview = folio.complete_interview(&project, &interview)?;
            output::interview(&interview);
        }
        InterviewCommand::History { interview } => {
            let events = folio.list_interview_events(&project, &interview)?;
            output::interview_events(&events);
        }
        InterviewCommand::Pending { interview } => {
            output::pending_interview(&folio.pending_interview(&project, &interview)?);
        }
        InterviewCommand::Patch { interview } => {
            let patch = patch::parse(&read_text("-")?)?;
            output::interview(&folio.patch_interview(&project, &interview, patch)?);
        }
        InterviewCommand::Finish {
            interview,
            answer,
            doc,
            created_by,
        } => {
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let doc = read_text(&doc)?;
            output::finished_interview(&folio.finish_interview(
                &project,
                &interview,
                &answer,
                &doc,
                &created_by,
            )?);
        }
        InterviewCommand::Term {
            interview,
            term,
            definition,
            avoid,
        } => {
            let term = InterviewTerm::create(term, definition, avoid)?;
            output::interview(&folio.add_interview_term(&project, &interview, term)?);
        }
        InterviewCommand::Recommend {
            interview,
            question,
            option,
            why,
        } => {
            output::interview(
                &folio.recommend_question(&project, &interview, &question, option, why)?,
            );
        }
        InterviewCommand::Message {
            interview,
            question,
            text,
            role,
        } => {
            output::interview(
                &folio.add_interview_message(&project, &interview, &question, role, text)?,
            );
        }
    }
    Ok(())
}

fn parse_interview_option(value: &str) -> anyhow::Result<InterviewOption> {
    let (key, text) = value
        .split_once('=')
        .ok_or_else(|| Failure::rejected("--option must be key=text"))?;
    Ok(InterviewOption::create(key.trim(), text.trim())?)
}
