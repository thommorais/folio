use std::path::Path;
use std::process::{Command, Output};

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_ROOT")
        .output()
        .unwrap()
}

fn ok(root: &Path, args: &[&str]) -> String {
    let output = run(root, args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn crystals(root: &Path) -> serde_json::Value {
    serde_json::from_str(&ok(root, &["crystal", "list", "-p", "acme", "--json"])).unwrap()
}

fn workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(init.status.success());
    let root = directory.path();
    ok(root, &["project", "create", "Acme"]);
    for title in ["One", "Two", "Three"] {
        ok(root, &["doc", "create", title, "-p", "acme", "--body", "b"]);
    }
    directory
}

const PROPOSE: [&str; 13] = [
    "crystal",
    "propose",
    "Retries",
    "--body",
    "Five tries.",
    "-p",
    "acme",
    "--source",
    "one",
    "--source",
    "two",
    "--source",
    "three",
];

#[test]
fn a_crystal_needs_three_different_sources() {
    let directory = workspace();
    let root = directory.path();
    let mut two = PROPOSE.to_vec();
    two[12] = "one";

    let output = run(root, &two);

    assert_eq!(output.status.code(), Some(4));
    assert_eq!(crystals(root), serde_json::json!([]));
}

#[test]
fn a_crystal_is_proposed_then_confirmed_and_goes_stale_when_a_source_changes() {
    let directory = workspace();
    let root = directory.path();

    ok(root, &PROPOSE);
    assert_eq!(crystals(root)[0]["state"], "proposed");
    ok(root, &["crystal", "confirm", "retries", "-p", "acme"]);
    assert_eq!(crystals(root)[0]["state"], "confirmed");
    assert_eq!(crystals(root)[0]["stale"], false);

    ok(
        root,
        &["doc", "update", "two", "-p", "acme", "--body", "changed"],
    );
    assert_eq!(crystals(root)[0]["stale"], true);

    ok(root, &["crystal", "dismiss", "retries", "-p", "acme"]);
    assert_eq!(crystals(root)[0]["state"], "dismissed");
}

#[test]
fn renaming_a_source_does_not_make_a_crystal_stale() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &PROPOSE);

    ok(
        root,
        &["doc", "update", "two", "-p", "acme", "--slug", "second"],
    );
    ok(
        root,
        &["doc", "create", "Two", "-p", "acme", "--body", "other"],
    );

    assert_eq!(crystals(root)[0]["stale"], false);
}

#[test]
fn a_decision_is_a_source_and_a_plain_doc_is_not_a_crystal() {
    let directory = workspace();
    let root = directory.path();
    ok(
        root,
        &[
            "decision",
            "propose",
            "Use A",
            "--context",
            "x",
            "-p",
            "acme",
        ],
    );
    let mut with_decision = PROPOSE.to_vec();
    with_decision[12] = "ADR-1";
    ok(root, &with_decision);
    assert_eq!(crystals(root)[0]["sources"], 3);
    assert_eq!(crystals(root)[0]["stale"], false);

    ok(root, &["decision", "accept", "1", "-p", "acme"]);
    assert_eq!(crystals(root)[0]["stale"], true);

    let plain = run(root, &["crystal", "confirm", "one", "-p", "acme"]);
    assert_eq!(plain.status.code(), Some(4));
}
