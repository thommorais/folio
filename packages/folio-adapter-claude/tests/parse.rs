use std::fs;

use folio_adapter_claude::ClaudeSource;
use folio_application::capture::{CaptureSource, ParseOptions, ParsedSession};
use folio_domain::SessionEventKind;
use serde_json::json;

fn fixture(with_thinking: bool) -> (tempfile::TempDir, ParsedSession) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("projects");
    fs::create_dir_all(root.join("encoded")).unwrap();
    let path = root.join("encoded/abc.jsonl");
    let lines = vec![
        json!({"type": "mode", "sessionId": "abc"}),
        json!({
            "type": "user",
            "uuid": "u1",
            "parentUuid": null,
            "timestamp": "2026-11-30T16:00:00Z",
            "cwd": "/tmp/acme",
            "gitBranch": "feat/x",
            "version": "2.1.326",
            "isSidechain": false,
            "message": {"role": "user", "content": [{"type": "text", "text": "Build the callback"}]}
        }),
        json!({
            "type": "assistant",
            "uuid": "a1",
            "parentUuid": "u1",
            "timestamp": "2026-11-30T16:00:01Z",
            "cwd": "/tmp/acme",
            "gitBranch": "feat/x",
            "version": "2.1.326",
            "isSidechain": false,
            "message": {"role": "assistant", "model": "claude-sonnet", "content": [
                {"type": "text", "text": "I will write it."},
                {"type": "thinking", "thinking": "private"},
                {"type": "tool_use", "id": "toolu_1", "name": "Write", "input": {"file_path": "/tmp/acme/callback.rs", "content": "fn callback() {}"}}
            ]}
        }),
        json!({
            "type": "user",
            "uuid": "u2",
            "parentUuid": "a1",
            "timestamp": "2026-11-30T16:00:02Z",
            "cwd": "/tmp/acme",
            "gitBranch": "feat/x",
            "version": "2.1.326",
            "isSidechain": false,
            "toolUseResult": [{"type": "text", "text": "ok"}],
            "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "toolu_1", "content": "ok"}]}
        }),
        json!({"type": "ai-title", "aiTitle": "Callback work"}),
        json!({
            "type": "user",
            "uuid": "u3",
            "isMeta": true,
            "message": {"role": "user", "content": [{"type": "text", "text": "injected"}]}
        }),
    ];
    let mut text = String::new();
    for line in lines {
        text.push_str(&line.to_string());
        text.push('\n');
    }
    fs::write(&path, &text).unwrap();
    let source = ClaudeSource;
    let refs = source.discover(std::slice::from_ref(&root)).unwrap();
    let parsed = source
        .parse(
            &refs[0],
            ParseOptions {
                with_thinking,
                ..Default::default()
            },
        )
        .unwrap();
    (directory, parsed)
}

#[test]
fn parses_claude_events_without_duplicate_tool_results() {
    let (_directory, parsed) = fixture(false);
    assert_eq!(parsed.title, "Callback work");
    assert_eq!(parsed.cwd, "/tmp/acme");
    assert_eq!(parsed.git_branch, "feat/x");
    assert_eq!(parsed.model, "claude-sonnet");
    assert!(
        parsed
            .events
            .iter()
            .any(|event| event.kind == SessionEventKind::SessionStart)
    );
    assert!(
        parsed
            .events
            .iter()
            .any(|event| event.kind == SessionEventKind::TurnStart)
    );
    assert!(
        parsed
            .events
            .iter()
            .any(|event| event.kind == SessionEventKind::TurnEnd)
    );
    assert!(
        parsed
            .events
            .iter()
            .any(|event| event.kind == SessionEventKind::FileChange)
    );
    assert_eq!(
        parsed
            .events
            .iter()
            .filter(|event| event.kind == SessionEventKind::ToolResult)
            .count(),
        1
    );
    assert!(
        !parsed
            .events
            .iter()
            .any(|event| event.kind == SessionEventKind::Thinking)
    );
    assert!(
        parsed
            .events
            .iter()
            .all(|event| !event.payload.contains("injected"))
    );
    assert_eq!(
        parsed.events.len(),
        parsed.events.last().unwrap().seq as usize
    );
}

#[test]
fn includes_thinking_when_requested() {
    let (_directory, parsed) = fixture(true);
    assert!(
        parsed
            .events
            .iter()
            .any(|event| event.kind == SessionEventKind::Thinking)
    );
}

#[test]
fn a_synthetic_message_keeps_the_last_real_model() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("projects");
    fs::create_dir_all(root.join("encoded")).unwrap();
    let message = |uuid: &str, model: &str| {
        json!({
            "type": "assistant",
            "uuid": uuid,
            "timestamp": "2026-11-30T16:00:00Z",
            "cwd": "/tmp/acme",
            "message": {"role": "assistant", "model": model, "content": [{"type": "text", "text": "Hi"}]}
        })
    };
    let text = format!(
        "{}\n{}\n",
        message("a1", "claude-sonnet"),
        message("a2", "<synthetic>")
    );
    fs::write(root.join("encoded/abc.jsonl"), text).unwrap();
    let source = ClaudeSource;
    let refs = source.discover(std::slice::from_ref(&root)).unwrap();
    let parsed = source.parse(&refs[0], ParseOptions::default()).unwrap();
    assert_eq!(parsed.model, "claude-sonnet");
}

