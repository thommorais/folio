use std::env;
use std::path::PathBuf;

use folio_application::Target;
use folio_domain::DomainError;

use super::input::project_of;
use crate::{output, runtime, scope, usage};

#[allow(clippy::too_many_arguments)]
pub(super) fn claim(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: String,
    ttl_minutes: u64,
    session: Option<String>,
    force: bool,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    let actor = folio.actor().to_string();
    let session = session
        .or_else(|| env::var("FOLIO_SESSION").ok())
        .or_else(|| env::var("CLAUDE_SESSION_ID").ok())
        .unwrap_or_else(|| "-".to_string());
    let claim = folio.claim_ticket(&project, &ticket, &actor, &session, ttl_minutes, force);
    if matches!(claim, Err(DomainError::Conflict(_))) {
        usage::claim_conflict(&root, &ticket);
    }
    output::claim(&claim?);
    Ok(())
}

pub(super) fn release(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: String,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    folio.release_ticket(&project, &ticket)?;
    println!("released {ticket}");
    Ok(())
}

pub(super) fn claims(root: Option<PathBuf>, project: Option<String>) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let folio = runtime::build(root);
    output::claims(&folio.claims(&project)?);
    Ok(())
}
