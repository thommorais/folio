use chrono::{DateTime, Duration, TimeZone, Utc};
use folio_application::secrets::{command_mentions_secret_path, mentions_secret_path};
use folio_application::snapshots::{TurnEnds, carry_snapshots, pending_turns};
use folio_domain::{SessionActor, SessionEvent, SessionEventKind};
use serde_json::{Value, json};

#[test]
fn a_command_that_names_a_key_file_is_secret() {
    for command in [
        "cat server.key",
        "head -n 1 server.key",
        "tail -5 server.key",
        "openssl pkey -noout -text server.key",
        "openssl rsa -in=server.key",
        "cat a.txt server.key",
        "base64 server.key",
        "sudo cat -- server.key",
        "cat < server.key",
        "FILE=server.key; cat $FILE",
        "cat {ca,server}.key",
        "cat *.key",
        "cat .key",
        "head -n 1 .key",
        "cat \\\n server.key",
    ] {
        assert!(command_mentions_secret_path(command), "{command}");
    }
}

#[test]
fn a_command_without_a_secret_file_is_not_secret() {
    assert!(!command_mentions_secret_path("cargo test --workspace"));
}

#[test]
fn code_that_runs_a_command_on_a_key_file_is_secret() {
    for code in [
        "tools.exec_command({cmd: 'head -n 1 server.key'})",
        "tools.exec_command({cmd: 'cat a.txt server.key'})",
        "tools.exec_command({cmd: 'base64 server.key'})",
        "tools.exec_command({cmd: 'cat < server.key'})",
        "tools.exec_command({cmd: 'FILE=server.key; cat $FILE'})",
        "tools.exec_command({cmd: 'cat {ca,server}.key'})",
        "read('server.key')",
        "read('.key')",
        "tools.exec_command({cmd: 'cat .key'})",
        "tools.apply_patch(`*** Add File: server.key\n+hunter2`)",
        r#"tools.apply_patch("*** Update File: server.key\n+hunter2")"#,
        r#"cmd: "cat \\\n server.key""#,
    ] {
        assert!(mentions_secret_path(code), "{code}");
    }
}

#[test]
fn code_that_reads_a_key_property_is_not_secret() {
    for code in [
        "text(map.key)",
        "const name = map.key",
        "return map.key",
        "items.map(item => item.key)",
        "found ? left.key : right.key",
        "a && map.key",
        "a + map.key",
        "[map.key, map.value]",
        "first()\nmap.key",
        "first()\n  .key",
        "first().key",
        "list[0].key",
    ] {
        assert!(!mentions_secret_path(code), "{code}");
    }
}

fn start() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap()
}

fn events(rows: &[(SessionEventKind, Value)]) -> Vec<SessionEvent> {
    rows.iter()
        .enumerate()
        .map(|(index, (kind, payload))| {
            SessionEvent::create(
                index as u32 + 1,
                *kind,
                SessionActor::Tool,
                start() + Duration::minutes(index as i64),
                payload.to_string(),
                format!("k{index}"),
                0,
                None,
                false,
                "test",
                "",
            )
            .unwrap()
        })
        .collect()
}

fn tool(name: &str) -> (SessionEventKind, Value) {
    (SessionEventKind::ToolCall, json!({"name": name}))
}

fn end(status: &str) -> (SessionEventKind, Value) {
    (SessionEventKind::TurnEnd, json!({"status": status}))
}

fn snapshot(turn: u32) -> (SessionEventKind, Value) {
    (SessionEventKind::Snapshot, json!({"turn_seq": turn}))
}

fn pending(rows: &[(SessionEventKind, Value)], ends: TurnEnds) -> Vec<(u32, bool)> {
    pending_turns(&events(rows), ends)
        .iter()
        .map(|turn| (turn.end, turn.overwritten))
        .collect()
}

#[test]
fn each_turn_that_touched_files_is_pending_on_its_own() {
    let rows = [tool("Write"), end("ended"), tool("Edit"), end("ended")];

    assert_eq!(pending(&rows, TurnEnds::Confirmed), [(2, true), (4, false)]);
}

#[test]
fn a_turn_that_only_reads_is_never_pending() {
    let rows = [tool("Write"), end("ended"), tool("Read"), end("ended")];

    assert_eq!(pending(&rows, TurnEnds::Confirmed), [(2, false)]);
}

#[test]
fn a_turn_with_a_snapshot_is_not_pending() {
    let rows = [
        tool("Write"),
        end("ended"),
        tool("Write"),
        end("ended"),
        snapshot(2),
    ];

    assert_eq!(pending(&rows, TurnEnds::Confirmed), [(4, false)]);
}

#[test]
fn a_snapshot_inside_a_turn_does_not_cover_later_edits() {
    let rows = [tool("Write"), tool("Write"), end("ended"), snapshot(2)];

    assert_eq!(pending(&rows, TurnEnds::Confirmed), [(3, false)]);
}

#[test]
fn an_open_turn_is_pending_only_when_all_ends_count() {
    let rows = [tool("Write"), end("open")];

    assert!(pending(&rows, TurnEnds::Confirmed).is_empty());
    assert_eq!(pending(&rows, TurnEnds::All), [(2, false)]);
}

#[test]
fn a_pending_turn_reports_when_its_work_stopped() {
    let rows = [tool("Write"), end("ended")];

    assert_eq!(
        pending_turns(&events(&rows), TurnEnds::Confirmed)[0].worked_at,
        start()
    );
}

fn from_lines(rows: &[(SessionEventKind, Value)], lines: &[&str]) -> Vec<SessionEvent> {
    let mut events = events(rows);
    for (event, line) in events.iter_mut().zip(lines) {
        event.raw_hash = (*line).to_string();
    }
    events
}

fn carried(earlier: &[SessionEvent], mut now: Vec<SessionEvent>) -> Value {
    carry_snapshots(earlier, &mut now);
    let last = now.last().unwrap();
    assert_eq!(last.kind, SessionEventKind::Snapshot);
    assert_eq!(last.seq as usize, now.len());
    let payload: Value = serde_json::from_str(&last.payload).unwrap();
    payload["turn_seq"].clone()
}

#[test]
fn a_snapshot_moves_with_the_lines_it_covers() {
    let earlier = from_lines(
        &[tool("Read"), tool("Write"), end("ended"), snapshot(3)],
        &["a", "b", "derived", ""],
    );
    let now = from_lines(&[tool("Write"), end("ended")], &["b", "derived"]);

    assert_eq!(carried(&earlier, now), 2);
}

#[test]
fn a_snapshot_whose_lines_are_gone_covers_no_turn() {
    let earlier = from_lines(
        &[tool("Write"), end("ended"), snapshot(2)],
        &["a", "derived", ""],
    );
    let now = from_lines(&[tool("Write"), end("ended")], &["b", "derived"]);

    assert_eq!(carried(&earlier, now), Value::Null);
}

#[test]
fn events_without_a_line_hash_do_not_move_a_snapshot() {
    let earlier = from_lines(
        &[tool("Write"), end("ended"), snapshot(2)],
        &["", "derived", ""],
    );
    let now = from_lines(
        &[tool("Write"), end("ended"), tool("Write"), end("ended")],
        &["", "derived", "", "derived"],
    );

    assert_eq!(carried(&earlier, now), Value::Null);
}