#[test]
fn a_secret_file_never_reaches_the_events() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("projects");
    fs::create_dir_all(root.join("encoded")).unwrap();
    let call = |id: &str, name: &str, input: serde_json::Value| {
        json!({
            "type": "assistant",
            "uuid": format!("a-{id}"),
            "timestamp": "2026-11-30T16:00:00Z",
            "message": {"role": "assistant", "content": [
                {"type": "tool_use", "id": id, "name": name, "input": input}
            ]}
        })
    };
    let result = |id: &str| {
        json!({
            "type": "user",
            "uuid": format!("r-{id}"),
            "timestamp": "2026-11-30T16:00:01Z",
            "toolUseResult": {"file": {"content": "TOKEN=hunter2"}},
            "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": id, "content": "TOKEN=hunter2"}
            ]}
        })
    };
    let lines = [
        call(
            "t1",
            "Write",
            json!({"file_path": "/tmp/a/.env", "content": "TOKEN=hunter2"}),
        ),
        result("t1"),
        call("t2", "Read", json!({"file_path": "/tmp/a/.env"})),
        result("t2"),
        call(
            "t3",
            "Edit",
            json!({"file_path": "/tmp/a/key.pem", "old_string": "hunter2", "new_string": "hunter2"}),
        ),
        call(
            "t4",
            "Grep",
            json!({"pattern": "TOKEN", "path": "/tmp/a/.env", "output_mode": "content"}),
        ),
        result("t4"),
        call(
            "t5",
            "Grep",
            json!({"pattern": "TOKEN", "glob": ".env", "output_mode": "content"}),
        ),
        result("t5"),
        call(
            "t6",
            "Grep",
            json!({"pattern": "TOKEN", "glob": "**/.env*", "output_mode": "content"}),
        ),
        result("t6"),
        call(
            "t7",
            "Bash",
            json!({"command": "cat /tmp/a/.env | grep hunter2"}),
        ),
        result("t7"),
    ];
    let text = lines.map(|line| line.to_string()).join("\n");
    fs::write(root.join("encoded/abc.jsonl"), text).unwrap();
    let source = ClaudeSource;
    let refs = source.discover(std::slice::from_ref(&root)).unwrap();

    let parsed = source.parse(&refs[0], ParseOptions::default()).unwrap();

    for event in &parsed.events {
        assert!(!event.payload.contains("hunter2"), "{}", event.payload);
    }
    assert!(parsed.blobs.is_empty());
}

#[test]
fn discovers_a_single_file_and_tails_after_a_sequence() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("abc.jsonl");
    let line = json!({
        "type": "user",
        "uuid": "u1",
        "timestamp": "2026-11-30T16:00:00Z",
        "message": {"role": "user", "content": [{"type": "text", "text": "Hi"}]}
    });
    fs::write(&path, format!("{line}\n")).unwrap();
    let source = ClaudeSource;

    let refs = source.discover(&[path]).unwrap();
    let parsed = source.parse(&refs[0], ParseOptions::default()).unwrap();
    let tail = source.tail(&refs[0], 2, ParseOptions::default()).unwrap();

    assert_eq!(source.name(), "claude-code");
    assert_eq!(refs[0].source_session_id, "abc");
    assert_eq!(tail, parsed.events[2..]);
}

#[cfg(unix)]
#[test]
fn discovers_a_symlinked_transcript() {
    let directory = tempfile::tempdir().unwrap();
    let target = directory.path().join("real.jsonl");
    fs::write(&target, "{}\n").unwrap();
    let link = directory.path().join("link.jsonl");
    std::os::unix::fs::symlink(&target, &link).unwrap();

    let refs = ClaudeSource.discover(&[link]).unwrap();

    assert_eq!(refs[0].source_session_id, "link");
}

#[test]
fn a_first_line_without_a_time_takes_the_first_time_of_the_transcript() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("abc.jsonl");
    let lines = [
        json!({"type": "mode", "sessionId": "abc"}),
        json!({"type": "user", "uuid": "u1", "timestamp": "2026-01-02T10:00:00Z", "message": {"role": "user", "content": "hello"}}),
        json!({"type": "assistant", "uuid": "a1", "timestamp": "2026-01-02T10:05:00Z", "message": {"role": "assistant", "stop_reason": "end_turn", "content": [{"type": "text", "text": "hi"}]}}),
    ];
    fs::write(&path, lines.map(|line| line.to_string()).join("\n")).unwrap();
    let references = ClaudeSource.discover(&[path]).unwrap();

    let parsed = ClaudeSource
        .parse(&references[0], ParseOptions::default())
        .unwrap();

    let time = |minute| format!("2026-01-02T10:{minute}:00+00:00");
    assert_eq!(parsed.started_at.unwrap().to_rfc3339(), time("00"));
    assert_eq!(parsed.ended_at.unwrap().to_rfc3339(), time("05"));
    assert_eq!(parsed.events[0].at.to_rfc3339(), time("00"));
    assert_eq!(parsed.events.last().unwrap().at.to_rfc3339(), time("05"));
}
