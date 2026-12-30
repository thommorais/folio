use std::fs;

use folio_adapter_claude::{ClaudeSource, ParseOptions};
use folio_domain::SessionEventKind;
use serde_json::json;

fn fixture(with_thinking: bool) -> (tempfile::TempDir, folio_adapter_claude::ParsedSession) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("projects");
    fs::create_dir_all(root.join("encoded")).unwrap();
    let path = root.join("encoded/abc.jsonl");
    let lines = vec![
        json!({"type": "session-owner", "sessionId": "abc"}),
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
    let source = ClaudeSource::new(&root);
    let refs = source.discover().unwrap();
    let parsed = source
        .parse(&refs[0], ParseOptions { with_thinking })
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
    let source = ClaudeSource::new(&root);
    let refs = source.discover().unwrap();
    let parsed = source.parse(&refs[0], ParseOptions::default()).unwrap();
    assert_eq!(parsed.model, "claude-sonnet");
}
