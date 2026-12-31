use std::path::Path;
use std::process::Command;

use crate::support::{folio, json, level, set_policy, transcript, workspace};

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

fn hand_off(root: &Path, args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(args)
        .args(["--outcome", "succeeded", "-p", "acme-web"])
        .env("CLAUDE_CODE_SESSION_ID", "abc")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_session_without_a_transcript_shows_the_handoff_it_wrote() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    transcript(&source, "other");
    folio(&root, &["ticket", "create", "Retry", "-p", "acme-web"]);
    set_policy(&root, "metadata");
    folio(&root, &["capture", "import", source.to_str().unwrap()]);

    hand_off(&root, &["stop", "retry", "--auto"]);
    assert_eq!(level(&root, "abc"), "none");

    hand_off(&root, &["handoff", "write", "State.", "--ticket", "retry"]);
    assert_eq!(level(&root, "abc"), "handoff");
    assert_eq!(level(&root, "other"), "none");
    let listed = json(&root, &["session", "list", "-p", "acme-web"]);
    let mut levels: Vec<&str> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|session| session["capture"].as_str().unwrap())
        .collect();
    levels.sort_unstable();
    assert_eq!(levels, ["handoff", "none"]);

    set_policy(&root, "full");
    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "imported");
}
