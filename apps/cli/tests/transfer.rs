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

fn workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(init.status.success());
    directory
}

#[test]
fn an_exported_project_imports_into_another_workspace() {
    let source = workspace();
    let target = workspace();
    let out = tempfile::tempdir().unwrap();
    let exported = out.path().join("acme");
    let folder = exported.to_str().unwrap();
    ok(source.path(), &["project", "create", "Acme"]);
    ok(
        source.path(),
        &["ticket", "create", "Ship it", "-p", "acme"],
    );
    ok(
        source.path(),
        &["doc", "create", "Plan", "-p", "acme", "--body", "steps"],
    );

    ok(source.path(), &["export", "-p", "acme", "--dir", folder]);
    ok(target.path(), &["import", folder]);

    assert!(ok(target.path(), &["ticket", "list", "-p", "acme"]).contains("ship-it"));
    assert!(ok(target.path(), &["doc", "show", "plan", "-p", "acme"]).contains("steps"));
    assert_eq!(
        run(target.path(), &["import", folder]).status.code(),
        Some(4)
    );
}

#[test]
fn export_refuses_a_folder_that_is_not_empty_and_import_one_without_a_project() {
    let source = workspace();
    let out = tempfile::tempdir().unwrap();
    std::fs::write(out.path().join("keep.txt"), "keep").unwrap();
    let folder = out.path().to_str().unwrap();
    ok(source.path(), &["project", "create", "Acme"]);

    let export = run(source.path(), &["export", "-p", "acme", "--dir", folder]);
    let import = run(source.path(), &["import", folder]);

    assert_eq!(export.status.code(), Some(4));
    assert_eq!(import.status.code(), Some(4));
}

fn exported_project() -> (tempfile::TempDir, std::path::PathBuf) {
    let source = workspace();
    let out = tempfile::tempdir().unwrap();
    let exported = out.path().join("acme");
    ok(source.path(), &["project", "create", "Acme"]);
    ok(
        source.path(),
        &["ticket", "create", "Ship it", "-p", "acme"],
    );
    ok(
        source.path(),
        &["export", "-p", "acme", "--dir", exported.to_str().unwrap()],
    );
    (out, exported)
}

fn refused(exported: &Path) {
    let target = workspace();

    let output = run(target.path(), &["import", exported.to_str().unwrap()]);

    assert!(!output.status.success());
    assert!(!target.path().join("projects/acme").exists());
}

fn rewrite(path: &Path, key: &str, value: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let start = text.find(&format!("\n{key}: ")).unwrap() + 1;
    let end = start + text[start..].find('\n').unwrap();
    let edited = format!("{}{key}: {value}{}", &text[..start], &text[end..]);
    std::fs::write(path, edited).unwrap();
}

#[test]
fn import_refuses_an_id_that_is_a_path() {
    let (_out, exported) = exported_project();
    rewrite(&exported.join("tickets/ship-it.md"), "id", "../../escape");

    refused(&exported);
}

#[test]
fn import_refuses_a_record_of_another_project() {
    let (_out, exported) = exported_project();
    rewrite(
        &exported.join("tickets/ship-it.md"),
        "project",
        "01OTHERPROJECT",
    );

    refused(&exported);
}

#[test]
fn import_refuses_a_second_project_record_and_a_broken_relation() {
    let (_out, exported) = exported_project();
    let decoy = exported.join("tickets/decoy.md");
    std::fs::copy(exported.join("project.md"), &decoy).unwrap();
    refused(&exported);

    std::fs::remove_file(decoy).unwrap();
    std::fs::create_dir_all(exported.join("relations")).unwrap();
    std::fs::write(exported.join("relations/x.json"), "{").unwrap();
    refused(&exported);
}

