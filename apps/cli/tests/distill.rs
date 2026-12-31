use std::path::Path;
use std::process::{Command, Output};

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_ROOT")
        .env_remove("FOLIO_TICKET")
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

fn workspace(candidates: &str) -> (tempfile::TempDir, String) {
    let directory = tempfile::tempdir().unwrap();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(init.status.success());
    let root = directory.path();
    ok(root, &["project", "create", "Acme"]);
    let transcript = root.join("s1.jsonl");
    std::fs::write(
        &transcript,
        r#"{"type":"user","sessionId":"s1","cwd":"/tmp","timestamp":"2026-12-01T00:00:00Z","message":{"role":"user","content":"use a queue"}}"#,
    )
    .unwrap();
    ok(
        root,
        &[
            "capture",
            "import",
            "-p",
            "acme",
            transcript.to_str().unwrap(),
        ],
    );
    let file = root.join("candidates.json");
    std::fs::write(&file, candidates).unwrap();
    let path = file.to_str().unwrap().to_string();
    (directory, path)
}

const CANDIDATES: &str = r#"[
  {"type": "decision", "title": "Use a queue", "body": "Writes go through a queue.", "attribution": "human-decision"},
  {"type": "doc", "title": "Queue limits", "body": "Five tries.", "attribution": "agent-suggestion"}
]"#;

#[test]
fn distill_previews_without_writing() {
    let (directory, file) = workspace(CANDIDATES);
    let root = directory.path();

    let preview = ok(
        root,
        &["distill", "s1", "-p", "acme", "--candidates", &file],
    );

    assert!(
        preview.contains("Use a queue") && preview.contains("--apply"),
        "{preview}"
    );
    assert!(!ok(root, &["doc", "list", "-p", "acme"]).contains("Queue limits"));
}

#[test]
fn distill_apply_writes_each_record_once_with_its_attribution() {
    let (directory, file) = workspace(CANDIDATES);
    let root = directory.path();
    let apply = [
        "distill",
        "s1",
        "-p",
        "acme",
        "--candidates",
        &file,
        "--apply",
    ];

    ok(root, &apply);
    ok(root, &apply);

    let docs: serde_json::Value =
        serde_json::from_str(&ok(root, &["doc", "list", "-p", "acme", "--json"])).unwrap();
    assert_eq!(docs.as_array().unwrap().len(), 1, "{docs}");
    assert_eq!(docs[0]["meta"]["source"], "distill");
    assert_eq!(docs[0]["meta"]["attribution"], "agent-suggestion");
    let decisions: serde_json::Value =
        serde_json::from_str(&ok(root, &["decision", "list", "-p", "acme", "--json"])).unwrap();
    assert_eq!(decisions.as_array().unwrap().len(), 1, "{decisions}");
    assert_eq!(decisions[0]["status"], "proposed");
}

#[test]
fn distill_writes_nothing_when_one_candidate_has_no_attribution() {
    let (directory, file) = workspace(
        r#"[{"type": "doc", "title": "Good", "body": "b", "attribution": "mixed"},
            {"type": "doc", "title": "Bad", "body": "b"}]"#,
    );
    let root = directory.path();

    let output = run(
        root,
        &[
            "distill",
            "s1",
            "-p",
            "acme",
            "--candidates",
            &file,
            "--apply",
        ],
    );

    assert_eq!(output.status.code(), Some(4));
    assert!(!ok(root, &["doc", "list", "-p", "acme"]).contains("Good"));
}
