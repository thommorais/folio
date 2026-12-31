use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use folio_verify::identity::{differences, files, programs, tools};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    for name in ["a.txt", "b.txt", "with space.txt"] {
        fs::write(dir.path().join(name), "one").unwrap();
    }
    fs::write(dir.path().join(".gitignore"), "ignored\n").unwrap();
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "first"]);
    dir
}

#[test]
fn a_commit_of_the_same_files_does_not_change_them() {
    let dir = repo();
    let at = dir.path();
    fs::write(at.join("a.txt"), "two").unwrap();
    fs::write(at.join("new.txt"), "new").unwrap();
    fs::remove_file(at.join("b.txt")).unwrap();
    let before = files(at).unwrap();

    git(at, &["add", "-A"]);
    git(at, &["commit", "-qm", "second"]);
    let after = files(at).unwrap();

    assert_ne!(before.head, after.head);
    assert_eq!(before.tree, after.tree);
    assert_eq!(before.changed.len(), 3);
    assert!(after.changed.is_empty());
    assert!(differences(at, &before, &after).unwrap().is_empty());
}

#[test]
fn every_kind_of_change_is_named() {
    let dir = repo();
    let at = dir.path();
    fs::write(at.join("b.txt"), "edited before").unwrap();
    fs::write(at.join("loose.txt"), "loose").unwrap();
    let before = files(at).unwrap();

    fs::write(at.join("a.txt"), "two").unwrap();
    git(at, &["commit", "-qm", "a", "a.txt"]);
    git(at, &["checkout", "-q", "b.txt"]);
    fs::remove_file(at.join("loose.txt")).unwrap();
    fs::set_permissions(at.join("with space.txt"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(at.join("ignored"), "x").unwrap();
    let after = files(at).unwrap();

    assert_eq!(
        differences(at, &before, &after).unwrap(),
        ["a.txt", "b.txt", "loose.txt", "with space.txt"]
    );
}

#[test]
fn reading_the_files_leaves_the_repository_alone() {
    let dir = repo();
    let at = dir.path();
    fs::write(at.join("new.txt"), "new").unwrap();
    let state = || {
        (
            git(at, &["status", "--porcelain"]),
            git(at, &["count-objects"]),
            fs::read(at.join(".git/index")).unwrap(),
        )
    };
    let before = state();

    files(at).unwrap();

    assert_eq!(state(), before);
}

#[test]
fn a_repository_without_a_commit_and_a_folder_in_it_work() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    let folder = dir.path().join("pkg");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("x"), "x").unwrap();
    let before = files(&folder).unwrap();
    fs::write(dir.path().join("y"), "y").unwrap();
    let after = files(&folder).unwrap();

    assert_eq!(differences(&folder, &before, &after).unwrap(), ["y"]);
}

#[test]
fn a_folder_without_git_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(files(dir.path()).is_err());
}

#[test]
fn the_tools_of_the_checks_have_a_version() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("Cargo.toml"), "").unwrap();
    let argv = |program: &str| vec![program.to_string()];
    let (make, script) = (argv("/usr/bin/make"), argv("./check.sh"));

    let found = programs([(dir.path(), &make[..]), (dir.path(), &script[..])]);

    assert_eq!(found, ["cargo", "make", "rustc"]);
    let versions = tools(dir.path(), &["make".into(), "folio-no-such-tool".into()]);
    assert!(versions["make"].contains("Make"), "{versions:?}");
    assert_eq!(versions["folio-no-such-tool"], "not available");
}
