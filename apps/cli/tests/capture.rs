use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn folio(root: &Path, args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("workspace");
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(&root)
        .output()
        .unwrap();
    assert!(init.status.success());
    folio(&root, &["project", "create", "Acme Web"]);
    directory
}

fn transcript(folder: &Path, name: &str) -> PathBuf {
    std::fs::create_dir_all(folder).unwrap();
    let path = folder.join(format!("{name}.jsonl"));
    let line = serde_json::json!({
        "type": "user",
        "uuid": "u1",
        "timestamp": "2026-11-30T16:00:00Z",
        "cwd": "/tmp/acme",
        "message": {"role": "user", "content": [{"type": "text", "text": "Secret plan"}]}
    });
    std::fs::write(&path, format!("{line}\n")).unwrap();
    path
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn import_prints_the_consent_notice_once_and_stores_it() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    let source = source.canonicalize().unwrap();
    let source = source.to_str().unwrap();

    let first = stderr(&folio(&root, &["capture", "import", source]));
    assert!(first.contains(&format!("reads: {source}")), "{first}");
    assert!(first.contains("stays on this machine"), "{first}");
    assert!(first.contains("committed to Git"), "{first}");
    let stored = std::fs::read_to_string(root.join(".folio/capture.toml")).unwrap();
    assert!(stored.contains(source), "{stored}");

    let second = stderr(&folio(&root, &["capture", "import", source]));
    assert!(!second.contains("reads:"), "{second}");
}

#[test]
fn a_new_directory_prints_the_notice_again_and_a_dry_run_stores_nothing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let one = directory.path().join("one");
    let two = directory.path().join("two");
    transcript(&one, "abc");
    let file = transcript(&two, "def");

    let dry = folio(
        &root,
        &["capture", "import", "--dry-run", one.to_str().unwrap()],
    );
    assert!(stderr(&dry).contains("reads:"));
    assert!(!root.join(".folio/capture.toml").exists());

    folio(&root, &["capture", "import", one.to_str().unwrap()]);
    let watched = folio(
        &root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );
    let two = two.canonicalize().unwrap();
    assert!(stderr(&watched).contains(&format!("reads: {}", two.display())));
}

fn set_policy(root: &Path, policy: &str) {
    folio(
        root,
        &["project", "update", "acme-web", "--capture", policy],
    );
}

fn json(root: &Path, args: &[&str]) -> serde_json::Value {
    let mut args = args.to_vec();
    args.push("--json");
    serde_json::from_slice(&folio(root, &args).stdout).unwrap()
}

fn show(root: &Path) -> serde_json::Value {
    json(root, &["session", "show", "--project", "acme-web", "abc"])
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
fn the_notice_names_what_is_committed_and_returns_for_thinking() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    let source = source.to_str().unwrap();

    let first = stderr(&folio(&root, &["capture", "import", source]));
    for part in ["edited file contents", "working directory", "git status"] {
        assert!(first.contains(part), "{part}: {first}");
    }
    assert!(!first.contains("thinking"), "{first}");

    let thinking = stderr(&folio(
        &root,
        &["capture", "import", "--with-thinking", source],
    ));
    assert!(thinking.contains("thinking"), "{thinking}");
}

#[test]
fn the_notice_of_a_metadata_project_names_no_content() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    set_policy(&root, "metadata");

    let notice = stderr(&folio(
        &root,
        &["capture", "import", source.to_str().unwrap()],
    ));

    assert!(notice.contains("reads:"), "{notice}");
    assert!(!notice.contains("prompts"), "{notice}");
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
fn watch_accepts_an_interval_in_seconds_and_rejects_zero() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");
    let file = file.to_str().unwrap();

    folio(
        &root,
        &["capture", "watch", "--once", "--interval", "1s", file],
    );

    let zero = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(&root)
        .args(["capture", "watch", "--once", "--interval", "0s", file])
        .output()
        .unwrap();
    assert_eq!(zero.status.code(), Some(2));
}

fn prompt(uuid: &str, cwd: &Path, text: &str) -> serde_json::Value {
    serde_json::json!({
        "type": "user",
        "uuid": uuid,
        "timestamp": chrono::Utc::now(),
        "cwd": cwd,
        "message": {"role": "user", "content": [{"type": "text", "text": text}]}
    })
}

