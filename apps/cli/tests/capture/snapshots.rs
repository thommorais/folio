use std::path::Path;
use std::process::Command;

use crate::support::{
    finished_turn, folio, hook, prompt, reply, repository, show, transcript, workspace, write_lines,
};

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

fn turn_ends(root: &Path) -> Vec<u64> {
    show(root)["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "turn.end")
        .map(|event| event["seq"].as_u64().unwrap())
        .collect()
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
fn a_snapshot_follows_its_turn_when_an_import_renumbers_the_events() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = transcript(&directory.path().join("claude"), "abc");
    write_lines(&file, &finished_turn(&repo));
    folio(
        &root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );
    let before = turn_ends(&root);
    assert_eq!(snapshot_payloads(&root), [(before[0], false)]);

    folio(
        &root,
        &[
            "capture",
            "import",
            "--with-thinking",
            file.to_str().unwrap(),
        ],
    );
    let after = turn_ends(&root);
    assert_ne!(before, after);
    assert_eq!(snapshot_payloads(&root), [(after[0], false)]);

    hook(&root, "stop", &file);
    assert_eq!(snapshot_payloads(&root), [(after[0], false)]);
}

#[test]
fn a_snapshot_inside_an_open_turn_still_leaves_later_edits_pending() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = transcript(&directory.path().join("claude"), "abc");
    let mut lines = vec![
        prompt("u1", &repo, "Build it"),
        reply("a1", &repo, Some("Bash"), "tool_use"),
    ];
    write_lines(&file, &lines);
    folio(&root, &["capture", "import", file.to_str().unwrap()]);
    folio(
        &root,
        &["session", "snapshot", "--project", "acme-web", "abc"],
    );
    assert_eq!(snapshot_payloads(&root).len(), 1);

    lines.push(reply("a2", &repo, Some("Bash"), "tool_use"));
    lines.push(reply("a3", &repo, None, "end_turn"));
    write_lines(&file, &lines);
    folio(
        &root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );

    let end = turn_ends(&root)[0];
    assert_eq!(snapshot_payloads(&root).last(), Some(&(end, false)));
    assert_eq!(snapshot_payloads(&root).len(), 2);
}
