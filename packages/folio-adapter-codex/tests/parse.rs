use std::fs;
use std::path::PathBuf;

use folio_adapter_codex::CodexSource;
use folio_application::capture::{CaptureSource, ParseOptions, ParsedSession};
use folio_domain::{SessionEvent, SessionEventKind};
use serde_json::{Value, json};

const ID: &str = "01a2-thread";

fn line(kind: &str, payload: Value) -> Value {
    json!({"timestamp": "2026-12-28T19:37:06Z", "type": kind, "payload": payload})
}

fn meta(id: &str, extra: Value) -> Value {
    let mut payload = json!({
        "id": id,
        "cwd": "/tmp/acme",
        "cli_version": "0.180.0",
        "source": "cli",
        "thread_source": "user",
        "git": {"branch": "feat/x", "commit_hash": "abc123"}
    });
    for (key, value) in extra.as_object().unwrap() {
        payload[key] = value.clone();
    }
    line("session_meta", payload)
}

fn message(role: &str, text: &str, provenance: Option<&str>) -> Value {
    let kind = if role == "assistant" {
        "output_text"
    } else {
        "input_text"
    };
    let mut payload =
        json!({"type": "message", "role": role, "content": [{"type": kind, "text": text}]});
    if let Some(provenance) = provenance {
        payload["internal_chat_message_metadata_passthrough"] =
            json!({"content_item_metadata": [{"provenance": {"type": provenance}}]});
    }
    line("response_item", payload)
}

fn call(id: &str, input: &str) -> Value {
    line(
        "response_item",
        json!({"type": "custom_tool_call", "call_id": id, "name": "exec", "input": input}),
    )
}

fn output(id: &str, text: &str) -> Value {
    line(
        "response_item",
        json!({"type": "custom_tool_call_output", "call_id": id, "output": [{"type": "input_text", "text": text}]}),
    )
}

fn changes(changes: Value) -> Value {
    line(
        "event_msg",
        json!({"type": "item_completed", "item": {"type": "FileChange", "status": "completed", "changes": changes}}),
    )
}

fn write(directory: &tempfile::TempDir, name: &str, lines: &[Value]) -> PathBuf {
    let folder = directory.path().join("2026/12/28");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(format!("{name}.jsonl"));
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(&path, text).unwrap();
    path
}

fn parse(lines: &[Value], with_thinking: bool) -> ParsedSession {
    let directory = tempfile::tempdir().unwrap();
    write(&directory, "rollout-x", lines);
    let refs = CodexSource
        .discover(&[directory.path().to_path_buf()])
        .unwrap();
    CodexSource
        .parse(
            &refs[0],
            ParseOptions {
                with_thinking,
                ..Default::default()
            },
        )
        .unwrap()
}

fn of(parsed: &ParsedSession, kind: SessionEventKind) -> Vec<&SessionEvent> {
    parsed
        .events
        .iter()
        .filter(|event| event.kind == kind)
        .collect()
}

fn session() -> Vec<Value> {
    vec![
        meta(ID, json!({})),
        line("turn_context", json!({"model": "gpt-test"})),
        message("developer", "system rules", Some("harness")),
        message("user", "# AGENTS.md instructions", Some("agents_md")),
        message("user", "Add a retry", Some("user")),
        line(
            "response_item",
            json!({"type": "reasoning", "summary": [{"type": "summary_text", "text": "thinking it over"}]}),
        ),
        call("c1", "text('patch')"),
        output("c1", "ok"),
        changes(json!({
            "/tmp/acme/new.rs": {"type": "add", "content": "fn retry() {}"},
            "/tmp/acme/old.rs": {"type": "update", "unified_diff": "@@ -1 +1 @@", "move_path": null}
        })),
        message("assistant", "Done", None),
        line("event_msg", json!({"type": "task_complete"})),
    ]
}

