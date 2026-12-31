use std::path::{Path, PathBuf};
use std::process::Command;

use crate::support::{folio, json, set_policy, show, stderr, transcript, workspace, write_lines};

fn session_events(root: &Path, file: &str) -> usize {
    let report = folio(root, &["capture", "import", "--dry-run", file]);
    String::from_utf8_lossy(&report.stdout)
        .split_whitespace()
        .skip_while(|word| *word != "sessions,")
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

fn codex_transcript(folder: &Path, id: &str) -> PathBuf {
    std::fs::create_dir_all(folder).unwrap();
    let path = folder.join("rollout-x.jsonl");
    write_lines(
        &path,
        &[
            serde_json::json!({"timestamp": "2026-12-28T19:00:00Z", "type": "session_meta",
                "payload": {"id": id, "cwd": "/tmp/acme"}}),
            serde_json::json!({"timestamp": "2026-12-28T19:00:01Z", "type": "response_item",
                "payload": {"type": "message", "role": "user", "content": [{"type": "input_text", "text": "Codex plan"}]}}),
        ],
    );
    path
}

#[test]
fn policy_off_imports_nothing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");
    set_policy(&root, "off");

    let report = folio(&root, &["capture", "import", file.to_str().unwrap()]);

    assert!(String::from_utf8_lossy(&report.stdout).contains("capture is off for acme-web"));
    let list = json(&root, &["session", "list", "--project", "acme-web"]);
    assert_eq!(list.as_array().unwrap().len(), 0);
    assert!(!root.join(".folio/capture/raw").exists());
    assert!(!root.join("projects/acme-web/sessions").exists());
}

#[test]
fn policy_metadata_keeps_no_content_and_drops_earlier_events() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");
    folio(&root, &["capture", "import", file.to_str().unwrap()]);
    assert!(!show(&root)["events"].as_array().unwrap().is_empty());
    set_policy(&root, "metadata");

    folio(&root, &["capture", "import", file.to_str().unwrap()]);

    let session = show(&root);
    assert_eq!(session["events"].as_array().unwrap().len(), 0);
    assert!(!session.to_string().contains("Secret plan"), "{session}");
}

#[test]
fn folio_capture_zero_turns_import_off() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");

    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(&root)
        .args(["capture", "import", file.to_str().unwrap()])
        .env("FOLIO_CAPTURE", "0")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(!root.join(".folio/capture.toml").exists());
    assert!(!root.join("projects/acme-web/sessions").exists());
}

#[test]
fn a_relative_path_is_recorded_as_the_full_directory() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");

    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(&source)
        .arg("--root")
        .arg(&root)
        .args(["capture", "import", "abc.jsonl"])
        .env_remove("FOLIO_CAPTURE")
        .output()
        .unwrap();

    let full = source.canonicalize().unwrap();
    assert!(
        stderr(&output).contains(&format!("reads: {}", full.display())),
        "{}",
        stderr(&output)
    );
}

#[test]
fn import_since_skips_older_transcripts() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    let old = transcript(&source, "old");
    transcript(&source, "new");
    let month_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(40 * 86_400);
    std::fs::File::options()
        .append(true)
        .open(&old)
        .unwrap()
        .set_modified(month_ago)
        .unwrap();

    folio(
        &root,
        &[
            "capture",
            "import",
            "--since",
            "30d",
            source.to_str().unwrap(),
        ],
    );

    let list = json(&root, &["session", "list", "--project", "acme-web"]);
    let ids: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|session| session["source_session_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["new"]);
}

#[test]
fn switching_to_metadata_removes_stored_file_contents() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = directory.path().join("abc.jsonl");
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": "a1",
        "timestamp": "2026-11-30T16:00:00Z",
        "cwd": "/tmp/acme",
        "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": "t1", "name": "Write", "input": {"file_path": "/tmp/acme/a.rs", "content": "fn a() {}"}}
        ]}
    });
    std::fs::write(&file, format!("{line}\n")).unwrap();
    let file = file.to_str().unwrap();
    let blobs = root.join("projects/acme-web/sessions/abc/blobs");
    folio(&root, &["capture", "import", file]);
    assert!(blobs.exists());
    set_policy(&root, "metadata");

    folio(&root, &["capture", "import", file]);

    assert!(!blobs.exists());
    assert!(!root.join(".folio/capture/raw/abc.jsonl.gz").exists());
    let session = show(&root);
    assert_eq!(
        session["session"]["event_count"],
        session_events(&root, file)
    );
}

#[test]
fn imports_codex_sessions_and_leaves_live_claude_sessions_alone() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let claude = transcript(&directory.path().join("claude"), "abc");
    folio(&root, &["capture", "import", claude.to_str().unwrap()]);
    let codex = directory.path().join("codex/2026/12/28");
    std::fs::create_dir_all(&codex).unwrap();
    let lines = [
        serde_json::json!({"timestamp": "2026-12-28T19:00:00Z", "type": "session_meta",
            "payload": {"id": "thread-1", "cwd": "/tmp/acme", "source": "cli"}}),
        serde_json::json!({"timestamp": "2026-12-28T19:00:01Z", "type": "response_item",
            "payload": {"type": "message", "role": "user", "content": [{"type": "input_text", "text": "Add a retry"}]}}),
    ];
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(codex.join("rollout-x.jsonl"), text).unwrap();
    let source = directory.path().join("codex");

    folio(
        &root,
        &[
            "capture",
            "watch",
            "--once",
            "--source",
            "codex",
            source.to_str().unwrap(),
        ],
    );

    let list = json(&root, &["session", "list", "--project", "acme-web"]);
    let mut found: Vec<(String, String, String)> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|session| {
            let field = |name: &str| session[name].as_str().unwrap().to_string();
            (field("agent"), field("source_session_id"), field("status"))
        })
        .collect();
    found.sort();
    let owned = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
    assert_eq!(
        found,
        [
            owned("claude-code", "abc", "live"),
            owned("codex", "thread-1", "live")
        ]
    );
}

#[test]
fn two_agents_with_the_same_session_id_keep_their_own_records() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let codex = codex_transcript(&directory.path().join("codex"), "abc");
    let claude = transcript(&directory.path().join("claude"), "abc");
    let codex = codex.to_str().unwrap();
    folio(&root, &["capture", "import", "--source", "codex", codex]);
    folio(&root, &["capture", "import", claude.to_str().unwrap()]);
    folio(&root, &["capture", "import", "--source", "codex", codex]);

    let list = json(&root, &["session", "list", "--project", "acme-web"]);
    let sessions = list.as_array().unwrap();
    assert_eq!(sessions.len(), 2);
    for session in sessions {
        let id = session["id"].as_str().unwrap();
        let shown = json(&root, &["session", "show", "--project", "acme-web", id]);
        let expected = if session["agent"] == "codex" {
            "Codex plan"
        } else {
            "Secret plan"
        };
        assert!(shown["events"].to_string().contains(expected), "{shown}");
    }
    assert!(root.join("projects/acme-web/sessions/abc.md").exists());
    assert!(root.join(".folio/capture/raw/abc.jsonl.gz").exists());
    assert!(root.join(".folio/capture/raw/codex.abc.jsonl.gz").exists());

    let ambiguous = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(&root)
        .args(["session", "show", "--project", "acme-web", "abc"])
        .output()
        .unwrap();
    assert!(!ambiguous.status.success());
    assert!(stderr(&ambiguous).contains("several sessions are named abc"));
}
