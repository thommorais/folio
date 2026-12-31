use std::collections::BTreeMap;
use std::path::PathBuf;

use folio_application::{KnowledgeFilter, KnowledgeUpdate, NewKnowledge};

use super::input::{classified, paged, read_optional, read_text, refuse_empty};
use crate::cli::KnowledgeCommand;
use crate::{output, runtime, scope};

pub(super) fn run(root: Option<PathBuf>, command: KnowledgeCommand) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        KnowledgeCommand::Create {
            title,
            slug,
            body,
            tags,
            fields,
            classify,
        } => {
            let input = NewKnowledge {
                title,
                slug,
                body: read_text(&body)?,
                tags,
                meta: classified(BTreeMap::new(), &classify)?,
                symptom: fields.symptom.unwrap_or_default(),
                errors: fields.errors.unwrap_or_default(),
                cause: fields.cause.unwrap_or_default(),
                fix: fields.fix.unwrap_or_default(),
                verification: fields.verification.unwrap_or_default(),
                source: fields.source.unwrap_or_default(),
            };
            output::knowledge(&folio.create_knowledge(input)?);
        }
        KnowledgeCommand::List {
            tags,
            query,
            archive,
            deleted,
            page,
        } => {
            let notes = folio.list_knowledge(&KnowledgeFilter {
                tags,
                query,
                archived: archive.filter(),
                deleted,
            })?;
            output::knowledge_list(&paged(notes, &page));
        }
        KnowledgeCommand::Restore { note } => {
            output::knowledge(&folio.restore_knowledge(&note)?);
        }
        KnowledgeCommand::Archive { note } => {
            output::knowledge(&folio.set_knowledge_archived(&note, true)?);
        }
        KnowledgeCommand::Unarchive { note } => {
            output::knowledge(&folio.set_knowledge_archived(&note, false)?);
        }
        KnowledgeCommand::Show { note } => {
            output::knowledge(&folio.get_knowledge(&note)?);
        }
        KnowledgeCommand::Update {
            note,
            slug,
            title,
            body,
            tags,
            fields,
            classify,
        } => {
            let update = KnowledgeUpdate {
                meta: classified(BTreeMap::new(), &classify)?,
                slug,
                title,
                body: read_optional(body)?,
                tags,
                symptom: fields.symptom,
                errors: fields.errors,
                cause: fields.cause,
                fix: fields.fix,
                verification: fields.verification,
                source: fields.source,
            };
            refuse_empty(&update)?;
            output::knowledge(&folio.update_knowledge(&note, update)?);
        }
        KnowledgeCommand::Delete { note } => {
            output::removal(&folio.delete_knowledge(&note)?);
        }
    }
    Ok(())
}