#[test]
fn discovers_the_thread_id_of_each_session() {
    let directory = tempfile::tempdir().unwrap();
    write(&directory, "rollout-a", &session());
    write(
        &directory,
        "rollout-b",
        &[meta("review", json!({"thread_source": "guardian_review"}))],
    );

    let refs = CodexSource
        .discover(&[directory.path().to_path_buf()])
        .unwrap();

    let ids: Vec<&str> = refs.iter().map(|r| r.source_session_id.as_str()).collect();
    assert_eq!(ids, [ID]);
}

#[test]
fn maps_a_session_to_the_shared_events() {
    let parsed = parse(&session(), false);

    assert_eq!(CodexSource.name(), "codex");
    assert_eq!(parsed.agent, "codex");
    assert_eq!(parsed.title, "Add a retry");
    assert_eq!(parsed.cwd, "/tmp/acme");
    assert_eq!(parsed.git_branch, "feat/x");
    assert_eq!(parsed.git_base, "abc123");
    assert_eq!(parsed.model, "gpt-test");
    assert_eq!(of(&parsed, SessionEventKind::TurnStart).len(), 1);
    assert_eq!(of(&parsed, SessionEventKind::Message).len(), 2);
    assert_eq!(of(&parsed, SessionEventKind::ToolCall).len(), 1);
    assert_eq!(of(&parsed, SessionEventKind::ToolResult).len(), 1);
    assert_eq!(of(&parsed, SessionEventKind::FileChange).len(), 2);
    assert_eq!(of(&parsed, SessionEventKind::Thinking).len(), 0);
    assert_eq!(parsed.blobs.len(), 1);
    assert!(
        of(&parsed, SessionEventKind::TurnEnd)[0]
            .payload
            .contains("ended")
    );
    assert!(parsed.events.iter().all(
        |event| !event.payload.contains("system rules") && !event.payload.contains("AGENTS.md")
    ));
    assert_eq!(
        parsed.events.len(),
        parsed.events.last().unwrap().seq as usize
    );
}

#[test]
fn keeps_reasoning_summaries_only_when_asked() {
    let parsed = parse(&session(), true);

    assert_eq!(of(&parsed, SessionEventKind::Thinking).len(), 1);
}

#[test]
fn a_turn_without_a_task_end_stays_open() {
    let mut lines = session();
    lines.pop();

    let parsed = parse(&lines, false);

    assert!(
        of(&parsed, SessionEventKind::TurnEnd)[0]
            .payload
            .contains("open")
    );
}

#[test]
fn marks_the_events_of_a_subagent_as_a_sidechain() {
    let parsed = parse(
        &[
            meta(
                ID,
                json!({"source": {"subagent": {}}, "thread_source": "subagent"}),
            ),
            message("user", "Search", Some("user")),
        ],
        false,
    );

    assert!(of(&parsed, SessionEventKind::Message)[0].sidechain);
}

#[test]
fn a_secret_file_never_reaches_the_events() {
    let parsed = parse(
        &[
            meta(ID, json!({})),
            call("c1", "tools.exec_command({cmd: 'cat /tmp/acme/.env'})"),
            output("c1", "TOKEN=hunter2"),
            call(
                "c2",
                "tools.apply_patch(`*** Add File: .env.local\n+TOKEN=hunter2`)",
            ),
            output("c2", "hunter2 written"),
            changes(json!({"/tmp/acme/.env": {"type": "add", "content": "TOKEN=hunter2"}})),
        ],
        false,
    );

    for event in &parsed.events {
        assert!(!event.payload.contains("hunter2"), "{}", event.payload);
    }
    assert!(parsed.blobs.is_empty());
}

fn leaks(lines: &[Value]) -> bool {
    let mut all = vec![meta(ID, json!({}))];
    all.extend_from_slice(lines);
    let parsed = parse(&all, false);
    parsed
        .events
        .iter()
        .any(|event| event.payload.contains("hunter2"))
}

