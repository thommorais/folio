use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use folio_review::snapshot::{
    self, DEFAULT_EXCLUDE, File, Rename, Snapshot, SnapshotError, capture, copy, merge_base,
};
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn write(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn repo() -> (TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    write(root, "a.go", "package a\n");
    write(root, "old.go", "package a\n\nfunc Old() {}\n");
    write(root, "gone.go", "package a\n\nfunc Gone() {}\n");
    write(root, "certs/server.pem", "v1\n");
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);
    (dir, base)
}

fn snap(dir: &Path, base: &str) -> Snapshot {
    capture(dir, base, DEFAULT_EXCLUDE).unwrap()
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn copy_dest() -> (TempDir, PathBuf) {
    let parent = tempfile::tempdir().unwrap();
    let dest = parent.path().join("copy");
    (parent, dest)
}

#[test]
fn the_id_matches_the_go_encoding() {
    let full = Snapshot {
        base: "b1".into(),
        head: "h<&>".into(),
        diff_hash: "sha256:x".into(),
        untracked: vec![File {
            path: "a\u{2028}b.go".into(),
            hash: "sha256:y".into(),
        }],
        renames: vec![Rename {
            from: "o\"ld".into(),
            to: "n\\ew".into(),
        }],
        deletions: strings(&["gone\t.go"]),
        excluded: strings(&[".env"]),
    };
    let minimal = Snapshot {
        base: "b".into(),
        head: "h".into(),
        diff_hash: "d".into(),
        ..Snapshot::default()
    };

    assert_eq!(full.id(), "snap_a95a03d124d2447b");
    assert_eq!(minimal.id(), "snap_b3b4e9a4e651ce81");
}

#[test]
fn capture_leaves_status_stash_and_index_unchanged() {
    let (dir, base) = repo();
    let root = dir.path();
    write(root, "a.go", "package a\n\nfunc A() {}\n");
    git(root, &["add", "a.go"]);
    write(root, "a.go", "package a\n\nfunc A() { _ = 1 }\n");
    write(root, "new.go", "package a\n");
    let status = git(root, &["status", "--porcelain"]);
    let stash = git(root, &["stash", "list"]);
    let index = fs::read(root.join(".git/index")).unwrap();

    snap(root, &base);

    assert_eq!(git(root, &["status", "--porcelain"]), status);
    assert_eq!(git(root, &["stash", "list"]), stash);
    assert_eq!(fs::read(root.join(".git/index")).unwrap(), index);
}

#[test]
fn capture_records_commits_renames_deletions_and_untracked_files() {
    let (dir, base) = repo();
    let root = dir.path();
    write(root, "b.go", "package a\n");
    git(root, &["add", "b.go"]);
    git(root, &["commit", "-q", "-m", "head"]);
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["mv", "old.go", "renamed.go"]);
    git(root, &["rm", "-q", "gone.go"]);
    write(root, "new.go", "package a\n");

    let s = snap(root, "main~1");

    assert_eq!(s.base, base);
    assert_eq!(s.head, head);
    assert_eq!(
        s.renames,
        vec![Rename {
            from: "old.go".into(),
            to: "renamed.go".into()
        }]
    );
    assert_eq!(s.deletions, strings(&["gone.go"]));
    assert_eq!(s.untracked.len(), 1);
    assert_eq!(s.untracked[0].path, "new.go");
    assert!(s.untracked[0].hash.starts_with("sha256:"));
    assert!(s.diff_hash.starts_with("sha256:"));
    assert!(s.id().starts_with("snap_"));
}

#[test]
fn a_tracked_change_after_capture_changes_the_id() {
    let (dir, base) = repo();
    write(dir.path(), "a.go", "package a\n\nfunc A() {}\n");
    let before = snap(dir.path(), &base);

    write(dir.path(), "a.go", "package a\n\nfunc A() { _ = 2 }\n");

    assert_ne!(snap(dir.path(), &base).id(), before.id());
}

#[test]
fn a_commit_after_capture_changes_the_id() {
    let (dir, base) = repo();
    write(dir.path(), "a.go", "package a\n\nfunc A() {}\n");
    let before = snap(dir.path(), &base);

    git(dir.path(), &["commit", "-q", "-am", "next"]);

    assert_ne!(snap(dir.path(), &base).id(), before.id());
}

#[test]
fn an_untracked_change_after_capture_changes_the_id() {
    let (dir, base) = repo();
    write(dir.path(), "new.go", "package a\n");
    let before = snap(dir.path(), &base);

    write(dir.path(), "new.go", "package a\n\nvar X = 1\n");

    assert_ne!(snap(dir.path(), &base).id(), before.id());
}

#[test]
fn the_same_state_gives_the_same_id() {
    let (dir, base) = repo();
    write(dir.path(), "a.go", "package a\n\nfunc A() {}\n");
    write(dir.path(), "new.go", "package a\n");

    assert_eq!(snap(dir.path(), &base).id(), snap(dir.path(), &base).id());
}

#[test]
fn secret_files_are_excluded_listed_and_left_out_of_the_id() {
    let (dir, base) = repo();
    write(dir.path(), ".env", "TOKEN=one\n");
    write(dir.path(), "certs/server.pem", "v2\n");
    let before = snap(dir.path(), &base);

    assert_eq!(before.excluded, strings(&[".env", "certs/server.pem"]));
    assert!(before.untracked.is_empty());

    write(dir.path(), ".env", "TOKEN=two\n");
    write(dir.path(), "certs/server.pem", "v3\n");
    assert_eq!(snap(dir.path(), &base).id(), before.id());
}

