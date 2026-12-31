use std::path::Path;
use std::process::{Command, Output};

use crate::support::{folio, level, stderr, transcript, workspace};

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
