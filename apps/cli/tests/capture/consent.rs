use std::process::Command;

use crate::support::{
    folio, hook, prompt, repository, set_policy, show, stderr, transcript, workspace, write_lines,
};

#[test]
fn import_prints_the_consent_notice_once_and_stores_it() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    let source = source.canonicalize().unwrap();
    let source = source.to_str().unwrap();

    let first = stderr(&folio(&root, &["capture", "import", source]));
    assert!(first.contains(&format!("reads: {source}")), "{first}");
    assert!(first.contains("stays on this machine"), "{first}");
    assert!(first.contains("committed to Git"), "{first}");
    let stored = std::fs::read_to_string(root.join(".folio/capture.toml")).unwrap();
    assert!(stored.contains(source), "{stored}");

    let second = stderr(&folio(&root, &["capture", "import", source]));
    assert!(!second.contains("reads:"), "{second}");
}

#[test]
fn a_new_directory_prints_the_notice_again_and_a_dry_run_stores_nothing() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let one = directory.path().join("one");
    let two = directory.path().join("two");
    transcript(&one, "abc");
    let file = transcript(&two, "def");

    let dry = folio(
        &root,
        &["capture", "import", "--dry-run", one.to_str().unwrap()],
    );
    assert!(stderr(&dry).contains("reads:"));
    assert!(!root.join(".folio/capture.toml").exists());

    folio(&root, &["capture", "import", one.to_str().unwrap()]);
    let watched = folio(
        &root,
        &["capture", "watch", "--once", file.to_str().unwrap()],
    );
    let two = two.canonicalize().unwrap();
    assert!(stderr(&watched).contains(&format!("reads: {}", two.display())));
}

#[test]
fn the_notice_names_what_is_committed_and_returns_for_thinking() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    let source = source.to_str().unwrap();

    let first = stderr(&folio(&root, &["capture", "import", source]));
    for part in ["edited file contents", "working directory", "git status"] {
        assert!(first.contains(part), "{part}: {first}");
    }
    assert!(!first.contains("thinking"), "{first}");

    let thinking = stderr(&folio(
        &root,
        &["capture", "import", "--with-thinking", source],
    ));
    assert!(thinking.contains("thinking"), "{thinking}");
}

#[test]
fn the_notice_of_a_metadata_project_names_no_content() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    transcript(&source, "abc");
    set_policy(&root, "metadata");

    let notice = stderr(&folio(
        &root,
        &["capture", "import", source.to_str().unwrap()],
    ));

    assert!(notice.contains("reads:"), "{notice}");
    assert!(!notice.contains("prompts"), "{notice}");
}

#[test]
fn a_running_watcher_prints_the_notice_before_it_captures_more() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let repo = repository(directory.path());
    let file = directory.path().join("abc.jsonl");
    let mut lines = vec![prompt("u1", &repo, "First")];
    write_lines(&file, &lines);
    set_policy(&root, "metadata");
    let log = directory.path().join("watch.log");
    let mut watcher = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(&root)
        .args(["capture", "watch", "--interval", "1"])
        .arg(&file)
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .stdout(std::process::Stdio::null())
        .stderr(std::fs::File::create(&log).unwrap())
        .spawn()
        .unwrap();
    let logged = |text: &str| {
        (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            std::fs::read_to_string(&log).unwrap().contains(text)
        })
    };
    let metadata = logged("session ids, working directory");
    set_policy(&root, "full");
    lines.push(prompt("u2", &repo, "Second"));
    write_lines(&file, &lines);
    let full = logged("session titles, prompts");
    watcher.kill().unwrap();
    watcher.wait().unwrap();

    assert!(metadata);
    assert!(full);
}

#[test]
fn a_hook_shows_the_capture_notice_once() {
    for event in ["stop", "post-tool"] {
        let directory = workspace();
        let root = directory.path().join("workspace");
        let file = transcript(&directory.path().join("claude"), "abc");

        let first: serde_json::Value = serde_json::from_str(&hook(&root, event, &file)).unwrap();
        assert!(
            first["systemMessage"]
                .as_str()
                .unwrap()
                .contains("folio capture reads:")
        );
        assert!(!show(&root)["events"].as_array().unwrap().is_empty());
        assert_eq!(hook(&root, event, &file), "");
    }
}

#[test]
fn pre_compact_captures_nothing_until_the_notice_was_shown() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let file = transcript(&directory.path().join("claude"), "abc");

    assert_eq!(hook(&root, "pre-compact", &file), "");
    assert!(!root.join("projects/acme-web/sessions").exists());
    assert!(!root.join(".folio/capture.toml").exists());

    hook(&root, "stop", &file);
    let before = show(&root)["events"].as_array().unwrap().len();
    let mut text = std::fs::read_to_string(&file).unwrap();
    text.push_str(&format!("{}\n", prompt("u2", &root, "More")));
    std::fs::write(&file, text).unwrap();
    hook(&root, "pre-compact", &file);
    assert!(show(&root)["events"].as_array().unwrap().len() > before);
}

#[test]
fn consent_for_a_directory_covers_the_directories_below_it() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let parent = directory.path().join("claude");
    let file = transcript(&parent.join("project"), "abc");
    folio(&root, &["capture", "import", parent.to_str().unwrap()]);

    assert_eq!(hook(&root, "stop", &file), "");
}
