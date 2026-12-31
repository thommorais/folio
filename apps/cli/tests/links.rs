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
    let root = directory.path();
    ok(root, &["project", "create", "Acme"]);
    ok(root, &["doc", "create", "Retry policy v1", "-p", "acme"]);
    ok(root, &["doc", "create", "Retry policy v2", "-p", "acme"]);
    directory
}

#[test]
fn a_link_is_listed_from_both_ends_with_its_reason() {
    let directory = workspace();
    let root = directory.path();

    ok(
        root,
        &[
            "link",
            "add",
            "retry-policy-v2",
            "replaces",
            "retry-policy-v1",
            "-p",
            "acme",
            "--reason",
            "new limits",
        ],
    );

    for reference in ["retry-policy-v1", "retry-policy-v2"] {
        let links = json(root, &["link", "list", reference, "-p", "acme"]);
        assert_eq!(links[0]["kind"], "replaces", "{links}");
        assert_eq!(links[0]["from"], "retry-policy-v2");
        assert_eq!(links[0]["to"], "retry-policy-v1");
        assert_eq!(links[0]["reason"], "new limits");
    }
}

#[test]
fn a_record_cannot_link_to_itself_and_a_missing_one_is_not_found() {
    let directory = workspace();
    let root = directory.path();

    let own = run(
        root,
        &[
            "link",
            "add",
            "retry-policy-v1",
            "replaces",
            "retry-policy-v1",
            "-p",
            "acme",
        ],
    );
    let missing = run(
        root,
        &[
            "link",
            "add",
            "retry-policy-v1",
            "replaces",
            "nope",
            "-p",
            "acme",
        ],
    );

    assert_eq!(own.status.code(), Some(4));
    assert_eq!(missing.status.code(), Some(3));
}

#[test]
fn search_as_of_a_date_leaves_out_later_and_replaced_records() {
    let directory = workspace();
    let root = directory.path();
    ok(
        root,
        &[
            "link",
            "add",
            "retry-policy-v2",
            "replaces",
            "retry-policy-v1",
            "-p",
            "acme",
        ],
    );
    let slugs = |hits: serde_json::Value| -> Vec<String> {
        hits.as_array()
            .unwrap()
            .iter()
            .map(|hit| hit["slug"].as_str().unwrap().to_string())
            .collect()
    };

    let today = json(
        root,
        &["search", "retry", "-p", "acme", "--as-of", "2999-01-01"],
    );
    let before = json(
        root,
        &["search", "retry", "-p", "acme", "--as-of", "2000-01-01"],
    );

    assert_eq!(slugs(today), ["retry-policy-v2"]);
    assert_eq!(slugs(before), Vec::<String>::new());
}

#[test]
fn replaces_cannot_loop_and_a_deleted_replacement_hides_nothing() {
    let directory = workspace();
    let root = directory.path();
    ok(
        root,
        &[
            "link",
            "add",
            "retry-policy-v2",
            "replaces",
            "retry-policy-v1",
            "-p",
            "acme",
        ],
    );

    let back = run(
        root,
        &[
            "link",
            "add",
            "retry-policy-v1",
            "replaces",
            "retry-policy-v2",
            "-p",
            "acme",
        ],
    );
    ok(root, &["doc", "delete", "retry-policy-v2", "-p", "acme"]);
    let hits = json(
        root,
        &["search", "retry", "-p", "acme", "--as-of", "2999-01-01"],
    );

    assert_eq!(back.status.code(), Some(4));
    assert_eq!(hits[0]["slug"], "retry-policy-v1", "{hits}");
}

#[test]
fn a_decision_is_replaced_only_by_superseding_it() {
    let directory = workspace();
    let root = directory.path();
    for title in ["Use A", "Use B"] {
        ok(
            root,
            &["decision", "propose", title, "--context", "x", "-p", "acme"],
        );
    }

    let replaces = run(
        root,
        &["link", "add", "ADR-2", "replaces", "ADR-1", "-p", "acme"],
    );
    ok(
        root,
        &["link", "add", "ADR-2", "challenges", "ADR-1", "-p", "acme"],
    );

    assert_eq!(replaces.status.code(), Some(4));
    let reason = String::from_utf8_lossy(&replaces.stderr).into_owned();
    assert!(reason.contains("decision supersede"), "{reason}");
    let links = json(root, &["link", "list", "ADR-1", "-p", "acme"]);
    assert_eq!(links.as_array().unwrap().len(), 1, "{links}");
}
