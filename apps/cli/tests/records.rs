use std::path::Path;
use std::process::{Command, Output};

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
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

fn json(root: &Path, args: &[&str]) -> serde_json::Value {
    serde_json::from_str(&ok(root, &[args, &["--json"]].concat())).unwrap()
}

fn workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(init.status.success());
    ok(directory.path(), &["project", "create", "Acme"]);
    directory
}

fn titles(hits: &serde_json::Value) -> Vec<String> {
    hits.as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["title"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn docs_and_knowledge_carry_a_unit_type_and_an_importance() {
    let directory = workspace();
    let root = directory.path();
    ok(
        root,
        &[
            "doc",
            "create",
            "Deploy",
            "-p",
            "acme",
            "--unit-type",
            "procedure",
            "--importance",
            "0.9",
        ],
    );
    ok(root, &["knowledge", "create", "Flaky port"]);
    ok(
        root,
        &[
            "knowledge",
            "update",
            "flaky-port",
            "--unit-type",
            "learning",
        ],
    );

    let doc = json(root, &["doc", "show", "deploy", "-p", "acme"]);
    assert_eq!(doc["meta"]["unit_type"], "procedure");
    assert_eq!(doc["meta"]["importance"], "0.9");
    let note = json(root, &["knowledge", "show", "flaky-port"]);
    assert_eq!(note["meta"]["unit_type"], "learning");
}

#[test]
fn an_unknown_unit_type_or_importance_is_rejected() {
    let directory = workspace();
    let root = directory.path();

    for flags in [
        ["--unit-type", "guess"],
        ["--importance", "1.5"],
        ["--importance", "0"],
    ] {
        let output = run(
            root,
            &[&["doc", "create", "Bad", "-p", "acme"][..], &flags].concat(),
        );
        assert_eq!(output.status.code(), Some(4), "{flags:?}");
    }
}

#[test]
fn search_puts_the_more_important_record_first() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["doc", "create", "Alpha retry", "-p", "acme"]);
    ok(
        root,
        &[
            "doc",
            "create",
            "Zulu retry",
            "-p",
            "acme",
            "--importance",
            "1.0",
        ],
    );

    let hits = json(root, &["search", "retry", "-p", "acme"]);

    assert_eq!(titles(&hits), ["Zulu retry", "Alpha retry"]);
}

#[test]
fn pin_and_unpin_tickets_docs_and_knowledge() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["ticket", "create", "Ship it", "-p", "acme"]);
    ok(root, &["doc", "create", "Deploy", "-p", "acme"]);
    ok(root, &["knowledge", "create", "Flaky port"]);

    for reference in ["ship-it", "deploy", "flaky-port"] {
        ok(root, &["pin", reference, "-p", "acme"]);
    }
    let pinned = json(root, &["pin", "-p", "acme"]);
    let mut listed: Vec<&str> = pinned
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["slug"].as_str().unwrap())
        .collect();
    listed.sort_unstable();
    assert_eq!(listed, ["deploy", "flaky-port", "ship-it"]);

    ok(root, &["unpin", "deploy", "-p", "acme"]);
    assert_eq!(
        json(root, &["pin", "-p", "acme"]).as_array().unwrap().len(),
        2
    );
}

#[test]
fn a_reference_that_names_two_records_is_refused_until_the_kind_is_given() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["ticket", "create", "Deploy", "-p", "acme"]);
    ok(root, &["doc", "create", "Deploy", "-p", "acme"]);

    let output = run(root, &["pin", "deploy", "-p", "acme"]);
    assert_eq!(output.status.code(), Some(4));

    ok(root, &["pin", "deploy", "-p", "acme", "--kind", "doc"]);
    assert_eq!(json(root, &["pin", "-p", "acme"])[0]["kind"], "doc");
}

#[test]
fn an_archived_record_is_not_pinned_in_place_of_a_live_one() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["ticket", "create", "Deploy", "-p", "acme"]);
    ok(root, &["doc", "create", "Deploy", "-p", "acme"]);
    ok(root, &["ticket", "archive", "deploy", "-p", "acme"]);

    ok(root, &["pin", "deploy", "-p", "acme"]);

    assert_eq!(json(root, &["pin", "-p", "acme"])[0]["kind"], "doc");
}

#[test]
fn an_archived_record_can_still_be_unpinned() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["doc", "create", "Deploy", "-p", "acme"]);
    ok(root, &["pin", "deploy", "-p", "acme"]);
    ok(root, &["doc", "archive", "deploy", "-p", "acme"]);

    ok(root, &["unpin", "deploy", "-p", "acme"]);
    ok(root, &["doc", "unarchive", "deploy", "-p", "acme"]);

    assert_eq!(
        json(root, &["pin", "-p", "acme"]).as_array().unwrap().len(),
        0
    );
}

#[test]
fn a_second_unpin_changes_nothing_and_succeeds() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["doc", "create", "Deploy", "-p", "acme"]);
    ok(root, &["pin", "deploy", "-p", "acme"]);

    ok(root, &["unpin", "deploy", "-p", "acme"]);
    ok(root, &["unpin", "deploy", "-p", "acme"]);
}
