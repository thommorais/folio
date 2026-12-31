use std::io::Read;
use std::path::PathBuf;
use std::{env, fs};

use folio_adapter_git::GitHistory;
use folio_application::capture::touches_files;
use folio_application::{Choice, HandoffMode};
use folio_domain::{CLAUDE_CODE, CapturePolicy, HandoffOutcome};

use super::checkout::{checkout_of, current_checkout};
use super::handoff::{Stop, hand_off};
use super::provenance::{current_provenance, stamp_model};
use super::session::{resolve_session_ticket, ticket_handed_off_by};
use crate::capture::{POST_TOOL, hooks_off};
use crate::{context, runtime, scope};

fn record_commit(root: Option<PathBuf>) -> anyhow::Result<()> {
    let Ok(session_id) = env::var("CLAUDE_CODE_SESSION_ID") else {
        return Ok(());
    };
    let directory = fs::canonicalize(env::current_dir()?)?;
    let root = fs::canonicalize(scope::workspace_root(root)?)?;
    let folio = runtime::build(root.clone());
    let Some(project) = scope::hook_project(&root, &folio, &directory)? else {
        return Ok(());
    };
    let _lock = runtime::lock(root.clone())?;
    let Some(mut session) = folio.captured_session(&project, CLAUDE_CODE, &session_id)? else {
        return Ok(());
    };
    if fs::canonicalize(&session.cwd).is_ok_and(|cwd| cwd.starts_with(&directory)) {
        crate::capture::snapshot(&root, &folio, &mut session)?;
    }
    Ok(())
}

pub(super) fn run(root: Option<PathBuf>, event: &str) -> anyhow::Result<()> {
    if hooks_off() {
        return Ok(());
    }
    if let Err(error) = hook_inner(root, event)
        && env::var("FOLIO_DEBUG").is_ok()
    {
        eprintln!("folio hook: {error}");
    }
    Ok(())
}

fn hook_inner(root: Option<PathBuf>, event: &str) -> anyhow::Result<()> {
    if event == "post-commit" {
        return record_commit(root);
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let payload: serde_json::Value = serde_json::from_str(&input)?;
    if event == "session-start" {
        return context::session_start(root, &payload);
    }
    let tool = payload.get("tool_name").and_then(serde_json::Value::as_str);
    if event == POST_TOOL && !tool.is_some_and(touches_files) {
        return Ok(());
    }
    let imported = crate::capture::import_from_hook(root.clone(), event, &payload);
    match event {
        "stop" => draft_hook_handoff(root, &payload)?,
        "pre-compact" => write_hook_checkpoint(root, &payload)?,
        _ => {}
    }
    imported
}

struct HookTarget {
    root: PathBuf,
    project: folio_domain::Project,
    ticket: folio_domain::Ticket,
    session: String,
}

fn hook_target(
    root: Option<PathBuf>,
    payload: &serde_json::Value,
) -> anyhow::Result<Option<HookTarget>> {
    let text = |key: &str| payload.get(key).and_then(serde_json::Value::as_str);
    let (Some(session), Some(cwd)) = (text("session_id"), text("cwd")) else {
        return Ok(None);
    };
    let root = fs::canonicalize(scope::workspace_root(root.or_else(|| Some(cwd.into())))?)?;
    let folio = runtime::build(root.clone());
    let directory = PathBuf::from(cwd);
    let Some(project) = scope::hook_project(&root, &folio, &directory)? else {
        return Ok(None);
    };
    let checkout = checkout_of(&directory);
    let handed_off = ticket_handed_off_by(session, &root, &folio, &project, &checkout)?;
    let Choice::Found(ticket) =
        resolve_session_ticket(&root, &folio, &project, &checkout, handed_off)?
    else {
        return Ok(None);
    };
    env::set_current_dir(&directory)?;
    Ok(Some(HookTarget {
        root,
        project,
        ticket: *ticket,
        session: session.to_string(),
    }))
}

fn draft_hook_handoff(root: Option<PathBuf>, payload: &serde_json::Value) -> anyhow::Result<()> {
    let Some(target) = hook_target(root, payload)? else {
        return Ok(());
    };
    let quotable = target.project.capture == CapturePolicy::Full;
    let from = payload
        .get("transcript_path")
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from)
        .filter(|path| quotable && path.is_file());
    hand_off(Stop {
        root: target.root,
        project: target.project.slug.to_string(),
        ticket: target.ticket.id.to_string(),
        mode: HandoffMode::Draft { keep_written: true },
        from,
        outcome: HandoffOutcome::parse("succeeded")?,
        allow_dirty: false,
        hook_session: Some(target.session),
    })?;
    Ok(())
}

fn write_hook_checkpoint(root: Option<PathBuf>, payload: &serde_json::Value) -> anyhow::Result<()> {
    let Some(target) = hook_target(root, payload)? else {
        return Ok(());
    };
    let checkout = current_checkout(&target.root)?;
    let mut provenance = current_provenance();
    provenance.set_session(target.session);
    stamp_model(&target.root, &mut provenance);
    let _lock = runtime::lock(target.root.clone())?;
    let folio = runtime::build(target.root);
    folio.write_checkpoint(
        target.project.slug.as_str(),
        target.ticket.id.as_str(),
        checkout,
        provenance,
        &GitHistory::new("."),
    )?;
    Ok(())
}
