use std::env;
use std::path::Path;

use folio_domain::{CLAUDE_CODE, EntrySource, Provenance};

use crate::runtime;

pub(super) fn stamped_provenance(root: &Path) -> Provenance {
    let mut provenance = current_provenance();
    stamp_model(root, &mut provenance);
    provenance
}

pub(super) fn stamp_model(root: &Path, provenance: &mut Provenance) {
    let model = env::var("FOLIO_MODEL")
        .ok()
        .filter(|model| !model.is_empty())
        .or_else(|| captured_model(root, provenance.session()?));
    if let Some(model) = model {
        provenance.set_model(model);
    }
}

fn captured_model(root: &Path, session: &str) -> Option<String> {
    let folio = runtime::build(root.to_path_buf());
    folio
        .list_projects()
        .ok()?
        .iter()
        .find_map(|project| {
            folio
                .captured_session(project, CLAUDE_CODE, session)
                .ok()
                .flatten()
        })
        .map(|session| session.model)
        .filter(|model| !model.is_empty())
}

pub(super) fn current_provenance() -> Provenance {
    let mut provenance = Provenance::new(EntrySource::Cli);
    let agent = env::var("FOLIO_AGENT").ok().unwrap_or_else(|| {
        if env::var("CLAUDECODE").is_ok() {
            "claude-code".to_string()
        } else if env::var("CODEX").is_ok() || env::var("CODEX_HOME").is_ok() {
            "codex".to_string()
        } else {
            "human".to_string()
        }
    });
    provenance.set_agent(agent);
    for key in [
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_SESSION_ID",
        "CODEX_SESSION_ID",
        "FOLIO_SESSION",
    ] {
        if let Ok(value) = env::var(key)
            && !value.is_empty()
        {
            provenance.set_session(value);
            break;
        }
    }
    if let Ok(cwd) = env::current_dir() {
        provenance.set_cwd(cwd.display().to_string());
    }
    provenance
}
