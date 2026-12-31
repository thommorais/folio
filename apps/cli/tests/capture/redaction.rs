use std::path::Path;

use crate::support::{folio, prompt, repository, workspace, write_lines};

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
