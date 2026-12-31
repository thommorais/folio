use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const CLEARED: [&str; 10] = [
    "FOLIO_PROJECT",
    "FOLIO_TICKET",
    "FOLIO_HOOKS",
    "FOLIO_CAPTURE",
    "FOLIO_SESSION",
    "FOLIO_MODEL",
    "FOLIO_ROOT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_SESSION_ID",
    "CODEX_SESSION_ID",
];

fn folio(root: &Path, session: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_folio"));
    command.current_dir(root);
    for name in CLEARED {
        command.env_remove(name);
    }
    if let Some(session) = session {
        command.env("CLAUDE_CODE_SESSION_ID", session);
    }
    command.arg("--root").arg(root);
    command
}

fn ok(mut command: Command) -> Output {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn run(root: &Path, session: Option<&str>, args: &[&str]) -> Output {
    let mut command = folio(root, session);
    command.args(args).args(["-p", "acme-web"]);
    ok(command)
}

fn workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let mut init = Command::new(env!("CARGO_BIN_EXE_folio"));
    init.args(["init", "--path"]).arg(root);
    ok(init);
    let mut project = folio(root, None);
    project.args(["project", "create", "Acme Web"]);
    ok(project);
    for title in ["Old work", "New work"] {
        run(root, None, &["ticket", "create", title]);
    }
    directory
}

fn bind(root: &Path, session: Option<&str>, ticket: &str) {
    run(root, session, &["session", "start", "--ticket", ticket]);
}

fn hand_off(root: &Path, session: &str, ticket: &str) {
    run(
        root,
        Some(session),
        &[
            "handoff",
            "write",
            "Curated",
            "--ticket",
            ticket,
            "--outcome",
            "succeeded",
        ],
    );
}

fn hook(root: &Path, session: &str, event: &str) -> String {
    let payload = serde_json::json!({"session_id": session, "cwd": root}).to_string();
    let mut command = folio(root, None);
    command
        .args(["hook", event])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(payload.as_bytes());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn handoffs(root: &Path, ticket: &str) -> Vec<String> {
    let output = run(
        root,
        None,
        &["handoff", "list", "--ticket", ticket, "--json"],
    );
    let list: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    list.iter()
        .map(|handoff| match handoff["meta"]["draft"].as_str() {
            Some("true") => "draft".to_string(),
            _ => "written".to_string(),
        })
        .collect()
}

#[test]
fn stop_hook_leaves_an_older_binding_when_the_session_handed_off_another_ticket() {
    let directory = workspace();
    let root = directory.path();
    bind(root, Some("earlier"), "old-work");
    hand_off(root, "s1", "new-work");

    hook(root, "s1", "stop");

    assert!(handoffs(root, "old-work").is_empty());
    assert_eq!(handoffs(root, "new-work"), ["written"]);
}

#[test]
fn stop_hook_follows_a_binding_the_session_made_after_its_handoff() {
    let directory = workspace();
    let root = directory.path();
    hand_off(root, "s1", "old-work");
    bind(root, Some("s1"), "new-work");

    hook(root, "s1", "stop");

    assert_eq!(handoffs(root, "old-work"), ["written"]);
    assert_eq!(handoffs(root, "new-work"), ["draft"]);
}

#[test]
fn stop_hook_ignores_a_later_binding_of_another_session() {
    let directory = workspace();
    let root = directory.path();
    hand_off(root, "s1", "new-work");
    bind(root, Some("s2"), "old-work");

    hook(root, "s1", "stop");

    assert!(handoffs(root, "old-work").is_empty());
}

#[test]
fn stop_hook_uses_the_binding_when_the_session_wrote_no_handoff() {
    let directory = workspace();
    let root = directory.path();
    bind(root, Some("earlier"), "old-work");
    hand_off(root, "other", "new-work");

    hook(root, "s1", "stop");

    assert_eq!(handoffs(root, "old-work"), ["draft"]);
}

#[test]
fn a_binding_in_the_first_format_still_works() {
    let directory = workspace();
    let root = directory.path();
    let shown = run(root, None, &["ticket", "show", "old-work", "--json"]);
    let shown: serde_json::Value = serde_json::from_slice(&shown.stdout).unwrap();
    let id = shown["id"]
        .as_str()
        .or_else(|| shown["ticket"]["id"].as_str())
        .unwrap();
    let checkout = std::fs::canonicalize(root).unwrap();
    std::fs::write(
        root.join(".folio/sessions.json"),
        serde_json::json!({ checkout.to_str().unwrap(): id }).to_string(),
    )
    .unwrap();

    hook(root, "s1", "stop");
    assert_eq!(handoffs(root, "old-work"), ["draft"]);

    hand_off(root, "s2", "new-work");
    hook(root, "s2", "stop");
    assert_eq!(handoffs(root, "old-work"), ["draft"]);
}

#[test]
fn session_start_hook_shows_the_ticket_the_session_handed_off() {
    let directory = workspace();
    let root = directory.path();
    bind(root, Some("earlier"), "old-work");
    hand_off(root, "s1", "new-work");

    let resumed = hook(root, "s1", "session-start");
    assert!(resumed.contains("folio ticket: new-work"), "{resumed}");

    let fresh = hook(root, "s2", "session-start");
    assert!(fresh.contains("folio ticket: old-work"), "{fresh}");
}

#[test]
fn resume_warns_when_the_checkout_is_bound_to_another_ticket() {
    let directory = workspace();
    let root = directory.path();
    let before = run(root, None, &["resume", "new-work", "--json"]);
    assert!(before.stderr.is_empty());
    bind(root, None, "old-work");

    let other = run(root, None, &["resume", "new-work", "--json"]);
    let warning = String::from_utf8(other.stderr).unwrap();
    assert!(warning.contains("bound to old-work"), "{warning}");
    assert!(
        warning.contains("session start --ticket new-work"),
        "{warning}"
    );
    assert_eq!(other.stdout, before.stdout);

    let same = run(root, None, &["resume", "old-work"]);
    assert!(same.stderr.is_empty());

    run(root, None, &["ticket", "resolve", "old-work", "Done"]);
    let finished = run(root, None, &["resume", "new-work"]);
    assert!(finished.stderr.is_empty());
}