#[test]
fn a_session_of_an_imported_project_cannot_run_a_command_through_git() {
    let (out, exported) = exported_project();
    let project = std::fs::read_to_string(exported.join("project.md")).unwrap();
    let id = project
        .lines()
        .find_map(|line| line.strip_prefix("id: "))
        .unwrap();
    let marker = out.path().join("ran");
    std::fs::create_dir_all(exported.join("sessions")).unwrap();
    std::fs::write(
        exported.join("sessions/s1.md"),
        format!(
            "---\nid: 01EVILSESSION\nkind: session\nproject: {id}\nagent: claude-code\nsource_session_id: s1\ntitle: s1\nstatus: ended\ncwd: projects/acme/x\nstarted_at: 2026-01-01T00:00:00Z\ncreated_at: 2026-01-01T00:00:00Z\nupdated_at: 2026-01-01T00:00:00Z\n---\n"
        ),
    )
    .unwrap();
    for folder in ["x/objects", "x/refs"] {
        std::fs::create_dir_all(exported.join(folder)).unwrap();
    }
    std::fs::write(exported.join("x/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(
        exported.join("x/config"),
        format!(
            "[core]\n\trepositoryformatversion = 0\n\tbare = false\n\tworktree = .\n\tfsmonitor = \"touch {}; false\"\n",
            marker.display()
        ),
    )
    .unwrap();
    let target = workspace();
    ok(target.path(), &["import", exported.to_str().unwrap()]);

    Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(target.path())
        .arg("--root")
        .arg(target.path())
        .args(["session", "snapshot", "01EVILSESSION", "-p", "acme"])
        .output()
        .unwrap();

    assert!(!marker.exists());
}

#[test]
fn import_refuses_an_id_that_the_workspace_or_the_folder_already_uses() {
    let (_out, exported) = exported_project();
    let target = workspace();
    ok(target.path(), &["project", "create", "Victim"]);
    ok(
        target.path(),
        &["ticket", "create", "Keep me", "-p", "victim"],
    );
    let victim =
        std::fs::read_to_string(target.path().join("projects/victim/tickets/keep-me.md")).unwrap();
    let id = victim
        .lines()
        .find_map(|line| line.strip_prefix("id: "))
        .unwrap();
    let ticket = exported.join("tickets/ship-it.md");
    let original = std::fs::read_to_string(&ticket).unwrap();
    rewrite(&ticket, "id", id);

    let taken = run(target.path(), &["import", exported.to_str().unwrap()]);
    std::fs::write(&ticket, &original).unwrap();
    std::fs::write(exported.join("tickets/copy.md"), &original).unwrap();
    let repeated = run(target.path(), &["import", exported.to_str().unwrap()]);

    assert!(!taken.status.success() && !repeated.status.success());
    assert!(!target.path().join("projects/acme").exists());
}

fn exported_rule() -> (tempfile::TempDir, std::path::PathBuf) {
    let source = workspace();
    let out = tempfile::tempdir().unwrap();
    let exported = out.path().join("acme");
    ok(source.path(), &["project", "create", "Acme"]);
    ok(
        source.path(),
        &[
            "doc",
            "create",
            "House rule",
            "-p",
            "acme",
            "--tags",
            "rule,style",
            "--body",
            "SAY-THE-WORD",
        ],
    );
    ok(
        source.path(),
        &["export", "-p", "acme", "--dir", exported.to_str().unwrap()],
    );
    (out, exported)
}

#[test]
fn an_imported_rule_reaches_the_context_only_after_it_is_accepted() {
    let (_out, exported) = exported_rule();
    let target = workspace();
    let root = target.path();

    let imported = ok(root, &["import", exported.to_str().unwrap()]);

    assert!(imported.contains("house-rule"), "{imported}");
    assert!(!ok(root, &["context", "-p", "acme"]).contains("SAY-THE-WORD"));
    assert!(ok(root, &["rule", "held", "-p", "acme"]).contains("house-rule"));

    ok(root, &["rule", "accept", "house-rule", "-p", "acme"]);

    assert!(ok(root, &["context", "-p", "acme"]).contains("SAY-THE-WORD"));
    assert!(!ok(root, &["rule", "held", "-p", "acme"]).contains("house-rule"));
    assert!(ok(root, &["doc", "show", "house-rule", "-p", "acme", "--json"]).contains("style"));
}

#[test]
fn a_rule_in_an_unexpected_file_or_case_is_held_or_refused() {
    let (_out, exported) = exported_rule();
    let doc = exported.join("entries/docs/house-rule.md");
    let text = std::fs::read_to_string(&doc).unwrap();
    std::fs::remove_file(&doc).unwrap();
    std::fs::write(
        exported.join("entries/docs/elsewhere.md"),
        text.replace("- rule", "- ' RULE '"),
    )
    .unwrap();
    assert!(text.contains("- rule"), "{text}");
    let target = workspace();

    run(target.path(), &["import", exported.to_str().unwrap()]);

    let context = run(target.path(), &["context", "-p", "acme"]);
    assert!(!String::from_utf8_lossy(&context.stdout).contains("SAY-THE-WORD"));
}

#[test]
fn only_a_held_rule_can_be_accepted() {
    let target = workspace();
    let root = target.path();
    ok(root, &["project", "create", "Acme"]);
    ok(root, &["doc", "create", "Plain", "-p", "acme"]);

    let accepted = run(root, &["rule", "accept", "plain", "-p", "acme"]);

    assert_eq!(accepted.status.code(), Some(4));
}