#[test]
fn redacts_secret_paths_written_in_escaped_and_shell_forms() {
    for input in [
        r#"tools.apply_patch("*** Add File: .env\n+TOKEN=hunter2")"#,
        r#"cmd: "cat \".env\"""#,
        "cat .env|grep KEY",
        "cat .env&&ls",
        "cat server.key",
        "openssl rsa -in /etc/ssl/private.key",
        "head -n 1 server.key",
        r#"{"cmd":"base64 server.key"}"#,
        r#"{"command":["bash","-lc","F=server.key; cat $F"]}"#,
    ] {
        assert!(
            !leaks(&[call("c1", input), output("c1", "hunter2")]),
            "{input}"
        );
    }
}

#[test]
fn keeps_code_that_only_reads_a_key_property() {
    assert!(leaks(&[
        call("c1", "text(map.key)"),
        output("c1", "hunter2")
    ]));
}

#[test]
fn redacts_the_later_output_of_a_secret_call_that_yielded() {
    let wait = line(
        "response_item",
        json!({"type": "function_call", "call_id": "c2", "name": "wait", "arguments": "{\"cell_id\":\"11\",\"yield_time_ms\":1}"}),
    );

    assert!(!leaks(&[
        call("c1", "cat .env; sleep 60"),
        output("c1", "Script running with cell ID 11"),
        wait,
        output("c2", "hunter2"),
    ]));
}

#[test]
fn redacts_a_rename_onto_a_secret_path() {
    assert!(!leaks(&[changes(json!({
        "/tmp/acme/env.tmp": {"type": "update", "unified_diff": "+TOKEN=hunter2", "move_path": "/tmp/acme/.env"}
    }))]));
}

#[test]
fn drops_the_image_wrapper_from_a_prompt() {
    let mut prompt = message("user", "", Some("user"));
    prompt["payload"]["content"] = json!([
        {"type": "input_text", "text": "<image name=[Image #1] path=\"/tmp/a.png\">"},
        {"type": "input_image", "image_url": "data:"},
        {"type": "input_text", "text": "</image>"},
        {"type": "input_text", "text": "Fix this"}
    ]);

    let parsed = parse(&[meta(ID, json!({})), prompt], false);

    assert_eq!(parsed.title, "Fix this");
    assert!(
        of(&parsed, SessionEventKind::Message)[0]
            .payload
            .contains("\"Fix this\"")
    );
}

#[test]
fn a_reply_during_a_task_does_not_split_the_turn() {
    let started = line("event_msg", json!({"type": "task_started"}));
    let parsed = parse(
        &[
            meta(ID, json!({})),
            started,
            message("user", "Do it", Some("user")),
            message(
                "user",
                "<send_user_message_question_reply> yes",
                Some("user"),
            ),
            line("event_msg", json!({"type": "task_complete"})),
        ],
        false,
    );

    assert_eq!(of(&parsed, SessionEventKind::TurnStart).len(), 1);
    assert_eq!(of(&parsed, SessionEventKind::TurnEnd).len(), 1);
    assert_eq!(of(&parsed, SessionEventKind::Message).len(), 2);
}

#[test]
fn redacts_the_later_output_of_a_secret_process() {
    for (started, follow_up) in [
        (
            r#"{"exit_code":null,"session_id":87176,"output":""}"#,
            "text(await tools.write_stdin({session_id:87176,chars:\"\"}))",
        ),
        (
            "Process running with session ID 87176",
            r#"{"session_id":87176,"chars":""}"#,
        ),
        (
            "Script running with cell ID g12:3",
            r#"{"cell_id":"g12:3","yield_time_ms":1}"#,
        ),
    ] {
        assert!(
            !leaks(&[
                call("c1", "cat .env; sleep 60"),
                output("c1", started),
                call("c2", follow_up),
                output("c2", "hunter2"),
            ]),
            "{started}"
        );
    }
}

#[test]
fn keeps_the_output_of_a_process_that_read_no_secret() {
    assert!(leaks(&[
        call("c1", "cat .env; sleep 60"),
        output("c1", r#"{"session_id":87176}"#),
        call("c2", "tools.write_stdin({session_id:99,chars:\"\"})"),
        output("c2", "hunter2"),
    ]));
}
