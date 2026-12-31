use std::fs;
use std::path::Path;
use std::process::Command;

use folio_verify::detect::{
    Stack, changed_files, changed_since, merge_base, repo_key, repo_path, stacks,
};

fn write(dir: &Path, name: &str, content: &str) {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

type Files<'a> = &'a [(&'a str, &'a str)];

#[test]
fn stacks_come_from_marker_files() {
    let cases: &[(Files, &[Stack])] = &[
        (&[("go.mod", "module x")], &[Stack::Go]),
        (&[("package.json", r#"{"name":"x"}"#)], &[Stack::Node]),
        (
            &[
                ("package.json", r#"{"devDependencies":{"typescript":"5"}}"#),
                ("tsconfig.json", "{}"),
            ],
            &[Stack::Node, Stack::TypeScript],
        ),
        (
            &[
                ("package.json", r#"{"dependencies":{"react":"19"}}"#),
                ("tsconfig.json", "{}"),
            ],
            &[Stack::Node, Stack::TypeScript, Stack::React],
        ),
        (
            &[
                ("Gemfile", "gem 'rails'"),
                ("bin/rails", "#!/usr/bin/env ruby"),
            ],
            &[Stack::Ruby, Stack::Rails],
        ),
        (&[("Gemfile", "gem 'rack'")], &[Stack::Ruby]),
        (&[("README.md", "hi")], &[]),
    ];
    for (files, want) in cases {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in *files {
            write(dir.path(), name, content);
        }
        assert_eq!(stacks(dir.path()), want.to_vec(), "{files:?}");
    }
}

#[test]
fn stacks_serialize_as_lowercase_names() {
    assert_eq!(
        serde_json::to_string(&[Stack::Go, Stack::TypeScript]).unwrap(),
        r#"["go","typescript"]"#
    );
}

#[test]
fn changed_files_include_edits_and_new_files_under_the_repo_path() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    git(root, &["init", "-q"]);
    write(root, "app/main.go", "package main");
    write(root, "app/keep.go", "package main");
    write(root, "other/x.go", "package x");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "init"]);
    write(root, "app/main.go", "package main // edited");
    write(root, "app/new.go", "package main");
    write(root, "other/x.go", "package x // edited");

    let mut changed = changed_files(&root.join("app")).unwrap();

    changed.sort();
    assert_eq!(changed, vec!["main.go", "new.go"]);
}

#[test]
fn changed_files_before_the_first_commit_list_the_index() {
    let root = tempfile::tempdir().unwrap();
    git(root.path(), &["init", "-q"]);
    write(root.path(), "a.go", "package a");
    git(root.path(), &["add", "a.go"]);
    write(root.path(), "b.go", "package a");

    let mut changed = changed_files(root.path()).unwrap();

    changed.sort();
    assert_eq!(changed, vec!["a.go", "b.go"]);
}

#[test]
fn changed_files_outside_git_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(changed_files(dir.path()).is_err());
}

#[test]
fn the_repo_key_prefers_the_origin_remote() {
    let root = tempfile::tempdir().unwrap();
    git(root.path(), &["init", "-q"]);
    assert_eq!(repo_key(root.path()), root.path().display().to_string());

    git(
        root.path(),
        &["remote", "add", "origin", "https://github.com/acme/app.git"],
    );

    assert_eq!(repo_key(root.path()), "https://github.com/acme/app.git");
}

#[test]
fn the_repo_path_is_relative_to_the_git_root() {
    let root = tempfile::tempdir().unwrap();
    git(root.path(), &["init", "-q"]);
    write(root.path(), "apps/web/package.json", "{}");

    assert_eq!(repo_path(&root.path().join("apps/web")), "apps/web");
    assert_eq!(repo_path(root.path()), "");
}

fn branched() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    git(dir, &["init", "-q", "-b", "main"]);
    write(dir, "a/old.txt", "one\ntwo\nthree\n");
    write(dir, "gone.txt", "x");
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "init"]);
    git(dir, &["branch", "topic"]);
    write(dir, "main-only.txt", "x");
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "main moves"]);
    git(dir, &["switch", "-q", "topic"]);
    root
}

#[test]
fn changes_since_a_base_join_commits_the_index_and_the_working_tree() {
    let root = branched();
    let dir = root.path();
    fs::create_dir_all(dir.join("b")).unwrap();
    git(dir, &["mv", "a/old.txt", "b/new.txt"]);
    git(dir, &["rm", "-q", "gone.txt"]);
    write(dir, "caf\u{e9}.txt", "x");
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "topic"]);
    write(dir, "staged.txt", "x");
    git(dir, &["add", "staged.txt"]);
    write(dir, "b/new.txt", "edited");
    write(dir, "untracked.txt", "x");

    let base = merge_base(dir, "main").unwrap();
    let mut changed = changed_since(dir, &base).unwrap();

    changed.sort();
    assert_eq!(
        changed,
        [
            "a/old.txt",
            "b/new.txt",
            "caf\u{e9}.txt",
            "gone.txt",
            "staged.txt",
            "untracked.txt"
        ]
    );
}

#[test]
fn a_rename_in_the_working_tree_lists_both_paths() {
    let root = branched();
    let dir = root.path();
    fs::create_dir_all(dir.join("b")).unwrap();
    git(dir, &["mv", "a/old.txt", "b/new.txt"]);

    let mut changed = changed_files(dir).unwrap();

    changed.sort();
    assert_eq!(changed, ["a/old.txt", "b/new.txt"]);
}

#[test]
fn a_base_that_cannot_be_used_is_an_error() {
    let root = branched();
    let dir = root.path();
    git(dir, &["switch", "-q", "--orphan", "alone"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "alone"]);
    for (reference, want) in [
        ("missing", "\"missing\" is not a commit in this repository"),
        ("-x", "\"-x\" is not a commit in this repository"),
        ("main..HEAD", "give one reference, not a range"),
        ("main", "\"main\" and HEAD have no common commit"),
    ] {
        let err = merge_base(dir, reference).unwrap_err().to_string();
        assert!(err.contains(want), "{reference}: {err}");
        assert!(!err.contains("shallow"), "{reference}: {err}");
    }
}

#[test]
fn a_shallow_clone_says_how_to_get_the_base() {
    let root = branched();
    git(
        root.path(),
        &["commit", "-q", "--allow-empty", "-m", "second"],
    );
    let clone = tempfile::tempdir().unwrap();
    let url = format!("file://{}", root.path().display());
    git(clone.path(), &["clone", "-q", "--depth", "1", &url, "."]);

    let err = merge_base(clone.path(), "origin/main")
        .unwrap_err()
        .to_string();

    assert!(err.contains("git fetch --unshallow"), "{err}");
}
