use std::path::Path;
use std::process::{Command, Output};

fn folio(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(args)
        .current_dir(directory)
        .env("HOME", directory)
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("FOLIO_ROOT")
        .env_remove("FOLIO_PROJECT")
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn integrations_list_states_what_each_host_provides() {
    let directory = tempfile::tempdir().unwrap();
    let listed: serde_json::Value = serde_json::from_str(&stdout(&folio(
        directory.path(),
        &["integrations", "list", "--json"],
    )))
    .unwrap();

    let saves: Vec<(&str, &str)> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|host| {
            (
                host["id"].as_str().unwrap(),
                host["thread_save"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(saves, [("claude-code", "full"), ("codex", "import")]);
}

#[test]
fn connect_prints_a_prompt_that_leads_to_the_versioned_skill() {
    let directory = tempfile::tempdir().unwrap();

    let prompt = stdout(&folio(directory.path(), &["connect"]));
    assert!(prompt.contains("connect --skill"), "{prompt}");

    let skill = stdout(&folio(directory.path(), &["connect", "--skill"]));
    assert!(
        skill.contains(&format!("version: {}", env!("CARGO_PKG_VERSION"))),
        "{skill}"
    );
    assert!(skill.contains("--agent claude --hooks"), "{skill}");
}

#[test]
fn init_connect_sets_up_the_hosts_it_finds() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join(".codex")).unwrap();
    let root = directory.path().join("workspace");

    stdout(&folio(
        directory.path(),
        &["init", "--path", root.to_str().unwrap(), "--connect"],
    ));

    assert!(root.join("AGENTS.md").is_file());
    assert!(!root.join("CLAUDE.md").exists());
    assert!(!root.join(".claude").exists());
}

#[test]
fn init_connect_says_so_when_it_finds_no_host() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("workspace");

    let output = folio(
        directory.path(),
        &["init", "--path", root.to_str().unwrap(), "--connect"],
    );

    assert_eq!(output.status.code(), Some(4));
}

#[test]
fn the_behavior_reference_prints_the_behavior_guide() {
    let directory = tempfile::tempdir().unwrap();

    let guide = stdout(&folio(
        directory.path(),
        &["skills", "get", "--reference", "behavior"],
    ));

    assert!(guide.starts_with("# How to use folio"), "{guide}");
}