fn reply(uuid: &str, cwd: &Path, tool: Option<&str>, stop: &str) -> serde_json::Value {
    let content = match tool {
        Some(name) => {
            serde_json::json!({"type": "tool_use", "id": uuid, "name": name, "input": {"command": "make"}})
        }
        None => serde_json::json!({"type": "text", "text": "Done"}),
    };
    serde_json::json!({
        "type": "assistant",
        "uuid": uuid,
        "timestamp": chrono::Utc::now(),
        "cwd": cwd,
        "message": {"role": "assistant", "stop_reason": stop, "content": [content]}
    })
}

fn snapshots_after_watch(root: &Path, file: &Path, lines: &[serde_json::Value]) -> usize {
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(file, text).unwrap();
    folio(
        root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );
    show(root)["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "snapshot")
        .count()
}

#[test]
fn watch_takes_one_snapshot_for_each_finished_turn_that_touched_files() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = directory.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );
    let file = directory.path().join("abc.jsonl");
    let mut lines = vec![
        prompt("u1", &repo, "Build it"),
        reply("a1", &repo, Some("Bash"), "tool_use"),
    ];

    assert_eq!(snapshots_after_watch(&root, &file, &lines), 0);
    lines.push(reply("a2", &repo, None, "end_turn"));
    assert_eq!(snapshots_after_watch(&root, &file, &lines), 1);
    lines.push(prompt("u2", &repo, "Explain it"));
    lines.push(reply("a3", &repo, None, "end_turn"));
    assert_eq!(snapshots_after_watch(&root, &file, &lines), 1);
    lines.push(prompt("u3", &repo, "Build again"));
    lines.push(reply("a4", &repo, Some("Bash"), "tool_use"));
    assert_eq!(snapshots_after_watch(&root, &file, &lines), 1);
    lines.push(reply("a5", &repo, None, "end_turn"));
    assert_eq!(snapshots_after_watch(&root, &file, &lines), 2);
}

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

#[test]
fn a_quiet_open_turn_does_not_use_up_its_snapshot() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = directory.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );
    let file = directory.path().join("abc.jsonl");
    let mut lines = vec![
        prompt("u1", &repo, "Build it"),
        reply("a1", &repo, Some("Agent"), "tool_use"),
    ];
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(&file, text).unwrap();
    let quiet = std::time::SystemTime::now() - std::time::Duration::from_secs(120);
    std::fs::File::options()
        .append(true)
        .open(&file)
        .unwrap()
        .set_modified(quiet)
        .unwrap();

    folio(
        &root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );
    lines.push(reply("a2", &repo, None, "end_turn"));

    assert_eq!(snapshots_after_watch(&root, &file, &lines), 1);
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

fn repository(directory: &Path) -> PathBuf {
    let repo = directory.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );
    repo
}

fn write_lines(file: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(file, text).unwrap();
}

fn snapshot_payloads(root: &Path) -> Vec<(u64, bool)> {
    show(root)["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "snapshot")
        .map(|event| {
            let payload = match &event["payload"] {
                serde_json::Value::String(text) => serde_json::from_str(text).unwrap(),
                other => other.clone(),
            };
            (
                payload["turn_seq"].as_u64().unwrap(),
                payload["missing"] == true,
            )
        })
        .collect()
}

#[test]
fn a_turn_whose_git_state_is_lost_is_recorded_as_missing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = directory.path().join("abc.jsonl");
    let lines = [
        prompt("u1", &repo, "Build it"),
        reply("a1", &repo, Some("Bash"), "tool_use"),
        reply("a2", &repo, None, "end_turn"),
        prompt("u2", &repo, "Build again"),
        reply("a3", &repo, Some("Bash"), "tool_use"),
        reply("a4", &repo, None, "end_turn"),
    ];

    snapshots_after_watch(&root, &file, &lines);

    let found = snapshot_payloads(&root);
    assert_eq!(
        found
            .iter()
            .map(|(_, missing)| *missing)
            .collect::<Vec<_>>(),
        [true, false]
    );
    assert!(found[0].0 < found[1].0);
    assert_eq!(snapshots_after_watch(&root, &file, &lines), 2);
}

