use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::support::{
    finished_turn, folio, json, repository, stderr, transcript, workspace, write_lines,
};

fn attempt(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .output()
        .unwrap()
}

fn events_file(folder: &Path) -> Option<PathBuf> {
    std::fs::read_dir(folder).unwrap().find_map(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() {
            events_file(&path)
        } else {
            path.ends_with("events.ndjson").then_some(path)
        }
    })
}

fn damaged_session(directory: &Path, root: &Path) -> (PathBuf, PathBuf, String) {
    let folder = directory.join("claude");
    let file = transcript(&folder, "abc");
    write_lines(&file, &finished_turn(&repository(directory)));
    folio(
        root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );
    let events = events_file(root).unwrap();
    let mut stored = std::fs::OpenOptions::new()
        .append(true)
        .open(&events)
        .unwrap();
    stored.write_all(b"{\"seq\":99,\"ki").unwrap();
    let text = std::fs::read_to_string(&events).unwrap();
    assert!(text.contains("\"kind\":\"snapshot\""));
    (folder, events, text)
}

#[test]
fn an_import_keeps_the_events_it_cannot_read_and_names_the_session() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let (folder, events, before) = damaged_session(directory.path(), &root);

    let output = attempt(&root, &["capture", "import", folder.to_str().unwrap()]);

    assert!(!output.status.success());
    let error = stderr(&output);
    assert!(error.contains("session abc"), "{error}");
    assert!(error.contains("events.ndjson line"), "{error}");
    assert_eq!(std::fs::read_to_string(events).unwrap(), before);
}

#[test]
fn an_import_continues_with_the_other_sessions() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let (folder, events, before) = damaged_session(directory.path(), &root);
    transcript(&folder, "aaa");
    transcript(&folder, "def");

    let output = attempt(&root, &["capture", "import", folder.to_str().unwrap()]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("imported 2 sessions"));
    let sessions = json(&root, &["session", "list", "--project", "acme-web"]);
    assert_eq!(sessions.as_array().unwrap().len(), 3);
    assert_eq!(std::fs::read_to_string(events).unwrap(), before);
}

#[test]
fn a_watch_reports_the_session_it_cannot_read_and_imports_the_others() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let (folder, events, before) = damaged_session(directory.path(), &root);
    transcript(&folder, "def");

    let output = attempt(
        &root,
        &["capture", "watch", "--once", folder.to_str().unwrap()],
    );

    assert!(stderr(&output).contains("session abc"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("imported 1 sessions"));
    assert_eq!(std::fs::read_to_string(events).unwrap(), before);
}
