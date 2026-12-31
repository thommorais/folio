use std::path::PathBuf;

use folio_application::{FeedbackFilter, NewFeedback, NewFeedbackCorrection, NewFeedbackMessage};
use folio_domain::{FeedbackAnchor, FeedbackKind, FeedbackStatus};

use super::input::paged;
use crate::cli::FeedbackCommand;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: FeedbackCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        FeedbackCommand::Create {
            content,
            kind,
            page,
            host,
            widget_id,
            xpath,
            x,
            y,
            issue,
            author,
        } => {
            let kind = FeedbackKind::parse(&kind)?;
            let author = author.unwrap_or_else(|| folio.actor().to_string());
            let feedback = folio.create_feedback(
                &project,
                NewFeedback {
                    issue,
                    kind,
                    page,
                    host,
                    widget_id,
                    anchor: FeedbackAnchor { xpath, x, y },
                    content: content.unwrap_or_default(),
                    author,
                },
            )?;
            output::feedback(&feedback);
        }
        FeedbackCommand::List {
            status,
            archive,
            page,
        } => {
            let status = status
                .map(|value| FeedbackStatus::parse(&value))
                .transpose()?;
            let feedback = folio.list_feedback(
                &project,
                &FeedbackFilter {
                    status,
                    archived: archive.filter(),
                },
            )?;
            output::feedback_list(&paged(feedback, &page));
        }
        FeedbackCommand::Archive { feedback } => {
            output::feedback(&folio.set_feedback_archived(&project, &feedback, true)?);
        }
        FeedbackCommand::Unarchive { feedback } => {
            output::feedback(&folio.set_feedback_archived(&project, &feedback, false)?);
        }
        FeedbackCommand::Show { feedback } => {
            output::feedback(&folio.get_feedback(&project, &feedback)?);
        }
        FeedbackCommand::Message {
            feedback,
            content,
            author,
        } => {
            let author = author.unwrap_or_else(|| folio.actor().to_string());
            let feedback = folio.add_feedback_message(
                &project,
                &feedback,
                NewFeedbackMessage { author, content },
            )?;
            output::feedback(&feedback);
        }
        FeedbackCommand::Correction {
            feedback,
            content,
            author,
        } => {
            let author = author.unwrap_or_else(|| folio.actor().to_string());
            let feedback = folio.add_feedback_correction(
                &project,
                &feedback,
                NewFeedbackCorrection { author, content },
            )?;
            output::feedback(&feedback);
        }
        FeedbackCommand::CorrectionResolve {
            feedback,
            correction,
        } => {
            output::feedback(&folio.resolve_feedback_correction(
                &project,
                &feedback,
                &correction,
            )?);
        }
        FeedbackCommand::Resolve { feedback } => {
            output::feedback(&folio.resolve_feedback(&project, &feedback)?);
        }
        FeedbackCommand::Dismiss { feedback } => {
            output::feedback(&folio.dismiss_feedback(&project, &feedback)?);
        }
    }
    Ok(())
}