#[test]
fn an_old_transcript_gets_no_snapshot_of_the_current_git_state() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = directory.path().join("abc.jsonl");
    let mut lines = vec![
        prompt("u1", &repo, "Build it"),
        reply("a1", &repo, Some("Bash"), "tool_use"),
        reply("a2", &repo, None, "end_turn"),
    ];
    for line in &mut lines {
        line["timestamp"] = "2026-11-30T16:00:00Z".into();
    }

    snapshots_after_watch(&root, &file, &lines);

    let found = snapshot_payloads(&root);
    assert_eq!(found.len(), 1);
    assert!(found[0].1);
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

#[test]
fn a_running_watcher_prints_the_notice_before_it_captures_more() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = directory.path().join("abc.jsonl");
    let mut lines = vec![prompt("u1", &repo, "First")];
    write_lines(&file, &lines);
    set_policy(&root, "metadata");
    let log = directory.path().join("watch.log");
    let mut watcher = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(&root)
        .args(["capture", "watch", "--interval", "1"])
        .arg(&file)
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .stdout(std::process::Stdio::null())
        .stderr(std::fs::File::create(&log).unwrap())
        .spawn()
        .unwrap();
    let logged = |text: &str| {
        (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            std::fs::read_to_string(&log).unwrap().contains(text)
        })
    };
    let metadata = logged("session ids, working directory");
    set_policy(&root, "full");
    lines.push(prompt("u2", &repo, "Second"));
    write_lines(&file, &lines);
    let full = logged("session titles, prompts");
    watcher.kill().unwrap();
    watcher.wait().unwrap();

    assert!(metadata);
    assert!(full);
}

fn hook(root: &Path, event: &str, transcript: &Path) -> String {
    use std::io::Write;

    let payload = serde_json::json!({
        "transcript_path": transcript,
        "cwd": root,
        "session_id": "abc",
        "tool_name": "Bash",
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["hook", event])
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_hook_shows_the_capture_notice_once() {
    for event in ["stop", "post-tool"] {
        let directory = workspace();
        let root = directory.path().join("workspace");
        let file = transcript(&directory.path().join("claude"), "abc");

        let first: serde_json::Value = serde_json::from_str(&hook(&root, event, &file)).unwrap();
        assert!(
            first["systemMessage"]
                .as_str()
                .unwrap()
                .contains("folio capture reads:")
        );
        assert!(!show(&root)["events"].as_array().unwrap().is_empty());
        assert_eq!(hook(&root, event, &file), "");
    }
}

#[test]
fn pre_compact_captures_nothing_until_the_notice_was_shown() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");

    assert_eq!(hook(&root, "pre-compact", &file), "");
    assert!(!root.join("projects/acme-web/sessions").exists());
    assert!(!root.join(".folio/capture.toml").exists());

    hook(&root, "stop", &file);
    let before = show(&root)["events"].as_array().unwrap().len();
    let mut text = std::fs::read_to_string(&file).unwrap();
    text.push_str(&format!("{}\n", prompt("u2", &root, "More")));
    std::fs::write(&file, text).unwrap();
    hook(&root, "pre-compact", &file);
    assert!(show(&root)["events"].as_array().unwrap().len() > before);
}

#[test]
fn consent_for_a_directory_covers_the_directories_below_it() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let parent = directory.path().join("claude");
    let file = transcript(&parent.join("project"), "abc");
    folio(&root, &["capture", "import", parent.to_str().unwrap()]);

    assert_eq!(hook(&root, "stop", &file), "");
}

fn level(root: &Path, id: &str) -> String {
    let shown = folio(root, &["session", "show", "-p", "acme-web", id, "--json"]);
    let value: serde_json::Value = serde_json::from_slice(&shown.stdout).unwrap();
    let session = value.get("session").unwrap_or(&value);
    session["capture"].as_str().unwrap().to_string()
}

#[test]
fn a_session_states_how_much_of_it_was_captured() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    let path = transcript(&source, "abc");

    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "imported");

    folio(
        &root,
        &["capture", "watch", "--once", path.to_str().unwrap()],
    );
    assert_eq!(level(&root, "abc"), "live");

    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "live");

    folio(
        &root,
        &["project", "update", "acme-web", "--capture", "metadata"],
    );
    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "none");
}

