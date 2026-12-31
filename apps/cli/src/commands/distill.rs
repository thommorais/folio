use std::fs;
use std::path::PathBuf;

use anyhow::bail;
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::SessionStore;
use folio_application::{Candidate, CandidateKind};
use folio_domain::classification::classification;

use super::{find_session, read_text, resolve_project, workspace_root};
use crate::failure::Failure;
use crate::{output, runtime, scope};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateFile {
    #[serde(rename = "type")]
    kind: String,
    title: String,
    body: String,
    #[serde(default)]
    attribution: String,
    unit_type: Option<String>,
    importance: Option<f64>,
}

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    session: &str,
    candidates: &str,
    apply: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let text = if candidates == "-" {
        read_text(candidates)?
    } else {
        fs::read_to_string(candidates)
            .map_err(|error| Failure::rejected(format!("candidates {candidates}: {error}")))?
    };
    let parsed: Vec<CandidateFile> = serde_json::from_str(&text)
        .map_err(|error| Failure::rejected(format!("candidates: {error}")))?;
    let found = parsed
        .into_iter()
        .map(|item| {
            let kind = match item.kind.as_str() {
                "decision" => CandidateKind::Decision,
                "doc" => CandidateKind::Doc,
                "knowledge" => CandidateKind::Knowledge,
                other => bail!(Failure::rejected(format!(
                    "candidates: use type decision, doc or knowledge, got {other}"
                ))),
            };
            let importance = item.importance.map(|value| value.to_string());
            Ok(Candidate {
                kind,
                title: item.title,
                body: item.body,
                attribution: item.attribution,
                meta: classification(item.unit_type.as_deref(), importance.as_deref())?,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let _lock = runtime::lock(root.clone())?;
    let store = MarkdownStore::new(root.clone());
    let folio = runtime::build(root);
    let bound = resolve_project(&store, &project)?;
    let session = find_session(SessionStore::list(&store, &bound.id)?, session)?;
    let proposals = folio.distill(&project, &session.source_session_id, found, apply)?;
    output::proposals(&proposals, apply);
    Ok(())
}
