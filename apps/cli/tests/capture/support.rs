use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub fn folio(root: &Path, args: &[&str]) -> Output {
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

pub fn workspace() -> tempfile::TempDir {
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

pub fn transcript(folder: &Path, name: &str) -> PathBuf {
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

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn set_policy(root: &Path, policy: &str) {
    folio(
        root,
        &["project", "update", "acme-web", "--capture", policy],
    );
}

pub fn json(root: &Path, args: &[&str]) -> serde_json::Value {
    let mut args = args.to_vec();
    args.push("--json");
    serde_json::from_slice(&folio(root, &args).stdout).unwrap()
}

pub fn show(root: &Path) -> serde_json::Value {
    json(root, &["session", "show", "--project", "acme-web", "abc"])
}

pub fn prompt(uuid: &str, cwd: &Path, text: &str) -> serde_json::Value {
    serde_json::json!({
        "type": "user",
        "uuid": uuid,
        "timestamp": chrono::Utc::now(),
        "cwd": cwd,
        "message": {"role": "user", "content": [{"type": "text", "text": text}]}
    })
}

pub fn reply(uuid: &str, cwd: &Path, tool: Option<&str>, stop: &str) -> serde_json::Value {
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

pub fn repository(directory: &Path) -> PathBuf {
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

pub fn write_lines(file: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(file, text).unwrap();
}

pub fn hook(root: &Path, event: &str, transcript: &Path) -> String {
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

pub fn thinking_reply(uuid: &str, cwd: &Path) -> serde_json::Value {
    serde_json::json!({
        "type": "assistant",
        "uuid": uuid,
        "timestamp": chrono::Utc::now(),
        "cwd": cwd,
        "message": {"role": "assistant", "stop_reason": "tool_use", "content": [
            {"type": "thinking", "thinking": "Weigh the options"},
            {"type": "thinking", "thinking": "Pick one"},
        ]}
    })
}

pub fn finished_turn(repo: &Path) -> Vec<serde_json::Value> {
    vec![
        prompt("u1", repo, "Build it"),
        thinking_reply("a1", repo),
        reply("a2", repo, Some("Bash"), "tool_use"),
        reply("a3", repo, None, "end_turn"),
    ]
}

pub fn level(root: &Path, id: &str) -> String {
    let shown = folio(root, &["session", "show", "-p", "acme-web", id, "--json"]);
    let value: serde_json::Value = serde_json::from_slice(&shown.stdout).unwrap();
    let session = value.get("session").unwrap_or(&value);
    session["capture"].as_str().unwrap().to_string()
}