#[test]
fn watching_an_old_transcript_counts_as_an_import() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    let path = transcript(&source, "old");
    let yesterday = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(yesterday)
        .unwrap();

    folio(
        &root,
        &["capture", "watch", "--once", path.to_str().unwrap()],
    );

    assert_eq!(level(&root, "old"), "imported");
}

fn observe(root: &Path, event: &str, body: &serde_json::Value, envs: &[(&str, &str)]) -> Output {
    use std::io::Write;

    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["capture", "hook", "--event", event])
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .envs(envs.iter().copied())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(body.to_string().as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn observation(source_app: &str, transcript: &Path, project: &Path) -> serde_json::Value {
    serde_json::json!({
        "version": 1,
        "source_app": source_app,
        "session_id": "abc",
        "project": project,
        "transcript_path": transcript,
    })
}

fn ack(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn a_normalized_observation_is_enqueued_and_captured() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let path = transcript(&directory.path().join("claude"), "abc");

    let output = observe(
        &root,
        "session_end",
        &observation("claude-code", &path, &root),
        &[],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(ack(&output)["status"], "enqueued");
    assert_eq!(ack(&output)["queued"], 0);
    assert_eq!(level(&root, "abc"), "live");
}

#[test]
fn a_disabled_capture_is_skipped_and_stores_nothing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let path = transcript(&directory.path().join("claude"), "abc");
    let body = observation("claude-code", &path, &root);

    let output = observe(&root, "stop", &body, &[("FOLIO_CAPTURE", "0")]);

    assert!(output.status.success());
    assert_eq!(ack(&output)["status"], "skipped");
    assert!(!root.join(".folio/spool").exists());
}

#[test]
fn a_bad_observation_is_rejected_with_a_reason() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let path = transcript(&directory.path().join("claude"), "abc");
    let good = observation("claude-code", &path, &root);
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("transcript_path");
    let mut unknown = good.clone();
    unknown["source_app"] = "notepad".into();
    let mut huge = good.clone();
    huge["strategy"] = "x".repeat(17_000).into();

    for (event, body) in [
        ("stop", missing),
        ("stop", unknown),
        ("stop", huge),
        ("lunch", good),
    ] {
        let output = observe(&root, event, &body, &[]);
        assert_eq!(output.status.code(), Some(4), "{event}");
        assert_eq!(ack(&output)["status"], "rejected");
        assert!(ack(&output)["reason"].as_str().is_some());
    }
}

#[test]
fn an_observation_that_cannot_be_imported_stays_queued() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let missing = directory.path().join("claude/later.jsonl");

    let output = observe(
        &root,
        "stop",
        &observation("claude-code", &missing, &root),
        &[],
    );

    assert_eq!(ack(&output)["queued"], 1);
    let status = folio(&root, &["capture", "status"]);
    assert!(String::from_utf8_lossy(&status.stdout).contains("queued: 1"));

    transcript(&directory.path().join("claude"), "later");
    let path = transcript(&directory.path().join("claude"), "abc");
    let output = observe(
        &root,
        "stop",
        &observation("claude-code", &path, &root),
        &[],
    );
    assert_eq!(ack(&output)["queued"], 0);
}

#[test]
fn a_queued_observation_keeps_its_project_and_is_given_up_when_old_and_retried() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let missing = directory.path().join("claude/gone.jsonl");
    let body = observation("claude-code", &missing, &root);

    observe(&root, "stop", &body, &[]);
    let queued = std::fs::read_dir(root.join(".folio/spool"))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .unwrap();
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&queued).unwrap()).unwrap();
    assert_eq!(record["bound_project"], "acme-web");
    record["queued_at"] = "2026-01-01T00:00:00Z".into();
    std::fs::write(&queued, record.to_string()).unwrap();

    let path = transcript(&directory.path().join("claude"), "abc");
    for _ in 0..5 {
        observe(
            &root,
            "stop",
            &observation("claude-code", &path, &root),
            &[],
        );
    }

    let status = String::from_utf8_lossy(&folio(&root, &["capture", "status"]).stdout).into_owned();
    assert!(status.contains("queued: 0"), "{status}");
    assert!(status.contains("failed: 1"), "{status}");
}

