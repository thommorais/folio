use std::path::Path;
use std::process::Command;

use folio_adapter_git::{GitHistory, git_output};
use folio_application::ports::{CommitHistory, FileChange};

fn git(directory: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(directory)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn reads_the_commits_and_changes_since_a_commit() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    git(root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("ação.rs"), "one\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "first"]);
    let base = git_output(root, &["rev-parse", "HEAD"]).unwrap();
    std::fs::write(root.join("ação.rs"), "two\nthree\n").unwrap();
    git(root, &["commit", "-qam", "second"]);
    let history = GitHistory::new(root);

    let commits = history.commits_since(&base);

    assert_eq!(commits.len(), 1);
    assert!(commits[0].ends_with(" second"), "{commits:?}");
    assert_eq!(
        history.changes_since(&base),
        [FileChange {
            path: "ação.rs".to_string(),
            lines: 3
        }]
    );
    assert!(history.has_commit(&base));
    assert!(history.head_contains(&base));
}

#[test]
fn a_commit_of_another_branch_is_known_but_not_in_head() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "first"]);
    git(root, &["switch", "-qc", "other"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let other = git_output(root, &["rev-parse", "HEAD"]).unwrap();
    git(root, &["switch", "-q", "main"]);
    let history = GitHistory::new(root);

    assert!(history.has_commit(&other));
    assert!(!history.head_contains(&other));
    assert!(!history.has_commit(&"0".repeat(40)));
}
