use std::path::Path;
use std::process::Command;

use crate::support::{
    finished_turn, folio, hook, json, repository, set_policy, show, transcript, workspace,
    write_lines,
};

fn stop_hook(root: &Path, transcript: &Path) {
    use std::io::Write;

    let payload = serde_json::json!({
        "transcript_path": transcript,
        "cwd": root,
        "session_id": "s1",
        "hook_event_name": "Stop",
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["hook", "stop"])
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
}

fn post_tool_hook(root: &Path, transcript: &Path, tool: &str) {
    use std::io::Write;

    let payload = serde_json::json!({
        "transcript_path": transcript,
        "cwd": root,
        "session_id": "s1",
        "hook_event_name": "PostToolUse",
        "tool_name": tool,
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["hook", "post-tool"])
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
}

fn count_of(root: &Path, kind: &str) -> usize {
    show(root)["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == kind)
        .count()
}

#[test]
fn the_stop_hook_quotes_no_reply_under_a_reduced_policy() {
    for (policy, quoted) in [("full", true), ("off", false), ("metadata", false)] {
        let directory = workspace();
        let root = directory.path().join("workspace");
        folio(
            &root,
            &[
                "ticket",
                "create",
                "Hooked",
                "--project",
                "acme-web",
                "--status",
                "in_progress",
            ],
        );
        set_policy(&root, policy);
        let file = directory.path().join("abc.jsonl");
        let line = serde_json::json!({
            "type": "assistant",
            "uuid": "a1",
            "timestamp": "2026-11-30T16:00:00Z",
            "cwd": root,
            "message": {"role": "assistant", "content": [{"type": "text", "text": "Private reply"}]}
        });
        std::fs::write(&file, format!("{line}\n")).unwrap();

        stop_hook(&root, &file);

        let handoffs = json(&root, &["handoff", "list", "--project", "acme-web"]);
        assert_eq!(
            handoffs.to_string().contains("Private reply"),
            quoted,
            "{policy}: {handoffs}"
        );
    }
}

#[test]
fn the_post_tool_hook_captures_after_tools_that_touch_files() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");

    post_tool_hook(&root, &file, "Read");
    let list = json(&root, &["session", "list", "--project", "acme-web"]);
    assert_eq!(list.as_array().unwrap().len(), 0);

    post_tool_hook(&root, &file, "Bash");
    let session = show(&root);
    let events = session["events"].as_array().unwrap();
    assert!(!events.is_empty());
    assert!(events.iter().all(|event| event["kind"] != "snapshot"));
}

#[test]
fn a_hook_keeps_the_thinking_of_a_session_captured_with_it() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = transcript(&directory.path().join("claude"), "abc");
    write_lines(&file, &finished_turn(&repo));

    folio(
        &root,
        &[
            "capture",
            "import",
            "--with-thinking",
            file.to_str().unwrap(),
        ],
    );
    assert_eq!(count_of(&root, "thinking"), 2);
    hook(&root, "stop", &file);

    assert_eq!(count_of(&root, "thinking"), 2);
}

#[test]
fn a_session_captured_without_thinking_stays_without_it() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = transcript(&directory.path().join("claude"), "abc");
    write_lines(&file, &finished_turn(&repo));

    folio(&root, &["capture", "import", file.to_str().unwrap()]);
    hook(&root, "stop", &file);

    assert_eq!(count_of(&root, "thinking"), 0);
}