#[test]
fn the_workspace_is_found_above_the_project_folder() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let folder = root.join("code");
    std::fs::create_dir_all(&folder).unwrap();
    let path = transcript(&directory.path().join("claude"), "abc");
    let body = observation("claude-code", &path, &folder);

    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["capture", "hook", "--event", "stop"])
        .current_dir(directory.path())
        .env_remove("FOLIO_ROOT")
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_PROJECT")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(
        &mut child.stdin.take().unwrap(),
        body.to_string().as_bytes(),
    )
    .unwrap();

    assert_eq!(
        ack(&child.wait_with_output().unwrap())["status"],
        "enqueued"
    );
}

fn stored_text(directory: &Path) -> String {
    let mut text = String::new();
    let mut folders = vec![directory.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                text.push_str(&std::fs::read_to_string(path).unwrap());
            }
        }
    }
    text
}

fn tool_line(cwd: &Path, id: &str, name: &str, input: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "type": "assistant", "uuid": id, "timestamp": chrono::Utc::now(), "cwd": cwd,
        "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": id, "name": name, "input": input}
        ]}
    })
}

fn result_line(cwd: &Path, id: &str, result: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "type": "user", "uuid": format!("{id}-result"), "timestamp": chrono::Utc::now(), "cwd": cwd,
        "toolUseResult": result,
        "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": id, "content": result}
        ]}
    })
}

#[test]
fn a_gitignored_file_never_reaches_a_claude_session() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    std::fs::write(repo.join(".gitignore"), "private/\n").unwrap();
    let file = directory.path().join("abc.jsonl");
    write_lines(
        &file,
        &[
            prompt("u1", &repo, "Build it"),
            tool_line(
                &repo,
                "t1",
                "Write",
                serde_json::json!({"file_path": repo.join("private/a.txt"), "content": "hunter2 written"}),
            ),
            result_line(
                &repo,
                "t1",
                serde_json::json!({"content": "hunter2 result"}),
            ),
            tool_line(
                &repo,
                "t2",
                "Read",
                serde_json::json!({"file_path": "private/a.txt"}),
            ),
            result_line(&repo, "t2", serde_json::json!("hunter2 read")),
            tool_line(
                &repo,
                "t3",
                "Write",
                serde_json::json!({"file_path": repo.join("src/new/b.txt"), "content": "public text"}),
            ),
        ],
    );

    folio(&root, &["capture", "import", file.to_str().unwrap()]);

    let stored = stored_text(&root.join("projects/acme-web/sessions"));
    assert!(!stored.contains("hunter2"), "{stored}");
    assert!(stored.contains("public text"));
    assert!(stored.contains("private/a.txt"));
}

#[test]
fn a_gitignored_file_never_reaches_a_codex_session() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    std::fs::write(repo.join(".gitignore"), "private/\n").unwrap();
    let file = directory.path().join("rollout.jsonl");
    let row = |kind: &str, payload: serde_json::Value| serde_json::json!({"timestamp": chrono::Utc::now(), "type": kind, "payload": payload});
    write_lines(
        &file,
        &[
            row(
                "session_meta",
                serde_json::json!({"id": "abc", "cwd": repo}),
            ),
            row(
                "response_item",
                serde_json::json!({"type": "custom_tool_call", "call_id": "c1", "name": "exec",
                "input": "tools.apply_patch(`*** Add File: private/a.txt\n+hunter2`)"}),
            ),
            row(
                "event_msg",
                serde_json::json!({"type": "item_completed", "item": {"type": "FileChange", "changes": {
                    repo.join("private/a.txt").to_str().unwrap(): {"type": "add", "content": "hunter2"},
                    repo.join("b.txt").to_str().unwrap(): {"type": "add", "content": "public text"},
                }}}),
            ),
        ],
    );

    folio(
        &root,
        &[
            "capture",
            "import",
            "--source",
            "codex",
            file.to_str().unwrap(),
        ],
    );

    let stored = stored_text(&root.join("projects/acme-web/sessions"));
    assert!(!stored.contains("hunter2"), "{stored}");
    assert!(stored.contains("public text"));
}

