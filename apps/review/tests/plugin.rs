use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use folio_review::plugin::FILES;
use serde_json::Value;

fn plugin_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin")
}

fn reminder(inner: &str) -> String {
    let out = Command::new("sh")
        .arg(plugin_dir().join("hooks/reminder.sh"))
        .env("FOLIO_REVIEW_INNER", inner)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn read_json(name: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(plugin_dir().join(name)).unwrap()).unwrap()
}

#[test]
fn the_reminder_gives_the_rules() {
    let out = reminder("");

    for want in [
        "Only the human runs folio-review",
        "folio-review submit",
        "--file -",
        "Do not tell the user that a review is accepted",
        "load the folio-review skill",
    ] {
        assert!(out.contains(want), "reminder does not say {want:?}:\n{out}");
    }
    assert!(out.split_whitespace().count() <= 70);
}

#[test]
fn the_reminder_stays_quiet_inside_a_review_run() {
    assert_eq!(reminder("1"), "");
}

#[test]
fn session_start_runs_the_reminder_and_pre_tool_use_runs_the_guard_on_bash() {
    let hooks = read_json("hooks/hooks.json");

    let start = hooks["hooks"]["SessionStart"].as_array().unwrap();
    assert_eq!(start.len(), 1);
    let hook = &start[0]["hooks"][0];
    assert_eq!(hook["type"], "command");
    assert!(
        hook["command"]
            .as_str()
            .unwrap()
            .contains("${CLAUDE_PLUGIN_ROOT}/hooks/reminder.sh")
    );

    let pre = hooks["hooks"]["PreToolUse"].as_array().unwrap();
    assert_eq!(pre.len(), 1);
    assert_eq!(pre[0]["matcher"], "Bash");
    let hook = &pre[0]["hooks"][0];
    assert_eq!(hook["type"], "command");
    assert!(
        hook["command"]
            .as_str()
            .unwrap()
            .contains("${CLAUDE_PLUGIN_ROOT}/hooks/guard.sh")
    );
}

#[test]
fn the_guard_allows_the_call_without_folio_review() {
    let path = tempfile::tempdir().unwrap();
    let mut child = Command::new("/bin/sh")
        .arg(plugin_dir().join("hooks/guard.sh"))
        .env_clear()
        .env("PATH", path.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let command = ["folio-review", "decide", "rv_abc", "--outcome", "accept"].join(" ");
    let event = serde_json::json!({"tool_name": "Bash", "tool_input": {"command": command}});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(event.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();

    assert!(out.status.success());
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
}

#[test]
fn the_manifest_and_the_skill_share_the_name() {
    let manifest = read_json(".claude-plugin/plugin.json");
    let name = manifest["name"].as_str().unwrap();

    assert_eq!(name, "folio-review");
    assert!(!manifest["version"].as_str().unwrap().is_empty());
    let skill = fs::read_to_string(plugin_dir().join(format!("skills/{name}/SKILL.md"))).unwrap();
    assert!(skill.starts_with("---\nname: folio-review\n"));
}

#[test]
fn the_binary_embeds_every_plugin_file() {
    let mut on_disk: Vec<String> = walkdir::WalkDir::new(plugin_dir())
        .into_iter()
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            entry
                .path()
                .strip_prefix(plugin_dir())
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    on_disk.sort();
    let mut embedded: Vec<String> = FILES.iter().map(|(name, _)| name.to_string()).collect();
    embedded.sort();

    assert_eq!(embedded, on_disk);
    for (name, content) in FILES {
        assert_eq!(
            *content,
            fs::read(plugin_dir().join(name)).unwrap().as_slice(),
            "{name}"
        );
    }
}
