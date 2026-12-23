use std::fs;
use std::path::Path;
use std::process::Command;

use folio_verify::detect::{Stack, changed_files, repo_key, repo_path, stacks};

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