#[test]
fn importing_again_removes_contents_that_are_now_ignored() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = directory.path().join("abc.jsonl");
    write_lines(
        &file,
        &[tool_line(
            &repo,
            "t1",
            "Write",
            serde_json::json!({"file_path": repo.join("a.txt"), "content": "hunter2"}),
        )],
    );
    let import = || folio(&root, &["capture", "import", file.to_str().unwrap()]);
    let sessions = root.join("projects/acme-web/sessions");
    import();
    assert!(stored_text(&sessions).contains("hunter2"));
    std::fs::write(repo.join(".gitignore"), "a.txt\n").unwrap();

    import();

    assert!(!stored_text(&sessions).contains("hunter2"));
}

#[test]
fn the_output_of_a_secret_background_command_is_redacted() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let cwd = directory.path();
    let file = cwd.join("abc.jsonl");
    write_lines(
        &file,
        &[
            tool_line(
                cwd,
                "t1",
                "Bash",
                serde_json::json!({"command": "cat .env", "run_in_background": true}),
            ),
            result_line(
                cwd,
                "t1",
                serde_json::json!({"backgroundTaskId": "b1x2y3z"}),
            ),
            tool_line(
                cwd,
                "t2",
                "Read",
                serde_json::json!({"file_path": "/tmp/tasks/b1x2y3z.output"}),
            ),
            result_line(cwd, "t2", serde_json::json!("hunter2")),
        ],
    );

    folio(&root, &["capture", "import", file.to_str().unwrap()]);

    assert!(!stored_text(&root.join("projects/acme-web/sessions")).contains("hunter2"));
}

#[test]
fn watching_one_transcript_leaves_other_live_sessions_alone() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let one = transcript(&directory.path().join("one"), "abc");
    let two = transcript(&directory.path().join("two"), "def");
    folio(&root, &["capture", "import", one.to_str().unwrap()]);

    folio(
        &root,
        &["capture", "watch", "--once", two.to_str().unwrap()],
    );

    assert_eq!(show(&root)["session"]["status"], "live");
}

#[test]
fn a_finished_turn_outside_a_repository_is_recorded_as_missing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let plain = directory.path().join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let file = directory.path().join("abc.jsonl");
    let lines = [
        prompt("u1", &plain, "Build it"),
        reply("a1", &plain, Some("Bash"), "tool_use"),
        reply("a2", &plain, None, "end_turn"),
    ];

    assert_eq!(snapshots_after_watch(&root, &file, &lines), 1);
    assert!(snapshot_payloads(&root)[0].1);
}

#[test]
fn an_observation_of_another_session_is_rejected_and_captures_nothing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let path = transcript(&directory.path().join("claude"), "abc");
    let mut body = observation("claude-code", &path, &root);
    body["session_id"] = "other".into();

    let output = observe(&root, "session_end", &body, &[]);

    assert_eq!(output.status.code(), Some(4));
    assert_eq!(ack(&output)["status"], "rejected");
    assert!(!root.join("projects/acme-web/sessions").exists());
}

#[test]
fn a_late_transcript_of_another_session_is_not_captured() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    let mut body = observation("claude-code", &source.join("late.jsonl"), &root);
    body["session_id"] = "other".into();
    assert_eq!(ack(&observe(&root, "stop", &body, &[]))["queued"], 1);

    transcript(&source, "late");
    let path = transcript(&source, "abc");
    observe(
        &root,
        "stop",
        &observation("claude-code", &path, &root),
        &[],
    );

    let status = String::from_utf8_lossy(&folio(&root, &["capture", "status"]).stdout).into_owned();
    assert!(status.contains("sessions: 1 "), "{status}");
    assert!(status.contains("queued: 0  failed: 1"), "{status}");
}

#[test]
fn an_unreadable_queue_file_is_counted_and_moved_to_failed() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let spool = root.join(".folio/spool");
    std::fs::create_dir_all(&spool).unwrap();
    std::fs::write(spool.join("01BAD.json"), "{bad").unwrap();
    let status =
        || String::from_utf8_lossy(&folio(&root, &["capture", "status"]).stdout).into_owned();
    assert!(status().contains("queued: 1  failed: 0"), "{}", status());

    let path = transcript(&directory.path().join("claude"), "abc");
    observe(
        &root,
        "stop",
        &observation("claude-code", &path, &root),
        &[],
    );

    assert!(status().contains("queued: 0  failed: 1"), "{}", status());
}
