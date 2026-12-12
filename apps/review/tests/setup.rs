use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use folio_review::setup::{register, settings_path_from, write};

#[test]
fn write_replaces_the_plugin_folder() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("plugin");
    fs::create_dir_all(dest.join("old")).unwrap();
    let files: &[(&str, &[u8])] = &[
        (".claude-plugin/plugin.json", br#"{"name":"folio-review"}"#),
        ("hooks/reminder.sh", b"#!/bin/sh\n"),
    ];

    write(files, &dest).unwrap();

    assert!(!dest.join("old").exists());
    let mode = fs::metadata(dest.join("hooks/reminder.sh"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
    let mode = fs::metadata(dest.join(".claude-plugin/plugin.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o644);
}

fn settings(dir: &Path, body: &str) -> PathBuf {
    let path = dir.join("settings.json");
    if !body.is_empty() {
        fs::write(&path, body).unwrap();
    }
    path
}

#[test]
fn register_adds_the_plugin_dir_and_keeps_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let path = settings(
        dir.path(),
        "{\n  \"theme\": \"dark\",\n  \"permissions\": {\"allow\": [\"Bash(ls)\"]}\n}\n",
    );

    assert!(register(&path, "/p/plugin").unwrap());

    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "{\n  \"theme\": \"dark\",\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\"\n    ]\n  },\n  \"env\": {\n    \"CLAUDE_CODE_PLUGIN_DIRS\": \"/p/plugin\"\n  }\n}\n"
    );
}

#[test]
fn register_appends_to_existing_plugin_dirs() {
    let dir = tempfile::tempdir().unwrap();
    let path = settings(
        dir.path(),
        r#"{"env":{"CLAUDE_CODE_PLUGIN_DIRS":"/other","FOO":"1"},"z":{},"a":[]}"#,
    );

    register(&path, "/p/plugin").unwrap();

    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "{\n  \"env\": {\n    \"CLAUDE_CODE_PLUGIN_DIRS\": \"/other:/p/plugin\",\n    \"FOO\": \"1\"\n  },\n  \"z\": {},\n  \"a\": []\n}\n"
    );
}

#[test]
fn register_twice_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let body = r#"{"env":{"CLAUDE_CODE_PLUGIN_DIRS":"/p/plugin"}}"#;
    let path = settings(dir.path(), body);

    assert!(!register(&path, "/p/plugin").unwrap());
    assert_eq!(fs::read_to_string(&path).unwrap(), body);
}

#[test]
fn register_creates_missing_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config").join("settings.json");

    register(&path, "/p/plugin").unwrap();

    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "{\n  \"env\": {\n    \"CLAUDE_CODE_PLUGIN_DIRS\": \"/p/plugin\"\n  }\n}\n"
    );
}

#[test]
fn register_refuses_settings_it_cannot_read() {
    for body in [
        "{ theme: dark",
        r#"{"env":"x"}"#,
        r#"{"env":{"CLAUDE_CODE_PLUGIN_DIRS":1}}"#,
        "[]",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = settings(dir.path(), body);

        assert!(register(&path, "/p/plugin").is_err(), "{body}");
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
    }
}

#[test]
fn the_settings_path_follows_claude_config_dir() {
    let home = Path::new("/home/t");

    assert_eq!(
        settings_path_from(Some("/cfg".into()), home),
        PathBuf::from("/cfg/settings.json")
    );
    assert_eq!(
        settings_path_from(Some(String::new()), home),
        PathBuf::from("/home/t/.claude/settings.json")
    );
    assert_eq!(
        settings_path_from(None, home),
        PathBuf::from("/home/t/.claude/settings.json")
    );
}