#[test]
fn capture_refuses_an_unknown_base() {
    let (dir, _) = repo();

    let err = capture(dir.path(), "no-such-ref", DEFAULT_EXCLUDE).unwrap_err();

    assert!(err.to_string().contains("no-such-ref"), "{err}");
}

#[test]
fn diff_gives_the_tracked_change_the_snapshot_hashes_without_secrets() {
    let (dir, base) = repo();
    write(dir.path(), "a.go", "package a\n\nfunc A() {}\n");
    write(dir.path(), "certs/server.pem", "v2\n");

    let diff = snapshot::diff(dir.path(), &base, DEFAULT_EXCLUDE).unwrap();

    let text = String::from_utf8(diff.clone()).unwrap();
    assert!(text.contains("+func A() {}"), "{text}");
    assert!(!text.contains("server.pem"), "{text}");
    assert_eq!(snapshot::hash(&diff), snap(dir.path(), &base).diff_hash);
}

fn exists(dir: &Path, name: &str) -> bool {
    dir.join(name).symlink_metadata().is_ok()
}

fn content(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap()
}

#[test]
fn copy_holds_the_snapshot_state() {
    let (dir, base) = repo();
    let root = dir.path();
    write(root, "a.go", "package a\n\nfunc Staged() {}\n");
    git(root, &["add", "a.go"]);
    write(root, "a.go", "package a\n\nfunc Unstaged() {}\n");
    git(root, &["mv", "old.go", "renamed.go"]);
    git(root, &["rm", "-q", "gone.go"]);
    write(root, "pkg/new.go", "package pkg\n");
    let s = snap(root, &base);
    let (_parent, dest) = copy_dest();

    copy(root, &s, &dest, DEFAULT_EXCLUDE).unwrap();

    assert_eq!(content(&dest, "a.go"), "package a\n\nfunc Unstaged() {}\n");
    assert_eq!(content(&dest, "pkg/new.go"), "package pkg\n");
    assert!(exists(&dest, "renamed.go"));
    assert!(!exists(&dest, "old.go"));
    assert!(!exists(&dest, "gone.go"));
    assert!(!exists(&dest, ".git"));
}

#[test]
fn copy_leaves_out_secret_files() {
    let (dir, base) = repo();
    write(dir.path(), ".env", "TOKEN=one\n");
    write(dir.path(), "certs/server.pem", "v2\n");
    let s = snap(dir.path(), &base);
    let (_parent, dest) = copy_dest();

    copy(dir.path(), &s, &dest, DEFAULT_EXCLUDE).unwrap();

    assert!(!exists(&dest, ".env"));
    assert!(!exists(&dest, "certs/server.pem"));
}

#[test]
fn copy_leaves_the_repo_unchanged() {
    let (dir, base) = repo();
    let root = dir.path();
    write(root, "a.go", "package a\n\nfunc A() {}\n");
    write(root, "new.go", "package a\n");
    let s = snap(root, &base);
    let status = git(root, &["status", "--porcelain"]);
    let worktrees = git(root, &["worktree", "list", "--porcelain"]);
    let index = fs::read(root.join(".git/index")).unwrap();
    let (_parent, dest) = copy_dest();

    copy(root, &s, &dest, DEFAULT_EXCLUDE).unwrap();

    assert_eq!(fs::read(root.join(".git/index")).unwrap(), index);
    assert_eq!(git(root, &["status", "--porcelain"]), status);
    assert_eq!(git(root, &["worktree", "list", "--porcelain"]), worktrees);
}

#[test]
fn copy_refuses_a_stale_snapshot_and_removes_nothing_it_did_not_make() {
    let (dir, base) = repo();
    let s = snap(dir.path(), &base);
    write(dir.path(), "a.go", "package a\n\nfunc Later() {}\n");
    let (_parent, dest) = copy_dest();

    let err = copy(dir.path(), &s, &dest, DEFAULT_EXCLUDE).unwrap_err();

    assert!(matches!(err, SnapshotError::Stale { .. }), "{err}");
    assert!(!dest.exists());
}

#[test]
fn copy_refuses_a_folder_that_is_not_empty() {
    let (dir, base) = repo();
    let s = snap(dir.path(), &base);
    let dest = tempfile::tempdir().unwrap();
    write(dest.path(), "keep.txt", "x");

    assert!(copy(dir.path(), &s, dest.path(), DEFAULT_EXCLUDE).is_err());
    assert_eq!(content(dest.path(), "keep.txt"), "x");
}

#[test]
fn a_recorded_base_is_used_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "fork"]);
    let fork = git(root, &["rev-parse", "HEAD"]);
    git(root, &["branch", "topic"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "main moves"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["switch", "-q", "topic"]);

    assert_eq!(capture(root, &tip, DEFAULT_EXCLUDE).unwrap().base, tip);
    assert_eq!(merge_base(root, "main").unwrap(), fork);
}

#[test]
fn a_shallow_clone_says_how_to_get_the_base() {
    let origin = tempfile::tempdir().unwrap();
    git(origin.path(), &["init", "-q", "-b", "main"]);
    for message in ["one", "two"] {
        git(
            origin.path(),
            &["commit", "-q", "--allow-empty", "-m", message],
        );
    }
    let first = git(origin.path(), &["rev-parse", "HEAD~1"]);
    let clone = tempfile::tempdir().unwrap();
    let url = format!("file://{}", origin.path().display());
    git(clone.path(), &["clone", "-q", "--depth", "1", &url, "."]);

    let err = merge_base(clone.path(), &first).unwrap_err().to_string();

    assert!(err.contains("git fetch --unshallow"), "{err}");
}
