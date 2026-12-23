use std::process::Command;

use folio_adapter_git::GitSync;
use folio_application::ports::SyncPort;

#[test]
fn initializes_status_and_commits() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let git = GitSync::new(root);
    let report = git.init().unwrap();
    assert!(report.message.contains("initialized"));
    let status = git.status().unwrap();
    assert!(status.is_repo);
    assert!(status.dirty);

    for (key, value) in [
        ("user.name", "Folio Test"),
        ("user.email", "folio@example.com"),
    ] {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["config", key, value])
            .output()
            .unwrap();
        assert!(output.status.success());
    }

    let report = git.commit("initial").unwrap();
    assert!(report.message.contains("committed"));
    let after = git.status().unwrap();
    assert!(!after.dirty);
    assert!(after.branch.is_some());

    std::fs::write(root.join("ticket.md"), "body").unwrap();
    assert!(git.status().unwrap().dirty);
    let report = git.commit("add ticket").unwrap();
    assert!(report.message.contains("committed"));
    assert!(!git.status().unwrap().dirty);
    let report = git.commit("again").unwrap();
    assert_eq!(report.message, "nothing to commit");
}

#[test]
fn auto_commits_and_pushes_with_upstream() {
    let workspace = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();
    let root = workspace.path();
    let git = GitSync::new(root);
    git.init().unwrap();
    for (key, value) in [
        ("user.name", "Folio Test"),
        ("user.email", "folio@example.com"),
    ] {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["config", key, value])
            .output()
            .unwrap();
        assert!(output.status.success());
    }
    std::fs::write(root.join("ticket.md"), "body").unwrap();
    let report = git.auto("initial").unwrap();
    assert!(report.message.contains("no upstream"));

    let bare = remote.path().join("remote.git");
    let output = Command::new("git")
        .args(["init", "--bare"])
        .arg(&bare)
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["remote", "add", "origin"])
        .arg(&bare)
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["push", "-u", "origin", "HEAD"])
        .output()
        .unwrap();
    assert!(output.status.success());

    std::fs::write(root.join("ticket.md"), "changed").unwrap();
    let report = git.auto("second").unwrap();
    assert!(report.message.contains("committed"));
    assert!(report.message.contains("pushed"));
    let status = git.status().unwrap();
    assert!(!status.dirty);
    assert_eq!(status.ahead, 0);
    assert_eq!(status.behind, 0);
}

#[test]
fn the_user_is_the_git_email_of_the_workspace() {
    let directory = tempfile::tempdir().unwrap();
    let git = GitSync::new(directory.path());
    git.init().unwrap();
    let output = Command::new("git")
        .arg("-C")
        .arg(directory.path())
        .args(["config", "user.email", "ana@example.com"])
        .output()
        .unwrap();
    assert!(output.status.success());

    assert_eq!(git.user(), "ana@example.com");
}
