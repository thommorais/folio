use std::process::Command;

fn run(root: &std::path::Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "command failed: {:?}\nstdout: {}\nstderr: {}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

#[test]
fn drives_a_workspace_from_the_cli() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    assert!(root.join("folio.toml").exists());

    let project = run(root, &["project", "create", "Acme Web"]);
    assert!(project.contains("acme-web"));

    let ticket = run(
        root,
        &[
            "ticket",
            "create",
            "OAuth callback rejects state",
            "--project",
            "acme-web",
            "--priority",
            "high",
            "--size",
            "3",
            "--tags",
            "frontend,bug",
        ],
    );
    assert!(ticket.contains("oauth-callback-rejects-state"));
    let history = run(
        root,
        &[
            "ticket",
            "history",
            "--project",
            "acme-web",
            "oauth-callback-rejects-state",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&history).unwrap();
    assert_eq!(value[0]["kind"], "created");

    let doc = run(
        root,
        &[
            "doc",
            "create",
            "Provider quirks",
            "--project",
            "acme-web",
            "--ticket",
            "oauth-callback-rejects-state",
            "--body",
            "Providers replay",
        ],
    );
    assert!(doc.contains("provider-quirks"));

    let handoff = run(
        root,
        &[
            "handoff",
            "write",
            "State per attempt",
            "--project",
            "acme-web",
            "--ticket",
            "oauth-callback-rejects-state",
            "--outcome",
            "succeeded",
        ],
    );
    assert!(handoff.contains("handoff"));

    let resume = run(
        root,
        &[
            "resume",
            "--project",
            "acme-web",
            "oauth-callback-rejects-state",
        ],
    );
    assert!(resume.contains("OAuth callback rejects state"));
    assert!(resume.contains("handoff (succeeded)"));
    assert!(resume.contains("Provider quirks"));
    let compact = run(
        root,
        &[
            "resume",
            "--project",
            "acme-web",
            "oauth-callback-rejects-state",
            "--compact",
        ],
    );
    assert!(compact.starts_with("ticket:"));
    assert!(compact.contains("## State"));

    let search = run(root, &["search", "replay", "--project", "acme-web"]);
    assert!(search.contains("provider-quirks"));

    let resolved = run(
        root,
        &[
            "ticket",
            "resolve",
            "--project",
            "acme-web",
            "oauth-callback-rejects-state",
            "State per attempt",
            "--detail",
            "Reasoning",
        ],
    );
    assert!(resolved.contains("done"));
    assert!(resolved.contains("State per attempt"));
}

#[test]
fn initializes_and_commits_a_git_workspace() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());

    let report = run(root, &["sync", "init"]);
    assert!(report.contains("initialized"));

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

    let report = run(root, &["sync", "commit", "-m", "initial"]);
    assert!(report.contains("committed"));
    let report = run(root, &["sync", "auto", "-m", "auto"]);
    assert!(report.contains("no upstream"));
    let status = run(root, &["sync", "status"]);
    assert!(status.contains("dirty: false"));
}

#[test]
fn emits_json_and_agent_guide() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &[
            "ticket",
            "create",
            "OAuth callback",
            "--project",
            "acme-web",
        ],
    );

    let ticket = run(
        root,
        &[
            "ticket",
            "show",
            "--project",
            "acme-web",
            "oauth-callback",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&ticket).unwrap();
    assert_eq!(value["slug"], "oauth-callback");

    let list = run(root, &["ticket", "list", "--project", "acme-web", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);

    let status = run(root, &["status", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert_eq!(value["projects"].as_array().unwrap().len(), 1);

    let guide = run(root, &["skills"]);
    assert!(guide.contains("folio CLI"));
}

#[test]
fn records_decisions() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &[
            "decision",
            "propose",
            "Use Markdown",
            "--project",
            "acme-web",
            "--context",
            "Portability",
            "--driver",
            "Git",
            "--option",
            "md=Markdown",
            "--option",
            "db=Database",
            "--chosen",
            "md",
            "--why",
            "A file is the smallest unit",
            "--created-by",
            "tester",
        ],
    );
    let list = run(
        root,
        &["decision", "list", "--project", "acme-web", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value[0]["reference"], "ADR-0001");
    assert_eq!(value[0]["status"], "proposed");
    assert_eq!(value[0]["options"][0]["key"], "md");

    run(
        root,
        &[
            "decision",
            "revise",
            "--project",
            "acme-web",
            "1",
            "Use Markdown",
            "--context",
            "Revised context",
            "--option",
            "md=Markdown",
            "--chosen",
            "md",
            "--why",
            "Portable",
        ],
    );
    let revised = run(
        root,
        &["decision", "show", "--project", "acme-web", "1", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&revised).unwrap();
    assert_eq!(value["version"], 2);
    assert_eq!(value["context"], "Revised context");

    run(root, &["decision", "accept", "--project", "acme-web", "1"]);
    let show = run(
        root,
        &["decision", "show", "--project", "acme-web", "1", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&show).unwrap();
    assert_eq!(value["status"], "accepted");

    run(
        root,
        &[
            "decision",
            "propose",
            "Use Markdown again",
            "--project",
            "acme-web",
            "--option",
            "md=Markdown",
            "--chosen",
            "md",
        ],
    );
    run(
        root,
        &[
            "decision",
            "supersede",
            "--project",
            "acme-web",
            "1",
            "--by",
            "2",
        ],
    );
    let show = run(
        root,
        &["decision", "show", "--project", "acme-web", "1", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&show).unwrap();
    assert_eq!(value["status"], "superseded");
    assert!(!value["superseded_by"].as_str().unwrap().is_empty());
}

#[test]
fn runs_an_interview() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &[
            "interview",
            "create",
            "Storage approach",
            "--project",
            "acme-web",
        ],
    );
    run(
        root,
        &[
            "interview",
            "term",
            "--project",
            "acme-web",
            "storage-approach",
            "ADR",
            "A decision record",
            "--avoid",
            "decision log",
        ],
    );
    run(
        root,
        &[
            "interview",
            "add-question",
            "--project",
            "acme-web",
            "storage-approach",
            "Where does state live?",
            "--body",
            "Pick a source of truth.",
            "--option",
            "md=Markdown",
            "--option",
            "db=Database",
        ],
    );
    run(
        root,
        &[
            "interview",
            "recommend",
            "--project",
            "acme-web",
            "storage-approach",
            "q1",
            "--option",
            "md",
            "--why",
            "Portable",
        ],
    );
    run(
        root,
        &[
            "interview",
            "answer",
            "--project",
            "acme-web",
            "storage-approach",
            "q1",
            "--option",
            "md",
        ],
    );
    let show = run(
        root,
        &[
            "interview",
            "show",
            "--project",
            "acme-web",
            "storage-approach",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&show).unwrap();
    assert_eq!(value["questions"][0]["status"], "answered");
    assert_eq!(value["questions"][0]["answer"]["option"], "md");

    run(
        root,
        &[
            "interview",
            "message",
            "--project",
            "acme-web",
            "storage-approach",
            "q1",
            "Keep the file portable.",
            "--role",
            "agent",
        ],
    );
    let decision = run(
        root,
        &[
            "decision",
            "from-interview",
            "--project",
            "acme-web",
            "storage-approach",
            "q1",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&decision).unwrap();
    assert_eq!(value["chosen"], "md");
    assert_eq!(value["question_id"], "q1");

    run(
        root,
        &[
            "interview",
            "complete",
            "--project",
            "acme-web",
            "storage-approach",
        ],
    );
    let list = run(
        root,
        &[
            "interview",
            "list",
            "--project",
            "acme-web",
            "--status",
            "completed",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);

    let history = run(
        root,
        &[
            "interview",
            "history",
            "--project",
            "acme-web",
            "storage-approach",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&history).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 7);
    assert_eq!(value[0]["actions"][0]["action"], "create");
    assert_eq!(value[1]["actions"][0]["action"], "term");
    assert_eq!(value[2]["actions"][0]["action"], "question");
    assert_eq!(value[3]["actions"][0]["action"], "recommend");
    assert_eq!(value[5]["actions"][0]["action"], "message");
    assert_eq!(value[6]["actions"][0]["action"], "complete");
}

#[test]
fn records_feedback() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &[
            "feedback",
            "create",
            "--project",
            "acme-web",
            "Shorten this paragraph.",
            "--page",
            "/",
            "--host",
            "localhost",
            "--xpath",
            "/html/body/main/p[1]",
            "--author",
            "tester",
        ],
    );
    let list = run(
        root,
        &["feedback", "list", "--project", "acme-web", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);
    let id = value[0]["id"].as_str().unwrap().to_string();
    assert_eq!(value[0]["status"], "open");

    run(
        root,
        &[
            "feedback",
            "message",
            "--project",
            "acme-web",
            &id,
            "Agreed.",
            "--author",
            "reviewer",
        ],
    );
    run(
        root,
        &[
            "feedback",
            "correction",
            "--project",
            "acme-web",
            &id,
            "Shorter intro.",
            "--author",
            "reviewer",
        ],
    );
    let showed = run(
        root,
        &["feedback", "show", "--project", "acme-web", &id, "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&showed).unwrap();
    let correction_id = value["corrections"][0]["id"].as_str().unwrap().to_string();
    run(
        root,
        &[
            "feedback",
            "correction-resolve",
            "--project",
            "acme-web",
            &id,
            &correction_id,
        ],
    );
    run(root, &["feedback", "resolve", "--project", "acme-web", &id]);
    let show = run(
        root,
        &["feedback", "show", "--project", "acme-web", &id, "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&show).unwrap();
    assert_eq!(value["status"], "resolved");
    assert_eq!(value["messages"][0]["content"], "Agreed.");
    assert_eq!(value["corrections"][0]["content"], "Shorter intro.");
}

#[test]
fn imports_a_claude_transcript() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );

    let repo = directory.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = Command::new("git")
        .args(["init"])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(git.status.success());
    let cwd = repo.to_str().unwrap();

    let transcript = directory.path().join("abc.jsonl");
    let lines = [
        serde_json::json!({
            "type": "user",
            "uuid": "u1",
            "timestamp": "2026-11-30T16:00:00Z",
            "cwd": cwd,
            "gitBranch": "feat/callback-work",
            "version": "2.1.326",
            "message": {"role": "user", "content": [{"type": "text", "text": "Build it"}]}
        }),
        serde_json::json!({
            "type": "assistant",
            "uuid": "a1",
            "parentUuid": "u1",
            "timestamp": "2026-11-30T16:00:01Z",
            "cwd": cwd,
            "gitBranch": "feat/callback-work",
            "version": "2.1.326",
            "message": {"role": "assistant", "stop_reason": "end_turn", "content": [
                {"type": "text", "text": "Done"},
                {"type": "tool_use", "id": "toolu_1", "name": "Write", "input": {"file_path": "/tmp/acme/callback.rs", "content": "fn callback() {}"}}
            ]}
        }),
        serde_json::json!({"type": "ai-title", "aiTitle": "Callback work"}),
    ];
    let text = lines
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&transcript, format!("{text}\n")).unwrap();

    let report = run(
        root,
        &[
            "capture",
            "import",
            transcript.to_str().unwrap(),
            "--project",
            "acme-web",
        ],
    );
    assert!(report.contains("imported 1 sessions"));
    let list = run(
        root,
        &["session", "list", "--project", "acme-web", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);
    assert_eq!(value[0]["title"], "Callback work");
    assert!(!value[0]["ticket_id"].as_str().unwrap().is_empty());

    let stats = run(root, &["stats", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&stats).unwrap();
    assert_eq!(value["sessions"], 1);
    let doctor = run(root, &["doctor", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&doctor).unwrap();
    assert_eq!(value["sessions"], 1);

    let show = run(
        root,
        &["session", "show", "--project", "acme-web", "abc", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&show).unwrap();
    assert!(value["events"].as_array().unwrap().len() >= 3);
    assert!(root.join(".folio/capture/raw/abc.jsonl.gz").exists());
    let blobs = root.join("projects/acme-web/sessions/abc/blobs");
    let blob = std::fs::read_dir(&blobs)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .to_string();
    assert_eq!(std::fs::read_dir(&blobs).unwrap().count(), 1);
    let content = run(
        root,
        &["session", "blob", "--project", "acme-web", "abc", &blob],
    );
    assert_eq!(content, "fn callback() {}");

    run(
        root,
        &[
            "session",
            "attach",
            "--project",
            "acme-web",
            "abc",
            "callback-work",
        ],
    );
    let report = run(
        root,
        &[
            "capture",
            "import",
            transcript.to_str().unwrap(),
            "--project",
            "acme-web",
        ],
    );
    assert!(report.contains("imported 1 sessions"));
    let list = run(
        root,
        &["session", "list", "--project", "acme-web", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);

    let watched = run(
        root,
        &[
            "capture",
            "watch",
            transcript.to_str().unwrap(),
            "--project",
            "acme-web",
            "--once",
        ],
    );
    assert!(watched.contains("watched: imported 1 sessions"));
    let watched_show = run(
        root,
        &["session", "show", "--project", "acme-web", "abc", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&watched_show).unwrap();
    assert_eq!(
        value["events"].as_array().unwrap().last().unwrap()["kind"],
        "snapshot"
    );
    run(
        root,
        &[
            "capture",
            "watch",
            transcript.to_str().unwrap(),
            "--project",
            "acme-web",
            "--once",
        ],
    );
    let watched_show = run(
        root,
        &["session", "show", "--project", "acme-web", "abc", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&watched_show).unwrap();
    let snapshots = value["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "snapshot")
        .count();
    assert_eq!(snapshots, 1);

    let summarized = run(
        root,
        &[
            "session",
            "summarize",
            "--project",
            "acme-web",
            "abc",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&summarized).unwrap();
    assert_eq!(value["kind"], "log");
    assert_eq!(value["meta"]["source"], "capture");
    assert!(value["body"].as_str().unwrap().contains("## Session"));

    run(
        root,
        &[
            "session",
            "summarize",
            "--project",
            "acme-web",
            "abc",
            "--json",
        ],
    );
    let logs = run(
        root,
        &[
            "log",
            "list",
            "--project",
            "acme-web",
            "--ticket",
            "callback-work",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&logs).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);

    let snapshot = run(
        root,
        &[
            "session",
            "snapshot",
            "--project",
            "acme-web",
            "abc",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&snapshot).unwrap();
    assert_eq!(
        value["events"].as_array().unwrap().last().unwrap()["kind"],
        "snapshot"
    );
}

#[test]
fn writes_a_note_with_provenance() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );
    let note = run(
        root,
        &[
            "note",
            "Callback validates state.",
            "--project",
            "acme-web",
            "--ticket",
            "callback-work",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&note).unwrap();
    assert_eq!(value["kind"], "log");
    assert_eq!(value["meta"]["source"], "cli");
    assert!(!value["meta"]["agent"].as_str().unwrap().is_empty());

    let page = run(
        root,
        &[
            "note",
            "Provider quirks.",
            "--project",
            "acme-web",
            "--title",
            "Provider quirks",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&page).unwrap();
    assert_eq!(value["kind"], "doc");

    let journal = run(root, &["note", "Today.", "--project", "acme-web", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&journal).unwrap();
    assert_eq!(value["kind"], "journal");
}

#[test]
fn stamps_the_model_of_the_session_on_a_write() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    let transcript = root.join("s1.jsonl");
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": "a1",
        "sessionId": "s1",
        "timestamp": "2026-11-30T16:00:01Z",
        "cwd": root,
        "message": {
            "role": "assistant",
            "model": "claude-test-1",
            "content": [{"type": "text", "text": "Done"}]
        }
    });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["capture", "hook", "stop"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let payload = serde_json::json!({"transcript_path": transcript, "cwd": root});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());

    let meta = |session: &str, model: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_folio"));
        command
            .current_dir(root)
            .arg("--root")
            .arg(root)
            .args(["note", "Today.", "--project", "acme-web", "--json"])
            .env("CLAUDECODE", "1")
            .env("CLAUDE_CODE_SESSION_ID", session)
            .env_remove("FOLIO_AGENT")
            .env_remove("FOLIO_MODEL");
        if let Some(model) = model {
            command.env("FOLIO_MODEL", model);
        }
        let output = command.output().unwrap();
        assert!(output.status.success());
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["meta"].clone()
    };
    assert_eq!(meta("s1", None)["model"], "claude-test-1");
    assert_eq!(meta("s1", Some("chosen"))["model"], "chosen");
    assert!(meta("unknown", None).get("model").is_none());

    let sessions = run(
        root,
        &["session", "list", "--project", "acme-web", "--json"],
    );
    let sessions: serde_json::Value = serde_json::from_str(&sessions).unwrap();
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );
    run(
        root,
        &[
            "session",
            "attach",
            sessions[0]["id"].as_str().unwrap(),
            "callback-work",
            "--project",
            "acme-web",
        ],
    );
    let summary = run(
        root,
        &[
            "session",
            "summarize",
            sessions[0]["id"].as_str().unwrap(),
            "--project",
            "acme-web",
            "--json",
        ],
    );
    let summary: serde_json::Value = serde_json::from_str(&summary).unwrap();
    assert_eq!(summary["meta"]["model"], "claude-test-1");
}

#[test]
fn a_note_infers_a_handoff_and_a_resolution() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let note = |args: &[&str]| {
        let mut all = vec!["note", "Done here.", "--project", "acme-web", "--json"];
        all.extend_from_slice(args);
        attempt(root, &all)
    };
    let ticket = || {
        let shown = run(
            root,
            &[
                "ticket",
                "show",
                "callback",
                "--project",
                "acme-web",
                "--json",
            ],
        );
        serde_json::from_str::<serde_json::Value>(&shown).unwrap()
    };

    let handoff = run(
        root,
        &[
            "note",
            "Next: tests.",
            "--project",
            "acme-web",
            "--ticket",
            "callback",
            "--outcome",
            "succeeded",
            "--json",
        ],
    );
    let handoff: serde_json::Value = serde_json::from_str(&handoff).unwrap();
    assert_eq!(handoff["kind"], "handoff");

    assert_eq!(note(&["--resolve"]).0, 2);
    assert_eq!(
        note(&["--resolve", "--ticket", "callback", "--title", "Page"]).0,
        2
    );
    assert_eq!(
        note(&["--resolve", "--ticket", "callback", "--outcome", "failed"]).0,
        2
    );
    assert_ne!(ticket()["status"], "done");

    assert_eq!(note(&["--resolve", "--ticket", "callback"]).0, 0);
    assert_eq!(ticket()["status"], "done");
    assert_eq!(ticket()["resolution"], "Done here.");
}

#[test]
fn installs_an_agent_block() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .args(["--agent", "both", "--hooks"])
        .output()
        .unwrap();
    assert!(init.status.success());
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).unwrap();
    assert!(settings.contains(" hook session-start"));
    assert!(settings.contains(" hook stop"));
    assert!(settings.contains(" hook pre-compact"));
    let settings: serde_json::Value = serde_json::from_str(&settings).unwrap();
    let post_tool = &settings["hooks"]["PostToolUse"][0]["hooks"][0];
    assert!(
        post_tool["command"]
            .as_str()
            .unwrap()
            .ends_with(" hook post-tool")
    );
    assert_eq!(post_tool["timeout"], 2);
    for file in ["CLAUDE.md", "AGENTS.md"] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        assert!(text.contains("folio:start"));
        assert!(text.contains("folio skills"));
    }
    let again = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .args(["--agent", "both", "--hooks"])
        .output()
        .unwrap();
    assert!(again.status.success());
    let text = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert_eq!(text.matches("folio:start").count(), 1);
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).unwrap();
    assert_eq!(settings.matches(" hook stop").count(), 1);
    assert!(!settings.contains("capture hook"));
}

#[test]
fn hook_stop_imports_a_transcript() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    let transcript = directory.path().join("hook.jsonl");
    let lines = [
        serde_json::json!({
            "type": "user",
            "uuid": "u1",
            "timestamp": "2026-11-30T16:00:00Z",
            "cwd": root,
            "gitBranch": "main",
            "message": {"role": "user", "content": [{"type": "text", "text": "Hook work"}]}
        }),
        serde_json::json!({
            "type": "assistant",
            "uuid": "a1",
            "parentUuid": "u1",
            "timestamp": "2026-11-30T16:00:01Z",
            "cwd": root,
            "gitBranch": "main",
            "message": {"role": "assistant", "content": [{"type": "text", "text": "Done"}]}
        }),
    ];
    let text = lines
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&transcript, format!("{text}\n")).unwrap();
    let payload = serde_json::json!({
        "transcript_path": transcript,
        "cwd": root,
        "hook_event_name": "Stop",
    })
    .to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["capture", "hook", "stop"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let list = run(
        root,
        &["session", "list", "--project", "acme-web", "--json"],
    );
    let value: serde_json::Value = serde_json::from_str(&list).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);
    assert_eq!(value[0]["status"], "ended");
}

#[test]
fn claims_and_releases_a_ticket() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Claimed work", "--project", "acme-web"],
    );
    run(
        root,
        &[
            "claim",
            "claimed-work",
            "--project",
            "acme-web",
            "--session",
            "session-a",
        ],
    );
    let claims = run(root, &["claims", "--project", "acme-web", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&claims).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);
    run(root, &["release", "claimed-work", "--project", "acme-web"]);
    let claims = run(root, &["claims", "--project", "acme-web", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&claims).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 0);
}

#[test]
fn hook_session_start_prints_context() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );
    let payload = serde_json::json!({"cwd": root, "hook_event_name": "SessionStart"}).to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["capture", "hook", "session-start"])
        .env("FOLIO_TICKET", "callback-work")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let value: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&output.stdout)).unwrap();
    assert!(
        value["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains("callback-work")
    );
}

#[test]
fn worklog_writes_a_compatible_run_log() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );
    let id = run(
        root,
        &[
            "worklog",
            "write",
            "verify: 2 pass",
            "--ticket",
            "callback-work",
        ],
    );
    assert_eq!(id.trim().len(), 26);
    let logs = run(
        root,
        &[
            "log",
            "list",
            "--project",
            "acme-web",
            "--ticket",
            "callback-work",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&logs).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);
}

#[test]
fn imports_review_findings_as_children() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );
    let findings = serde_json::json!([
        {
            "id": "f1",
            "state": "open",
            "severity": "high",
            "category": "bug",
            "location": "src/callback.rs:10",
            "claim": "State is not checked on retry",
            "author": "agent_a",
            "stances": {"agent_b": "confirmed"}
        },
        {
            "id": "f2",
            "state": "fixed",
            "severity": "low",
            "claim": "Old finding"
        }
    ])
    .to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args([
            "review",
            "import",
            "--project",
            "acme-web",
            "--ticket",
            "callback-work",
            "--review",
            "rv1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(findings.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let children = run(
        root,
        &[
            "ticket",
            "children",
            "--project",
            "acme-web",
            "callback-work",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&children).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 1);
    assert_eq!(value[0]["title"], "State is not checked on retry");
    assert_eq!(value[0]["priority"], "high");
}

fn attempt(root: &std::path::Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn workspace_with_ticket(root: &std::path::Path) -> String {
    run(root, &["init", "--path", root.to_str().unwrap()]);
    run(root, &["project", "create", "Acme Web"]);
    let ticket = run(
        root,
        &[
            "ticket",
            "create",
            "Callback",
            "--project",
            "acme-web",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&ticket).unwrap();
    value["id"].as_str().unwrap().to_string()
}

#[test]
fn a_missing_record_exits_three() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);

    for args in [
        &["ticket", "show", "--project", "acme-web", "nope"][..],
        &["ticket", "show", "--project", "nope", "callback"],
        &["session", "show", "--project", "acme-web", "nope"],
        &["session", "list", "--project", "nope"],
        &["worklog", "write", "x", "--ticket", "nope"],
        &[
            "worklog",
            "write",
            "x",
            "--ticket",
            "nope",
            "--project",
            "acme-web",
        ],
    ] {
        let (code, stderr) = attempt(root, args);
        assert_eq!(code, 3, "{args:?}: {stderr}");
    }
}

#[test]
fn a_rejected_input_exits_four() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);

    for args in [
        &[
            "ticket",
            "create",
            "X",
            "--project",
            "acme-web",
            "--priority",
            "urgent",
        ][..],
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "callback",
            "--archive",
            "--unarchive",
        ],
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "callback",
            "--expect-updated-at",
            "yesterday",
        ],
        &["log", "write", "x", "--project", "acme-web"],
        &[
            "worklog", "write", "x", "--ticket", "callback", "--plan", "p",
        ],
    ] {
        let (code, stderr) = attempt(root, args);
        assert_eq!(code, 4, "{args:?}: {stderr}");
    }
}

#[test]
fn a_failure_outside_the_input_exits_one() {
    let directory = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(directory.path())
        .env_remove("FOLIO_ROOT")
        .args(["project", "list"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_worklog_finds_the_ticket_by_id_without_a_project() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let id = workspace_with_ticket(root);

    run(root, &["worklog", "write", "verified", "--ticket", &id]);

    let logs = run(
        root,
        &[
            "log",
            "list",
            "--project",
            "acme-web",
            "--ticket",
            "callback",
        ],
    );
    assert!(logs.contains("verified"), "{logs}");
}

#[test]
fn plans_a_ticket_and_reads_the_frontier() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
    };

    let created = json(&[
        "ticket",
        "create",
        "Child",
        "--project",
        "acme-web",
        "--parent",
        "callback",
        "--assignee",
        "Ana",
        "--due",
        "2027-01-15",
        "--external-ref",
        "JIRA-1",
        "--wayfinder",
        "task",
    ]);
    assert_eq!(created["assignee"], "Ana");
    assert_eq!(created["due_date"], "2027-01-15T00:00:00Z");
    assert_eq!(created["external_ref"], "JIRA-1");
    assert_eq!(created["wayfinder"], "task");

    let mine = json(&[
        "ticket",
        "list",
        "--project",
        "acme-web",
        "--assignee",
        "ana",
    ]);
    assert_eq!(mine.as_array().unwrap().len(), 1);
    let taken = json(&["ticket", "frontier", "--project", "acme-web", "callback"]);
    assert!(taken.as_array().unwrap().is_empty());

    let cleared = json(&[
        "ticket",
        "update",
        "--project",
        "acme-web",
        "child",
        "--assignee",
        "",
        "--due",
        "",
        "--wayfinder",
        "",
    ]);
    assert_eq!(cleared["assignee"], "");
    assert!(cleared["due_date"].is_null() && cleared["wayfinder"].is_null());
    let free = json(&["ticket", "frontier", "--project", "acme-web", "callback"]);
    assert_eq!(free[0]["slug"], "child");

    run(
        root,
        &["ticket", "create", "Later", "--project", "acme-web"],
    );
    let later = json(&[
        "ticket",
        "update",
        "--project",
        "acme-web",
        "later",
        "--depends-on",
        "child,callback",
    ]);
    assert_eq!(later["depends_on"].as_array().unwrap().len(), 2);
    let shown = run(root, &["ticket", "show", "--project", "acme-web", "later"]);
    assert!(shown.contains("depends on:"), "{shown}");

    let (code, stderr) = attempt(
        root,
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "child",
            "--depends-on",
            "later",
        ],
    );
    assert_eq!(code, 4, "{stderr}");
    let (code, _) = attempt(
        root,
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "child",
            "--due",
            "soon",
        ],
    );
    assert_eq!(code, 4);
}

#[test]
fn creates_with_a_status_and_cancels_with_a_reason() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
    };
    let create = [
        "ticket",
        "create",
        "Rotate the keys",
        "--project",
        "acme-web",
        "--slug",
        "keys",
        "--status",
        "in_progress",
    ];

    let created = json(&create);
    assert_eq!(created["slug"], "keys");
    assert_eq!(created["status"], "in_progress");
    assert_eq!(attempt(root, &create).0, 4);

    let cancelled = json(&[
        "ticket",
        "resolve",
        "--project",
        "acme-web",
        "keys",
        "Out of scope",
        "--cancel",
    ]);
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(cancelled["resolution"], "Out of scope");
}

#[test]
fn updates_records_and_keeps_the_other_fields() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
    };
    let project = ["--project", "acme-web"];

    run(
        root,
        &[
            &["plan", "create", "Harden", "--goal", "Retry"][..],
            &["--ticket", "callback"],
            &project,
        ]
        .concat(),
    );
    let plan = json(&[
        "plan",
        "update",
        "--project",
        "acme-web",
        "harden",
        "--status",
        "active",
    ]);
    assert_eq!(plan["status"], "active");
    assert_eq!(plan["goal"], "Retry");
    let plan = json(&[
        "plan",
        "update",
        "--project",
        "acme-web",
        "harden",
        "--ticket",
        "",
    ]);
    assert!(plan["ticket_id"].is_null());

    for kind in ["doc", "journal"] {
        run(
            root,
            &[&[kind, "create", "Release", "--body", kind][..], &project].concat(),
        );
    }
    let entry = json(&[
        "journal",
        "update",
        "--project",
        "acme-web",
        "release",
        "--branch",
        "main",
        "--pr",
        "42",
    ]);
    assert_eq!(entry["kind"], "journal");
    assert_eq!(entry["body"], "journal");
    assert_eq!(entry["branch"], "main");
    assert_eq!(entry["pr"], "42");
    let entry = json(&["journal", "show", "--project", "acme-web", "release"]);
    assert_eq!(entry["kind"], "journal");
    let entry = json(&[
        "doc",
        "update",
        "--project",
        "acme-web",
        "release",
        "--body",
        "New",
    ]);
    assert_eq!(entry["kind"], "doc");
    assert_eq!(entry["body"], "New");
    let refused = [
        "doc",
        "update",
        "--project",
        "acme-web",
        "release",
        "--branch",
        "main",
    ];
    assert_eq!(attempt(root, &refused).0, 4);

    let note = json(&[
        "knowledge",
        "create",
        "Locked",
        "--symptom",
        "It stops",
        "--error",
        "is locked, wait",
        "--error",
        "busy",
    ]);
    assert_eq!(
        note["errors"],
        serde_json::json!(["is locked, wait", "busy"])
    );
    let note = json(&["knowledge", "update", "locked", "--fix", "Wait"]);
    assert_eq!(note["symptom"], "It stops");
    assert_eq!(note["fix"], "Wait");
    assert!(run(root, &["knowledge", "show", "locked"]).contains("It stops"));

    let updated = json(&[
        "project",
        "update",
        "acme-web",
        "--description",
        "Web",
        "--archive",
    ]);
    assert_eq!(updated["description"], "Web");
    assert_eq!(updated["archived"], true);

    for empty in [
        &["plan", "update", "--project", "acme-web", "harden"][..],
        &["doc", "update", "--project", "acme-web", "release"],
        &["knowledge", "update", "locked"],
        &["project", "update", "acme-web"],
    ] {
        assert_eq!(attempt(root, empty).0, 4, "{empty:?}");
    }
}

#[test]
fn deletes_records_and_moves_their_files() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let id = workspace_with_ticket(root);
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
    };
    let project = ["--project", "acme-web"];
    let folder = root.join("projects/acme-web");
    run(
        root,
        &[
            &["log", "write", "Did it", "--ticket", "callback"][..],
            &project,
        ]
        .concat(),
    );
    run(
        root,
        &[
            &["doc", "create", "Quirks", "--ticket", "callback"][..],
            &project,
        ]
        .concat(),
    );
    run(root, &["knowledge", "create", "Locked"]);

    run(
        root,
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "callback",
            "--slug",
            "oauth",
        ],
    );
    assert!(folder.join("tickets/oauth.md").exists());
    assert!(!folder.join("tickets/callback.md").exists());
    assert!(folder.join("tickets").join(&id).exists());
    run(
        root,
        &[
            "doc",
            "update",
            "--project",
            "acme-web",
            "quirks",
            "--slug",
            "provider",
        ],
    );
    assert!(folder.join("entries/docs/provider.md").exists());
    assert!(!folder.join("entries/docs/quirks.md").exists());
    run(root, &["knowledge", "update", "locked", "--slug", "lock"]);
    assert!(root.join("knowledge/lock.md").exists());
    assert!(!root.join("knowledge/locked.md").exists());

    let removal = json(&["ticket", "delete", "--project", "acme-web", "oauth"]);
    assert_eq!(removal["id"], id.as_str());
    assert!(folder.join("tickets/oauth.md").exists());
    let purged = json(&["purge", "--yes"]);
    assert_eq!(purged["tickets"], 1);
    assert_eq!(purged["detached"], 1);
    assert_eq!(purged["entries"], 1);
    assert!(!folder.join("tickets/oauth.md").exists());
    assert!(!folder.join("tickets").join(&id).exists());
    let logs = json(&[&["log", "list"][..], &project].concat());
    assert_eq!(logs, serde_json::json!([]));
    let doc = json(&["doc", "show", "--project", "acme-web", "provider"]);
    assert!(doc["ticket_id"].is_null());

    run(
        root,
        &["doc", "delete", "--project", "acme-web", "provider"],
    );
    run(root, &["knowledge", "delete", "lock"]);
    run(
        root,
        &[&["plan", "create", "Harden"][..], &project].concat(),
    );
    run(root, &["plan", "delete", "--project", "acme-web", "harden"]);
    let log = json(&[&["plan", "create", "Logged"][..], &project].concat());
    let log = json(
        &[
            &[
                "log",
                "write",
                "Step",
                "--plan",
                log["slug"].as_str().unwrap(),
            ][..],
            &project,
        ]
        .concat(),
    );
    run(
        root,
        &[
            "log",
            "delete",
            "--project",
            "acme-web",
            log["id"].as_str().unwrap(),
        ],
    );
    assert_eq!(
        attempt(
            root,
            &["ticket", "delete", "--project", "acme-web", "oauth"]
        )
        .0,
        3
    );

    let (code, message) = attempt(root, &["project", "delete", "acme-web"]);
    assert_eq!(code, 4);
    assert!(message.contains("--yes"));
    assert!(folder.exists());
    run(root, &["project", "delete", "acme-web", "--yes"]);
    assert!(folder.exists());
    run(root, &["purge", "--yes"]);
    assert!(!folder.exists());
}

#[test]
fn purging_a_deleted_ticket_detaches_its_sessions() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let id = workspace_with_ticket(root);
    let sessions = root.join("projects/acme-web/sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let project: serde_json::Value =
        serde_json::from_str(&run(root, &["project", "show", "acme-web", "--json"])).unwrap();
    let path = sessions.join("s1.md");
    std::fs::write(
        &path,
        format!(
            "---\nid: s1\nkind: session\nproject: {}\nticket: {id}\nagent: claude-code\nsource_session_id: s1\nstatus: ended\nstarted_at: 2026-12-03T12:00:00Z\ncreated_at: 2026-12-03T12:00:00Z\nupdated_at: 2026-12-03T12:00:00Z\n---\n",
            project["id"].as_str().unwrap()
        ),
    )
    .unwrap();

    run(
        root,
        &["ticket", "delete", "--project", "acme-web", "callback"],
    );
    assert!(std::fs::read_to_string(&path).unwrap().contains(&id));
    run(root, &["purge", "--yes"]);

    assert!(!std::fs::read_to_string(&path).unwrap().contains(&id));
}

#[test]
fn a_journal_entry_records_the_branch_it_was_written_on() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    run(root, &["plan", "create", "Harden", "--project", "acme-web"]);
    let checkout = tempfile::tempdir().unwrap();
    let git = |folder: &std::path::Path, args: &[&str]| {
        let status = Command::new("git")
            .current_dir(folder)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(args)
            .output()
            .unwrap()
            .status;
        assert!(status.success(), "{args:?}");
    };
    for folder in [checkout.path(), root] {
        git(folder, &["init", "--initial-branch=feat/nav"]);
        git(folder, &["commit", "--allow-empty", "-m", "start"]);
    }
    let write = |folder: &std::path::Path, args: &[&str]| -> serde_json::Value {
        let output = Command::new(env!("CARGO_BIN_EXE_folio"))
            .current_dir(folder)
            .arg("--root")
            .arg(root)
            .args([
                "journal",
                "create",
                "Shipped",
                "--project",
                "acme-web",
                "--json",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        serde_json::from_slice(&output.stdout).unwrap()
    };

    let detected = write(
        checkout.path(),
        &["--plan", "harden", "--external-ref", "JIRA-1"],
    );
    assert_eq!(detected["branch"], "feat/nav");
    assert_eq!(detected["pr"], "");
    assert_eq!(detected["external_ref"], "JIRA-1");
    assert!(detected["plan_id"].is_string());

    let given = write(checkout.path(), &["--branch", "main", "--pr", "42"]);
    assert_eq!(given["branch"], "main");
    assert_eq!(given["pr"], "42");
    assert_eq!(write(checkout.path(), &["--branch", ""])["branch"], "");
    assert_eq!(write(root, &[])["branch"], "");

    let refused = [
        "doc",
        "create",
        "Quirks",
        "--project",
        "acme-web",
        "--branch",
        "main",
    ];
    assert_eq!(attempt(root, &refused).0, 4);
}

fn pipe(root: &std::path::Path, args: &[&str], input: &str) -> (i32, String, String) {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .arg("--root")
        .arg(root)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn runs_an_interview_in_rounds_and_finishes_it() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
    };
    run(
        root,
        &[
            "interview",
            "create",
            "Storage",
            "--project",
            "acme-web",
            "--issue",
            "callback",
        ],
    );
    let patch = [
        "interview",
        "patch",
        "--project",
        "acme-web",
        "storage",
        "--json",
    ];

    let (code, out, error) = pipe(
        root,
        &patch,
        r#"{"terms":[{"term":"ADR","def":"A record"}],
            "questions":[{"id":"q1","round":1,"durable":true,"title":"Where?","options":[{"k":"a","text":"Files"},{"k":"b","text":"Database"}],"rec":{"option":"a","why":"Portable"}}]}"#,
    );
    assert_eq!(code, 0, "{error}");
    let interview: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(interview["questions"][0]["recommendation"]["option"], "a");
    assert_eq!(interview["terms"][0]["definition"], "A record");
    assert_eq!(interview["questions"][0]["durable"], true);

    for refused in [
        r#"{"questions":[{"id":"q1","answer":{"kind":"option","option":"a"}}]}"#,
        r#"{"questions":[{"id":"q1","status":"answered"}]}"#,
        r#"{"questions":[{"id":"q1","thread":[{"who":"user","text":"Yes"}]}]}"#,
        "{}",
        "not json",
        "",
    ] {
        assert_eq!(pipe(root, &patch, refused).0, 4, "{refused}");
    }

    run(
        root,
        &[
            "interview",
            "answer",
            "--project",
            "acme-web",
            "storage",
            "q1",
            "--option",
            "b",
        ],
    );
    let pending = json(&["interview", "pending", "--project", "acme-web", "storage"]);
    assert_eq!(pending["handled"], 0);
    assert_eq!(pending["events"][0]["actions"][0]["option"], "b");
    let seq = pending["events"][0]["seq"].as_u64().unwrap();
    assert!(
        run(
            root,
            &["interview", "pending", "--project", "acme-web", "storage"]
        )
        .contains(&format!("\"handled\":{seq}"))
    );
    let (code, out, _) = pipe(
        root,
        &patch,
        &format!(
            r#"{{"questions":[{{"id":"q1","thread":[{{"who":"agent","text":"Noted"}}]}}],"agent":{{"handled":{seq}}}}}"#
        ),
    );
    assert_eq!(code, 0);
    let interview: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(interview["handled"], seq);
    let pending = json(&["interview", "pending", "--project", "acme-web", "storage"]);
    assert_eq!(pending["events"], serde_json::json!([]));

    let (code, out, error) = pipe(
        root,
        &[
            "interview",
            "finish",
            "--project",
            "acme-web",
            "storage",
            "A database.",
            "--doc",
            "-",
            "--json",
        ],
        "# Storage\n",
    );
    assert_eq!(code, 0, "{error}");
    let finished: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(finished["interview"]["status"], "completed");
    assert_eq!(finished["resolved"], false);
    assert_eq!(finished["ticket"]["status"], "open");
    let doc = json(&[
        "doc",
        "show",
        "--project",
        "acme-web",
        finished["doc"].as_str().unwrap(),
    ]);
    assert_eq!(doc["body"], "A database.\n\n# Storage");
    assert_eq!(finished["decisions"][0]["status"], "proposed");
    assert_eq!(pipe(root, &patch, r#"{"agent":{"handled":2}}"#).0, 4);
}

#[test]
fn shows_the_history_of_a_decision_and_exports_it() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
    };
    let propose = |title: &str| {
        run(
            root,
            &[
                "decision",
                "propose",
                title,
                "--project",
                "acme-web",
                "--context",
                "Why now",
                "--driver",
                "Git",
                "--option",
                "a=Tree",
                "--option",
                "b=Graph",
                "--chosen",
                "b",
                "--why",
                "It fits.",
                "--positive",
                "Simple",
                "--link",
                "https://example.com",
            ],
        );
    };
    propose("Draft");
    run(
        root,
        &[
            "decision",
            "revise",
            "--project",
            "acme-web",
            "1",
            "Tree | graph",
            "--option",
            "a=Tree",
            "--chosen",
            "a",
        ],
    );
    propose("Graph after all");
    for args in [
        &["decision", "accept", "--project", "acme-web", "1"][..],
        &["decision", "accept", "--project", "acme-web", "2"],
        &[
            "decision",
            "supersede",
            "--project",
            "acme-web",
            "1",
            "--by",
            "2",
        ],
    ] {
        run(root, args);
    }

    let history = json(&["decision", "history", "--project", "acme-web", "1"]);
    let titles: Vec<_> = history
        .as_array()
        .unwrap()
        .iter()
        .map(|version| {
            (
                version["version"].as_u64().unwrap(),
                version["title"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(titles, [(1, "Draft"), (2, "Tree | graph")]);
    assert_eq!(
        attempt(root, &["decision", "history", "--project", "acme-web", "9"]).0,
        3
    );

    let target = root.join("export/adr");
    let export = [
        "decision",
        "export",
        "--project",
        "acme-web",
        "--dir",
        target.to_str().unwrap(),
    ];
    run(root, &export);
    run(root, &export);
    let read = |name: &str| std::fs::read_to_string(target.join(name)).unwrap();
    assert_eq!(
        read("README.md"),
        "<!-- written by folio decision export; it is rewritten on each export -->\n\
         # Architecture decision records\n\n\
         | ADR | Title | Status |\n\
         | --- | --- | --- |\n\
         | [ADR-0001](0001-draft.md) | Tree \\| graph | superseded by ADR-0002 |\n\
         | [ADR-0002](0002-graph-after-all.md) | Graph after all | accepted |\n"
    );
    assert!(read("0001-draft.md").contains("- Status: superseded by ADR-0002"));
    let second = read("0002-graph-after-all.md");
    let date = json(&["decision", "show", "--project", "acme-web", "2"])["decided_at"]
        .as_str()
        .unwrap()[..10]
        .to_string();
    assert_eq!(
        second,
        format!(
            "# Graph after all\n\n- Status: accepted\n- Date: {date}\n\n\
             ## Context and Problem Statement\n\nWhy now\n\n\
             ## Decision Drivers\n\n- Git\n\n\
             ## Considered Options\n\n- Tree\n- Graph\n\n\
             ## Decision Outcome\n\nChosen option: \"Graph\".\n\nIt fits.\n\n\
             ### Positive Consequences\n\n- Simple\n\n\
             ## Links\n\n- Supersedes ADR-0001\n- https://example.com\n"
        )
    );
}

#[test]
fn an_export_does_not_overwrite_files_it_does_not_own() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let target = root.join("adr");
    let export = [
        "decision",
        "export",
        "--project",
        "acme-web",
        "--dir",
        target.to_str().unwrap(),
    ];
    run(root, &export);
    assert!(!target.exists());
    run(
        root,
        &["decision", "propose", "Use Git", "--project", "acme-web"],
    );
    std::fs::create_dir_all(&target).unwrap();

    for (name, text) in [
        ("0001-use-postgres.md", "# Postgres\n"),
        ("README.md", "# Ours\n"),
    ] {
        let path = target.join(name);
        std::fs::write(&path, text).unwrap();
        let (code, message) = attempt(root, &export);
        assert_eq!(code, 4);
        assert!(message.contains(name), "{message}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(!target.join("0001-use-git.md").exists());
        std::fs::remove_file(&path).unwrap();
    }
    std::fs::write(
        target.join("README.md"),
        "<!-- written by folio adr export; it is rewritten on each export -->\n# Old\n",
    )
    .unwrap();
    run(root, &export);
    assert!(target.join("0001-use-git.md").exists());
    let index = std::fs::read_to_string(target.join("README.md")).unwrap();
    assert!(index.contains("[ADR-0001](0001-use-git.md)"));

    let checkout = tempfile::tempdir().unwrap();
    let nested = checkout.path().join("apps/web");
    std::fs::create_dir_all(&nested).unwrap();
    let init = Command::new("git")
        .current_dir(checkout.path())
        .arg("init")
        .output()
        .unwrap();
    assert!(init.status.success());
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(&nested)
        .arg("--root")
        .arg(root)
        .args(["decision", "export", "--project", "acme-web"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(checkout.path().join("docs/adr/0001-use-git.md").exists());
}

#[test]
fn filters_and_pages_the_lists() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let titles = |args: &[&str]| -> Vec<String> {
        let text = run(root, &[args, &["--project", "acme-web", "--json"]].concat());
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        rows.iter()
            .map(|row| row["title"].as_str().unwrap().to_string())
            .collect()
    };
    let write = |args: &[&str]| {
        run(root, &[args, &["--project", "acme-web"]].concat());
    };

    write(&["ticket", "create", "Alpha", "--priority", "high"]);
    write(&["ticket", "create", "Beta", "--priority", "high"]);
    write(&["ticket", "create", "Old"]);
    run(
        root,
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "old",
            "--archive",
        ],
    );
    assert_eq!(
        titles(&["ticket", "list", "--priority", "high"]),
        ["Alpha", "Beta"]
    );
    assert_eq!(titles(&["ticket", "list", "--archived"]), ["Old"]);
    assert_eq!(
        titles(&["ticket", "list", "--limit", "1", "--offset", "1"]),
        ["Beta"]
    );
    let page = ["ticket", "list", "--project", "acme-web", "--limit", "2"];
    let (code, note) = attempt(root, &page);
    assert_eq!(code, 0);
    assert!(
        note.contains("2 of 3") && note.contains("--offset 2"),
        "{note}"
    );
    let last = [&page[..], &["--offset", "2"]].concat();
    assert_eq!(attempt(root, &last), (0, String::new()));
    assert_eq!(
        attempt(
            root,
            &["ticket", "list", "--project", "acme-web", "--limit", "0"]
        )
        .0,
        2
    );

    write(&[
        "plan", "create", "Ship", "--goal", "x", "--ticket", "alpha", "--status", "active",
    ]);
    write(&["plan", "create", "Later", "--goal", "x"]);
    assert_eq!(
        titles(&["plan", "list", "--status", "active,done"]),
        ["Ship"]
    );
    assert_eq!(titles(&["plan", "list", "--ticket", "alpha"]), ["Ship"]);

    write(&[
        "journal",
        "create",
        "Tagged",
        "--body",
        "body",
        "--tags",
        "web,bug",
        "--branch",
        "feat/x",
        "--external-ref",
        "WEB-1",
        "--plan",
        "ship",
    ]);
    write(&[
        "journal", "create", "Plain", "--body", "body", "--tags", "web",
    ]);
    for filter in [
        &["--tags", "web,bug"][..],
        &["--branch", "feat/x"],
        &["--external-ref", "WEB-1"],
        &["--plan", "ship"],
    ] {
        assert_eq!(
            titles(&[&["journal", "list"][..], filter].concat()),
            ["Tagged"],
            "{filter:?}"
        );
    }
    assert_eq!(
        titles(&["journal", "list", "--since", "2020-01-01"]).len(),
        2
    );
    assert!(titles(&["journal", "list", "--until", "2020-01-01"]).is_empty());
    assert_eq!(
        attempt(
            root,
            &[
                "journal",
                "list",
                "--project",
                "acme-web",
                "--since",
                "soon"
            ]
        )
        .0,
        4
    );

    write(&["decision", "propose", "Use Git"]);
    write(&["decision", "propose", "Use Rust"]);
    assert_eq!(
        titles(&["decision", "list", "--query", "rust"]),
        ["Use Rust"]
    );

    run(
        root,
        &[
            "knowledge",
            "create",
            "Lock",
            "--body",
            "Wait",
            "--tags",
            "db",
            "--symptom",
            "Hangs",
        ],
    );
    run(root, &["knowledge", "create", "Other", "--body", "Text"]);
    for filter in [["--tags", "db"], ["--query", "hangs"]] {
        let text = run(
            root,
            &[&["knowledge", "list", "--json"][..], &filter].concat(),
        );
        let rows: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(rows.as_array().unwrap().len(), 1, "{filter:?}");
        assert_eq!(rows[0]["title"], "Lock");
    }

    assert_eq!(titles(&["search", "body", "--tags", "bug"]), ["Tagged"]);
    assert_eq!(
        titles(&["search", "body", "--kind", "journal,plan"]).len(),
        2
    );
    assert_eq!(titles(&["search", "body", "--limit", "1"]).len(), 1);
}

#[test]
fn lists_the_handoffs_of_the_open_tickets() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    run(
        root,
        &["ticket", "create", "Closed", "--project", "acme-web"],
    );
    for ticket in ["callback", "closed"] {
        run(
            root,
            &[
                "handoff",
                "write",
                ticket,
                "--project",
                "acme-web",
                "--ticket",
                ticket,
                "--outcome",
                "succeeded",
            ],
        );
    }
    run(
        root,
        &[
            "ticket",
            "resolve",
            "--project",
            "acme-web",
            "closed",
            "Done.",
        ],
    );
    let count = |args: &[&str]| {
        let base = ["handoff", "list", "--project", "acme-web", "--json"];
        let text = run(root, &[&base[..], args].concat());
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        rows.len()
    };
    assert_eq!(count(&[]), 1);
    assert_eq!(count(&["--all"]), 2);
    assert_eq!(count(&["--ticket", "closed"]), 1);
}

#[test]
fn counts_the_tags_of_a_project() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let write = |args: &[&str]| {
        run(root, &[args, &["--project", "acme-web"]].concat());
    };
    assert!(run(root, &["tags", "--project", "acme-web"]).contains("no tags"));
    write(&["ticket", "create", "One", "--tags", "web,bug"]);
    write(&["ticket", "create", "Two", "--tags", "web"]);
    run(
        root,
        &[
            "ticket",
            "update",
            "--project",
            "acme-web",
            "two",
            "--archive",
        ],
    );
    write(&["plan", "create", "Ship", "--goal", "x", "--tags", "web"]);
    write(&["journal", "create", "Day", "--body", "x", "--tags", "api"]);
    write(&["doc", "create", "Guide", "--body", "x", "--tags", "api"]);
    let counts: serde_json::Value =
        serde_json::from_str(&run(root, &["tags", "--project", "acme-web", "--json"])).unwrap();
    assert_eq!(
        counts,
        serde_json::json!([
            {"tag": "web", "total": 3, "tickets": 2, "plans": 1, "journal": 0, "docs": 0},
            {"tag": "api", "total": 2, "tickets": 0, "plans": 0, "journal": 1, "docs": 1},
            {"tag": "bug", "total": 1, "tickets": 1, "plans": 0, "journal": 0, "docs": 0},
        ])
    );
}

fn attempt_in(
    root: &std::path::Path,
    directory: &std::path::Path,
    project: Option<&str>,
    args: &[&str],
) -> (i32, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_folio"));
    command
        .current_dir(directory)
        .env_remove("FOLIO_PROJECT")
        .arg("--root")
        .arg(root)
        .args(args);
    if let Some(project) = project {
        command.env("FOLIO_PROJECT", project);
    }
    let output = command.output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn selects_the_default_project() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    run(root, &["project", "create", "Other"]);
    run(root, &["ticket", "create", "Elsewhere", "-p", "other"]);
    let checkout = tempfile::tempdir().unwrap();
    let nested = checkout.path().join("apps/web");
    std::fs::create_dir_all(&nested).unwrap();
    let list = |project: Option<&str>, args: &[&str]| {
        let (code, stdout, stderr) = attempt_in(
            root,
            &nested,
            project,
            &[&["ticket", "list"][..], args].concat(),
        );
        assert_eq!(code, 0, "{stderr}");
        stdout
    };

    let (code, _, stderr) = attempt_in(root, &nested, None, &["ticket", "list"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("folio use"), "{stderr}");
    let (code, _, _) = attempt_in(
        root,
        &nested,
        None,
        &["ticket", "show", "acme-web", "callback"],
    );
    assert_eq!(code, 2);

    let (code, stdout, _) = attempt_in(root, &nested, None, &["use", "acme-web"]);
    assert_eq!(
        (code, stdout.as_str()),
        (0, "export FOLIO_PROJECT=acme-web\n")
    );
    let (_, stdout, _) = attempt_in(root, &nested, None, &["use", "--clear"]);
    assert_eq!(stdout, "unset FOLIO_PROJECT\n");
    assert_eq!(
        attempt_in(root, &nested, None, &["use", "nope", "--here"]).0,
        3
    );
    assert_eq!(attempt_in(root, &nested, None, &["use", "--here"]).0, 2);

    let bind = attempt_in(root, checkout.path(), None, &["use", "acme-web", "--here"]);
    assert_eq!((bind.0, bind.1.as_str()), (0, ""));
    assert!(list(None, &[]).contains("Callback"));
    assert!(list(Some("other"), &[]).contains("Elsewhere"));
    assert!(list(Some("other"), &["-p", "acme-web"]).contains("Callback"));
    let show = ["ticket", "-p", "other", "show", "elsewhere"];
    assert_eq!(attempt_in(root, &nested, None, &show).0, 0);
    let (_, stdout, _) = attempt_in(root, &nested, None, &["use", "--json"]);
    let current: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(current["project"], "acme-web");
    assert!(current["source"].as_str().unwrap().contains("folder"));

    let hits = |args: &[&str]| {
        let args = [&["search", "elsewhere", "--json"][..], args].concat();
        let (_, stdout, _) = attempt_in(root, &nested, None, &args);
        let rows: Vec<serde_json::Value> = serde_json::from_str(&stdout).unwrap();
        rows.len()
    };
    assert_eq!(hits(&[]), 0);
    assert_eq!(hits(&["--all"]), 1);
    let log = ["worklog", "write", "ran", "--ticket", "elsewhere"];
    assert_eq!(attempt_in(root, &nested, None, &log).0, 0);
    run(root, &["ticket", "create", "Callback", "-p", "other"]);
    let log = ["worklog", "write", "ran", "--ticket", "callback"];
    assert_eq!(
        attempt_in(root, checkout.path().parent().unwrap(), None, &log).0,
        4
    );
    assert_eq!(attempt_in(root, &nested, None, &log).0, 0);

    let payload = serde_json::json!({"cwd": nested, "hook_event_name": "SessionStart"});
    let mut hook = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .env_remove("FOLIO_PROJECT")
        .env("FOLIO_TICKET", "callback")
        .arg("--root")
        .arg(root)
        .args(["capture", "hook", "session-start"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(
        &mut hook.stdin.take().unwrap(),
        payload.to_string().as_bytes(),
    )
    .unwrap();
    let context = String::from_utf8(hook.wait_with_output().unwrap().stdout).unwrap();
    assert!(context.contains("callback"), "{context}");

    let clear = ["use", "--clear", "--here"];
    assert_eq!(attempt_in(root, checkout.path(), None, &clear).0, 0);
    assert_eq!(attempt_in(root, &nested, None, &["ticket", "list"]).0, 2);
}

fn listed(root: &std::path::Path, list: &[&str], flag: Option<&str>) -> usize {
    let mut args = list.to_vec();
    args.push("--json");
    if let Some(flag) = flag {
        args.push(flag);
    }
    let value: serde_json::Value = serde_json::from_str(&run(root, &args)).unwrap();
    value.as_array().unwrap().len()
}

fn id_of(output: &str) -> String {
    let value: serde_json::Value = serde_json::from_str(output).unwrap();
    value["id"].as_str().unwrap().to_string()
}

#[test]
fn archives_and_unarchives_every_record_kind() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    run(root, &["init", "--path", root.to_str().unwrap()]);
    run(root, &["project", "create", "Acme Web"]);
    let p = ["--project", "acme-web"];
    run(root, &[&["ticket", "create", "Callback"][..], &p].concat());
    run(root, &[&["plan", "create", "Rollout"][..], &p].concat());
    run(
        root,
        &[&["doc", "create", "Quirks", "--body", "x"][..], &p].concat(),
    );
    run(
        root,
        &[&["journal", "create", "Standup", "--body", "x"][..], &p].concat(),
    );
    let log = run(
        root,
        &[
            &["log", "write", "Did it", "--ticket", "callback", "--json"][..],
            &p,
        ]
        .concat(),
    );
    let handoff = run(
        root,
        &[
            &["handoff", "write", "Next", "--ticket", "callback"][..],
            &["--outcome", "succeeded", "--json"],
            &p,
        ]
        .concat(),
    );
    run(root, &["knowledge", "create", "Locked"]);
    run(
        root,
        &[
            &["decision", "propose", "Use Markdown"][..],
            &["--option", "md=Markdown", "--chosen", "md"],
            &p,
        ]
        .concat(),
    );
    run(
        root,
        &[&["interview", "create", "Storage"][..], &p].concat(),
    );
    let feedback = run(
        root,
        &[
            &["feedback", "create", "Shorten.", "--page", "/"][..],
            &["--host", "localhost", "--xpath", "/html/body", "--json"],
            &p,
        ]
        .concat(),
    );
    let log = id_of(&log);
    let handoff = id_of(&handoff);
    let feedback = id_of(&feedback);

    let cases: Vec<(&str, String, Vec<&str>)> = vec![
        (
            "plan",
            "rollout".into(),
            [&["plan", "list"][..], &p].concat(),
        ),
        ("doc", "quirks".into(), [&["doc", "list"][..], &p].concat()),
        (
            "journal",
            "standup".into(),
            [&["journal", "list"][..], &p].concat(),
        ),
        (
            "log",
            log,
            [&["log", "list", "--ticket", "callback"][..], &p].concat(),
        ),
        ("knowledge", "locked".into(), vec!["knowledge", "list"]),
        (
            "decision",
            "1".into(),
            [&["decision", "list"][..], &p].concat(),
        ),
        (
            "interview",
            "storage".into(),
            [&["interview", "list"][..], &p].concat(),
        ),
        (
            "feedback",
            feedback,
            [&["feedback", "list"][..], &p].concat(),
        ),
    ];
    for (group, reference, list) in cases {
        let scope: &[&str] = if group == "knowledge" { &[] } else { &p };
        assert_eq!(listed(root, &list, None), 1, "{group} before");
        run(
            root,
            &[&[group, "archive", reference.as_str()][..], scope].concat(),
        );
        assert_eq!(listed(root, &list, None), 0, "{group} hidden");
        assert_eq!(listed(root, &list, Some("--all")), 1, "{group} --all");
        assert_eq!(
            listed(root, &list, Some("--archived")),
            1,
            "{group} --archived"
        );
        run(
            root,
            &[&[group, "unarchive", reference.as_str()][..], scope].concat(),
        );
        assert_eq!(listed(root, &list, None), 1, "{group} after");
    }

    let handoffs = [&["handoff", "list"][..], &p].concat();
    run(
        root,
        &[&["handoff", "archive", handoff.as_str()][..], &p].concat(),
    );
    assert_eq!(listed(root, &handoffs, None), 0);
    assert_eq!(listed(root, &handoffs, Some("--archived")), 1);

    let tickets = [&["ticket", "list"][..], &p].concat();
    run(root, &[&["ticket", "archive", "callback"][..], &p].concat());
    assert_eq!(listed(root, &tickets, None), 0);
    run(
        root,
        &[&["ticket", "unarchive", "callback"][..], &p].concat(),
    );
    assert_eq!(listed(root, &tickets, None), 1);

    let project = run(root, &["project", "archive", "acme-web", "--json"]);
    assert!(project.contains("\"archived\": true") || project.contains("\"archived\":true"));
    run(root, &["project", "unarchive", "acme-web"]);
}

#[test]
fn brief_leaves_out_archived_records() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    run(root, &["init", "--path", root.to_str().unwrap()]);
    run(root, &["project", "create", "Acme Web"]);
    let p = ["--project", "acme-web"];
    run(root, &[&["ticket", "create", "Callback"][..], &p].concat());
    run(
        root,
        &[
            &["ticket", "create", "Child", "--parent", "callback"][..],
            &p,
        ]
        .concat(),
    );
    run(
        root,
        &[
            &["plan", "create", "Rollout", "--ticket", "callback"][..],
            &p,
        ]
        .concat(),
    );
    let on = ["--ticket", "callback", "--body", "x"];
    run(root, &[&["doc", "create", "Live"][..], &on, &p].concat());
    run(root, &[&["doc", "create", "Old"][..], &on, &p].concat());
    run(
        root,
        &[&["journal", "create", "Standup"][..], &on, &p].concat(),
    );
    run(root, &[&["ticket", "archive", "child"][..], &p].concat());
    run(root, &[&["plan", "archive", "rollout"][..], &p].concat());
    run(root, &[&["doc", "archive", "old"][..], &p].concat());
    run(root, &[&["journal", "archive", "standup"][..], &p].concat());

    let output = run(
        root,
        &[&["ticket", "brief", "callback", "--json"][..], &p].concat(),
    );
    let brief: serde_json::Value = serde_json::from_str(&output).unwrap();

    assert_eq!(brief["children"].as_array().unwrap().len(), 0);
    assert_eq!(brief["plans"].as_array().unwrap().len(), 0);
    assert_eq!(brief["journal"].as_array().unwrap().len(), 0);
    let docs = brief["docs"].as_array().unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0]["title"], "Live");
}

#[test]
fn deletes_restores_and_purges_records() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    run(root, &["init", "--path", root.to_str().unwrap()]);
    run(root, &["project", "create", "Acme Web"]);
    let p = ["--project", "acme-web"];
    run(root, &[&["ticket", "create", "Callback"][..], &p].concat());
    run(root, &[&["plan", "create", "Rollout"][..], &p].concat());
    run(
        root,
        &[&["doc", "create", "Quirks", "--body", "x"][..], &p].concat(),
    );
    run(
        root,
        &[&["journal", "create", "Standup", "--body", "x"][..], &p].concat(),
    );
    let log = run(
        root,
        &[
            &["log", "write", "Did it", "--ticket", "callback", "--json"][..],
            &p,
        ]
        .concat(),
    );
    let log = id_of(&log);
    run(root, &["knowledge", "create", "Locked"]);

    let cases: Vec<(&str, String, Vec<&str>)> = vec![
        (
            "ticket",
            "callback".into(),
            [&["ticket", "list"][..], &p].concat(),
        ),
        (
            "plan",
            "rollout".into(),
            [&["plan", "list"][..], &p].concat(),
        ),
        ("doc", "quirks".into(), [&["doc", "list"][..], &p].concat()),
        (
            "journal",
            "standup".into(),
            [&["journal", "list"][..], &p].concat(),
        ),
        ("log", log, [&["log", "list"][..], &p].concat()),
        ("knowledge", "locked".into(), vec!["knowledge", "list"]),
    ];
    for (group, reference, list) in &cases {
        let scope: &[&str] = if *group == "knowledge" { &[] } else { &p };
        run(
            root,
            &[&[*group, "delete", reference.as_str()][..], scope].concat(),
        );
        assert_eq!(listed(root, list, None), 0, "{group} hidden");
        assert_eq!(
            listed(root, list, Some("--deleted")),
            1,
            "{group} --deleted"
        );
        run(
            root,
            &[&[*group, "restore", reference.as_str()][..], scope].concat(),
        );
        assert_eq!(listed(root, list, None), 1, "{group} restored");
        assert_eq!(
            listed(root, list, Some("--deleted")),
            0,
            "{group} trash empty"
        );
    }

    for (group, reference, _) in &cases {
        let scope: &[&str] = if *group == "knowledge" { &[] } else { &p };
        run(
            root,
            &[&[*group, "delete", reference.as_str()][..], scope].concat(),
        );
    }
    let refused = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .args(["--root", root.to_str().unwrap(), "purge"])
        .output()
        .unwrap();
    assert!(!refused.status.success());
    let kept = run(root, &["purge", "--older-than", "1d", "--yes", "--json"]);
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    assert_eq!(kept["tickets"], 0);
    let purged = run(root, &["purge", "--yes", "--json"]);
    let purged: serde_json::Value = serde_json::from_str(&purged).unwrap();
    assert_eq!(purged["tickets"], 1);
    assert_eq!(purged["plans"], 1);
    assert_eq!(purged["knowledge"], 1);
    for (group, _, list) in &cases {
        assert_eq!(listed(root, list, Some("--deleted")), 0, "{group} purged");
    }

    run(root, &["project", "delete", "acme-web", "--yes"]);
    assert_eq!(listed(root, &["project", "list"], None), 0);
    assert_eq!(listed(root, &["project", "list"], Some("--deleted")), 1);
    run(root, &["project", "restore", "acme-web"]);
    assert_eq!(listed(root, &["project", "list"], None), 1);
}

#[test]
fn backfills_ticket_times_from_history() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let p = ["--project", "acme-web"];
    for status in ["in_progress", "done"] {
        run(
            root,
            &[
                &["ticket", "update", "callback", "--status", status][..],
                &p,
            ]
            .concat(),
        );
    }
    let path = root.join("projects/acme-web/tickets/callback.md");
    let stripped: String = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|line| !line.starts_with("started_at:") && !line.starts_with("closed_at:"))
        .map(|line| format!("{line}\n"))
        .collect();
    std::fs::write(&path, &stripped).unwrap();

    let preview = run(root, &["backfill", "--dry-run", "--json"]);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), stripped);
    let written = run(root, &["backfill", "--json"]);

    let count = |output: &str| -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(output).unwrap()["tickets"].clone()
    };
    assert_eq!(count(&preview), 1);
    assert_eq!(count(&written), 1);
    let filled = std::fs::read_to_string(&path).unwrap();
    assert!(filled.contains("started_at:"));
    assert!(filled.contains("closed_at:"));
}

#[test]
fn shows_the_audit_fields() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let p = ["--project", "acme-web"];
    for status in ["in_progress", "done"] {
        run(
            root,
            &[
                &["ticket", "update", "callback", "--status", status][..],
                &p,
            ]
            .concat(),
        );
    }
    run(root, &[&["ticket", "archive", "callback"][..], &p].concat());
    run(
        root,
        &[&["doc", "create", "Quirks", "--body", "x"][..], &p].concat(),
    );
    run(root, &[&["doc", "delete", "quirks"][..], &p].concat());
    let json = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&run(root, &[args, &p, &["--json"]].concat())).unwrap()
    };

    let ticket = json(&["ticket", "show", "callback"]);
    for key in ["started_at", "closed_at", "archived_at"] {
        assert!(ticket[key].is_string(), "{key}: {ticket}");
    }
    assert_eq!(ticket["archived"], true);
    let actor = ticket["updated_by"].as_str().unwrap();
    assert!(!actor.is_empty());
    assert_eq!(ticket["archived_by"], actor);
    assert!(ticket["deleted_at"].is_null());
    let doc = &json(&["doc", "list", "--deleted"])[0];
    assert!(doc["deleted_at"].is_string());
    assert_eq!(doc["deleted_by"], actor);

    let text = run(root, &[&["ticket", "show", "callback"][..], &p].concat());
    for label in ["started: ", "closed: ", "archived: ", "updated: "] {
        assert!(text.contains(label), "{label} missing in {text}");
    }
    assert!(text.contains(&format!("by {actor}")));
}

fn hook_workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    run(root, &["project", "create", "Acme Web"]);
    run(
        root,
        &["ticket", "create", "Callback work", "--project", "acme-web"],
    );
    directory
}

fn session_start(root: &std::path::Path, command: &[&str], switch: Option<&str>) -> String {
    use std::io::Write;
    use std::process::Stdio;

    let payload = serde_json::json!({"cwd": root, "hook_event_name": "SessionStart"}).to_string();
    let mut hook = Command::new(env!("CARGO_BIN_EXE_folio"));
    hook.arg("--root")
        .arg(root)
        .args(command)
        .env("FOLIO_TICKET", "callback-work")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(name) = switch {
        hook.env(name, "0");
    }
    let mut child = hook.spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(payload.as_bytes());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn hook_and_capture_hook_print_the_same_context() {
    let directory = hook_workspace();
    let root = directory.path();
    let hook = session_start(root, &["hook", "session-start"], None);
    assert!(hook.contains("callback-work"), "{hook}");
    assert_eq!(
        hook,
        session_start(root, &["capture", "hook", "session-start"], None)
    );
}

#[test]
fn environment_switches_silence_hooks() {
    let directory = hook_workspace();
    let root = directory.path();
    for command in [
        &["hook", "session-start"][..],
        &["capture", "hook", "session-start"][..],
    ] {
        for switch in ["FOLIO_HOOKS", "FOLIO_CAPTURE"] {
            assert_eq!(session_start(root, command, Some(switch)), "");
        }
    }
}

#[test]
fn hooks_install_replaces_old_entries_and_keeps_other_tools() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    let entry =
        |command: &str| serde_json::json!({"hooks": [{"type": "command", "command": command}]});
    let settings = serde_json::json!({"hooks": {"Stop": [
        entry("\"/old/folio\" capture hook stop"),
        entry("folio hook stop"),
        entry("\"/opt/other\" hook stop"),
    ]}});
    std::fs::write(root.join(".claude/settings.json"), settings.to_string()).unwrap();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .arg("--hooks")
        .output()
        .unwrap();
    assert!(init.status.success());
    let text = std::fs::read_to_string(root.join(".claude/settings.json")).unwrap();
    let settings: serde_json::Value = serde_json::from_str(&text).unwrap();
    let commands: Vec<&str> = settings["hooks"]["Stop"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["hooks"][0]["command"].as_str().unwrap())
        .collect();
    assert_eq!(commands.len(), 2, "{commands:?}");
    assert_eq!(commands[0], "\"/opt/other\" hook stop");
    assert!(commands[1].ends_with("folio\" hook stop"), "{commands:?}");
}

fn session(root: &std::path::Path, args: &[&str]) -> (i32, String, String) {
    attempt_in(
        root,
        root,
        Some("acme-web"),
        &[&["session"][..], args].concat(),
    )
}

fn start_working(root: &std::path::Path, title: &str) {
    run(root, &["ticket", "create", title, "-p", "acme-web"]);
    let slug = title.to_lowercase().replace(' ', "-");
    run(
        root,
        &[
            "ticket",
            "update",
            &slug,
            "-p",
            "acme-web",
            "--status",
            "in_progress",
        ],
    );
}

#[test]
fn session_start_prints_the_compact_resume_and_remembers_the_ticket() {
    let directory = hook_workspace();
    let root = directory.path();
    let (code, started, stderr) = session(root, &["start", "--ticket", "callback-work"]);
    assert_eq!(code, 0, "{stderr}");
    let resume = run(
        root,
        &["resume", "callback-work", "-p", "acme-web", "--compact"],
    );
    assert_eq!(started, resume);

    start_working(root, "Other work");
    let (code, again, stderr) = session(root, &["start"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(again.contains("callback-work"), "{again}");

    let (code, ended, stderr) = session(root, &["end"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(ended.contains("callback-work"), "{ended}");
    let (_, after, _) = session(root, &["start"]);
    assert!(after.contains("other-work"), "{after}");
}

#[test]
fn session_start_does_not_guess_between_tickets() {
    let directory = hook_workspace();
    let root = directory.path();
    let (code, _, stderr) = session(root, &["start"]);
    assert_eq!(code, 3, "{stderr}");

    start_working(root, "First work");
    start_working(root, "Second work");
    let (code, _, stderr) = session(root, &["start"]);
    assert_eq!(code, 4);
    assert!(stderr.contains("first-work"), "{stderr}");
    assert!(stderr.contains("second-work"), "{stderr}");
}

#[test]
fn session_start_passes_over_a_finished_marker() {
    let directory = hook_workspace();
    let root = directory.path();
    assert_eq!(session(root, &["start", "--ticket", "callback-work"]).0, 0);
    run(
        root,
        &[
            "ticket",
            "resolve",
            "callback-work",
            "Done",
            "-p",
            "acme-web",
        ],
    );
    start_working(root, "Next work");
    let (code, started, stderr) = session(root, &["start"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(started.contains("next-work"), "{started}");
}

#[test]
fn hook_session_start_uses_the_session_marker() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = hook_workspace();
    let root = directory.path();
    assert_eq!(session(root, &["start", "--ticket", "callback-work"]).0, 0);
    start_working(root, "Other work");
    let payload = serde_json::json!({"cwd": root}).to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args(["hook", "session-start"])
        .env_remove("FOLIO_TICKET")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let context = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(context.contains("callback-work"), "{context}");
}

fn git(checkout: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(checkout)
        .args([
            "-c",
            "user.name=Folio Test",
            "-c",
            "user.email=folio@example.com",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}");
}

fn checkout() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path();
    git(path, &["init", "-q", "-b", "feat/callback"]);
    std::fs::write(path.join("callback.rs"), "one\n").unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-qm", "add callback"]);
    directory
}

fn stop_in(
    root: &std::path::Path,
    directory: &std::path::Path,
    session: &str,
    args: &[&str],
) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(directory)
        .env_remove("FOLIO_PROJECT")
        .env_remove("CLAUDE_SESSION_ID")
        .env_remove("CODEX_SESSION_ID")
        .env("FOLIO_SESSION", session)
        .arg("--root")
        .arg(root)
        .args([
            "stop",
            "callback-work",
            "-p",
            "acme-web",
            "--outcome",
            "succeeded",
        ])
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn handoffs(root: &std::path::Path) -> Vec<serde_json::Value> {
    let list = run(
        root,
        &[
            "handoff",
            "list",
            "--ticket",
            "callback-work",
            "-p",
            "acme-web",
            "--json",
        ],
    );
    serde_json::from_str(&list).unwrap()
}

#[test]
fn stop_draft_prints_the_evidence_and_writes_nothing() {
    let directory = hook_workspace();
    let root = directory.path();
    run(
        root,
        &[
            "ticket",
            "create",
            "Store state",
            "-p",
            "acme-web",
            "--parent",
            "callback-work",
        ],
    );
    let checkout = checkout();
    std::fs::write(checkout.path().join("callback.rs"), "one\ntwo\n").unwrap();
    let (code, draft, stderr) = stop_in(root, checkout.path(), "s1", &["--draft"]);
    assert_eq!(code, 0, "{stderr}");
    for expected in [
        "## State",
        "feat/callback",
        "callback.rs",
        "## Next",
        "store-state",
        "## Traps",
        "uncommitted",
    ] {
        assert!(draft.contains(expected), "{expected}: {draft}");
    }
    assert!(handoffs(root).is_empty());
}

#[test]
fn stop_auto_keeps_one_draft_for_a_session() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = checkout();
    let (code, _, stderr) = stop_in(root, checkout.path(), "s1", &["--auto"]);
    assert_eq!(code, 0, "{stderr}");
    std::fs::write(checkout.path().join("retry.rs"), "new\n").unwrap();
    git(checkout.path(), &["switch", "-qc", "feat/retry"]);
    let (code, _, stderr) = stop_in(root, checkout.path(), "s1", &["--auto"]);
    assert_eq!(code, 0, "{stderr}");

    let written = handoffs(root);
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(written[0]["meta"]["draft"], "true");
    assert_eq!(written[0]["meta"]["dirty"], "true");
    assert_eq!(written[0]["meta"]["outcome"], "succeeded");
    assert_eq!(written[0]["branch"], "feat/retry");
    assert!(written[0]["body"].as_str().unwrap().contains("retry.rs"));
}

#[test]
fn stop_yes_writes_the_draft_as_final() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = checkout();
    assert_eq!(stop_in(root, checkout.path(), "s1", &["--auto"]).0, 0);
    let (code, _, stderr) = stop_in(root, checkout.path(), "s1", &["--yes"]);
    assert_eq!(code, 0, "{stderr}");
    let written = handoffs(root);
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(written[0]["meta"]["draft"].is_null());

    std::fs::write(checkout.path().join("dirty.rs"), "new\n").unwrap();
    assert_eq!(stop_in(root, checkout.path(), "s2", &["--yes"]).0, 4);
}

#[test]
fn stop_draft_reports_what_changed_since_the_last_handoff() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = checkout();
    let (code, _, stderr) = stop_in(
        root,
        checkout.path(),
        "s1",
        &["## State\n- started\n## Next\n- add a retry test\n"],
    );
    assert_eq!(code, 0, "{stderr}");
    std::fs::write(checkout.path().join("retry.rs"), "new\n").unwrap();
    git(checkout.path(), &["add", "."]);
    git(checkout.path(), &["commit", "-qm", "retry the callback"]);
    git(checkout.path(), &["switch", "-qc", "feat/other"]);
    let (_, draft, _) = stop_in(root, checkout.path(), "s2", &["--draft"]);
    assert!(draft.contains("retry the callback"), "{draft}");
    assert!(!draft.contains("add callback"), "{draft}");
    assert!(draft.contains("add a retry test"), "{draft}");
    assert!(draft.contains("was on feat/callback"), "{draft}");
}

#[test]
fn stop_draft_quotes_the_last_message_of_a_transcript() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = checkout();
    let outside = tempfile::tempdir().unwrap();
    let transcript = outside.path().join("turn.jsonl");
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": "a1",
        "timestamp": "2026-11-30T16:00:01Z",
        "cwd": checkout.path(),
        "message": {"role": "assistant", "content": [{"type": "text", "text": "The retry path still fails"}]}
    });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();
    let from = transcript.to_str().unwrap();
    let (code, draft, stderr) = stop_in(root, checkout.path(), "s1", &["--draft", "--from", from]);
    assert_eq!(code, 0, "{stderr}");
    assert!(draft.contains("The retry path still fails"), "{draft}");
}

#[test]
fn stop_needs_a_note_or_a_draft_flag() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = checkout();
    assert_eq!(stop_in(root, checkout.path(), "s1", &[]).0, 2);
    assert_eq!(
        stop_in(root, checkout.path(), "s1", &["note", "--auto"]).0,
        2
    );
}

fn stop_hook(root: &std::path::Path, directory: &std::path::Path, session: &str) -> String {
    use std::io::Write;
    use std::process::Stdio;

    let transcript = root.join(format!("{session}.jsonl"));
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": "a1",
        "timestamp": "2026-11-30T16:00:01Z",
        "cwd": directory,
        "message": {"role": "assistant", "content": [{"type": "text", "text": "Retry is next"}]}
    });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();
    let payload = serde_json::json!({
        "session_id": session,
        "transcript_path": transcript,
        "cwd": directory,
        "hook_event_name": "Stop",
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .arg("--root")
        .arg(root)
        .args(["hook", "stop"])
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .env_remove("FOLIO_SESSION")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn stop_hook_keeps_one_draft_handoff_for_a_session() {
    let directory = hook_workspace();
    let root = directory.path();
    run(
        root,
        &[
            "ticket",
            "update",
            "callback-work",
            "-p",
            "acme-web",
            "--status",
            "in_progress",
        ],
    );
    let checkout = checkout();
    assert!(stop_hook(root, checkout.path(), "s1").contains("folio capture reads:"));
    std::fs::write(checkout.path().join("retry.rs"), "new\n").unwrap();
    assert_eq!(stop_hook(root, checkout.path(), "s1"), "");

    let written = handoffs(root);
    assert_eq!(written.len(), 1, "{written:?}");
    let meta = &written[0]["meta"];
    assert_eq!(meta["draft"], "true");
    assert_eq!(meta["source"], "hook");
    assert_eq!(meta["session"], "s1");
    assert_eq!(meta["outcome"], "succeeded");
    let body = written[0]["body"].as_str().unwrap();
    assert!(body.contains("retry.rs"), "{body}");
    assert!(body.contains("Retry is next"), "{body}");
}

#[test]
fn stop_hook_leaves_a_handoff_the_session_wrote() {
    let directory = hook_workspace();
    let root = directory.path();
    run(
        root,
        &[
            "ticket",
            "update",
            "callback-work",
            "-p",
            "acme-web",
            "--status",
            "in_progress",
        ],
    );
    let written = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .env_remove("FOLIO_SESSION")
        .env_remove("CLAUDE_SESSION_ID")
        .env("CLAUDE_CODE_SESSION_ID", "s1")
        .arg("--root")
        .arg(root)
        .args(["handoff", "write", "Curated", "--ticket", "callback-work"])
        .args(["--outcome", "succeeded"])
        .args(["-p", "acme-web"])
        .output()
        .unwrap();
    assert!(written.status.success());
    let checkout = checkout();
    assert!(stop_hook(root, checkout.path(), "s1").contains("folio capture reads:"));

    let written = handoffs(root);
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(written[0]["body"], "Curated");
}

#[test]
fn stop_hook_writes_no_handoff_without_a_ticket() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = tempfile::tempdir().unwrap();
    assert!(stop_hook(root, checkout.path(), "s1").contains("folio capture reads:"));
    assert!(handoffs(root).is_empty());
}

#[test]
fn resume_labels_a_draft_and_keeps_the_written_handoff_beside_it() {
    let directory = hook_workspace();
    let root = directory.path();
    let checkout = checkout();
    let curated = "## State\n- the retry path fails\n## Traps\n- empty state cookie\n";
    assert_eq!(stop_in(root, checkout.path(), "s1", &[curated]).0, 0);
    let resume = |extra: &[&str]| {
        let args = [&["resume", "callback-work", "-p", "acme-web"][..], extra].concat();
        run(root, &args)
    };
    let before = resume(&["--compact"]);
    assert!(!before.contains("draft"), "{before}");
    assert_eq!(before.matches("## State").count(), 1, "{before}");

    assert_eq!(stop_in(root, checkout.path(), "s2", &["--auto"]).0, 0);
    for text in [resume(&["--compact"]), resume(&[])] {
        assert!(text.contains("draft handoff"), "{text}");
        assert!(text.contains("written handoff"), "{text}");
        assert!(text.contains("empty state cookie"), "{text}");
    }
    let value: serde_json::Value = serde_json::from_str(&resume(&["--json"])).unwrap();
    assert_eq!(value["handoff"]["meta"]["draft"], "true");
    assert!(
        value["written_handoff"]["body"]
            .as_str()
            .unwrap()
            .contains("empty state cookie")
    );
    let context = session_start(root, &["hook", "session-start"], None);
    assert!(context.contains("draft handoff"), "{context}");

    assert_eq!(stop_in(root, checkout.path(), "s2", &["--yes"]).0, 0);
    let after = resume(&["--compact"]);
    assert!(!after.contains("draft handoff"), "{after}");
    assert!(!after.contains("written handoff"), "{after}");
}

#[test]
fn worklog_keeps_the_evidence_of_a_verify_run() {
    let directory = hook_workspace();
    let root = directory.path();
    let write = [
        "worklog",
        "write",
        "report",
        "--ticket",
        "callback-work",
        "-p",
        "acme-web",
    ];
    let evidence = ["--run-id", "run1", "--passed", "3", "--failed", "1"];
    run(root, &[&write[..], &evidence[..]].concat());
    let logs = run(
        root,
        &[
            "log",
            "list",
            "--ticket",
            "callback-work",
            "-p",
            "acme-web",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(&logs).unwrap();
    let meta = &value[0]["meta"];
    assert_eq!(meta["source"], "folio-verify");
    assert_eq!(meta["run_id"], "run1");
    assert_eq!(meta["passed"], "3");
    assert_eq!(meta["failed"], "1");

    let alone = [&write[..], &["--run-id", "run2"][..]].concat();
    assert_eq!(attempt(root, &alone).0, 2);

    let checked = |checks| [&write[..], &evidence[..], &["--checks", checks][..]].concat();
    let id = run(root, &checked("types=pass,test=fail"));
    let logs: serde_json::Value =
        serde_json::from_str(&run(root, &["log", "list", "-p", "acme-web", "--json"])).unwrap();
    let log = logs
        .as_array()
        .unwrap()
        .iter()
        .find(|log| log["id"] == id.trim())
        .unwrap();
    assert_eq!(log["meta"]["checks"], "types=pass,test=fail");
    assert_eq!(attempt(root, &checked("deploy=pass")).0, 4);
}

fn compact_resume(root: &std::path::Path) -> String {
    run(
        root,
        &["resume", "callback-work", "-p", "acme-web", "--compact"],
    )
}

fn verify_log(root: &std::path::Path, run_id: &str, failed: &str) {
    run(
        root,
        &[
            "worklog",
            "write",
            "run log",
            "--ticket",
            "callback-work",
            "-p",
            "acme-web",
            "--run-id",
            run_id,
            "--passed",
            "3",
            "--failed",
            failed,
        ],
    );
}

#[test]
fn a_verify_run_that_is_sent_late_does_not_replace_a_newer_one() {
    let directory = hook_workspace();
    let root = directory.path();
    let late = |run_id: &str, at: &str| {
        attempt(
            root,
            &[
                "worklog",
                "write",
                "late",
                "--ticket",
                "callback-work",
                "-p",
                "acme-web",
                "--run-id",
                run_id,
                "--passed",
                "0",
                "--failed",
                "2",
                "--ran-at",
                at,
            ],
        )
        .0
    };
    let latest = || {
        let resume = run(
            root,
            &["resume", "callback-work", "-p", "acme-web", "--json"],
        );
        serde_json::from_str::<serde_json::Value>(&resume).unwrap()["verify_run"].clone()
    };
    verify_log(root, "newer", "0");

    assert_eq!(late("older", "2020-01-02T03:04:05Z"), 0);
    assert_eq!(latest()["run_id"], "newer");

    assert_eq!(late("future", "2999-01-01T00:00:00Z"), 0);
    assert_eq!(latest()["run_id"], "future");
    assert!(!latest()["at"].as_str().unwrap().starts_with("2999"));
    assert_eq!(late("wrong", "yesterday"), 2);
}

fn import_findings(root: &std::path::Path, findings: serde_json::Value) {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .arg("--root")
        .arg(root)
        .args([
            "review",
            "import",
            "-p",
            "acme-web",
            "--ticket",
            "callback-work",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(findings.to_string().as_bytes())
        .unwrap();
    assert!(child.wait_with_output().unwrap().status.success());
}

#[test]
fn compact_resume_says_when_there_is_no_evidence() {
    let directory = hook_workspace();
    let resume = compact_resume(directory.path());
    assert!(
        resume.contains("## Evidence\n- no verify run recorded\n- no review findings recorded\n"),
        "{resume}"
    );
}

#[test]
fn compact_resume_lists_the_latest_run_and_the_open_findings() {
    let directory = hook_workspace();
    let root = directory.path();
    verify_log(root, "run1", "2");
    verify_log(root, "run2", "0");
    import_findings(
        root,
        serde_json::json!([{"id": "f1", "severity": "high", "claim": "State is not checked"}]),
    );

    let resume = compact_resume(root);
    let evidence = resume.split("## Evidence\n").nth(1).unwrap();
    assert!(
        evidence.contains("- verify: 3 passed, 0 failed"),
        "{resume}"
    );
    assert!(evidence.contains("run run2"), "{resume}");
    assert!(!resume.contains("run run1"), "{resume}");
    assert!(
        evidence.contains("- finding: State is not checked (high, state-is-not-checked)"),
        "{resume}"
    );
    assert!(!resume.contains("## Open children"), "{resume}");

    run(
        root,
        &[
            "ticket",
            "update",
            "state-is-not-checked",
            "-p",
            "acme-web",
            "--status",
            "done",
        ],
    );
    let resume = compact_resume(root);
    assert!(resume.contains("- review: no open findings"), "{resume}");
}

#[test]
fn stop_draft_names_failing_checks_under_traps() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();
    verify_log(root, "run1", "2");
    let (status, draft, stderr) = stop_in(root, code.path(), "one", &["--draft"]);
    assert_eq!(status, 0, "{stderr}");
    let traps = draft.split("## Traps\n").nth(1).unwrap();
    assert!(
        traps.contains("- failing checks: 2 in verify run run1"),
        "{draft}"
    );
}

fn long_handoff(root: &std::path::Path, state_lines: usize) {
    let mut body = String::from("## State\n");
    for line in 1..=state_lines {
        body.push_str(&format!(
            "- state line {line:03} with enough words to take up room in the budget\n"
        ));
    }
    body.push_str("\n## Next\n- persist state per attempt\n\n## Traps\n- empty state cookie\n");
    run(
        root,
        &[
            "handoff",
            "write",
            &body,
            "-p",
            "acme-web",
            "--ticket",
            "callback-work",
            "--outcome",
            "succeeded",
        ],
    );
}

fn provider_doc(root: &std::path::Path) {
    run(
        root,
        &[
            "doc",
            "create",
            "Provider quirks",
            "-p",
            "acme-web",
            "--ticket",
            "callback-work",
            "--body",
            "Retries twice",
        ],
    );
}

#[test]
fn compact_resume_within_budget_keeps_the_whole_handoff() {
    let directory = hook_workspace();
    let root = directory.path();
    long_handoff(root, 40);
    provider_doc(root);

    let resume = compact_resume(root);
    assert!(resume.contains("state line 040"), "{resume}");
    assert!(resume.contains("- empty state cookie"), "{resume}");
    assert!(resume.contains("## Pointers"), "{resume}");
    assert!(!resume.contains("state trimmed"), "{resume}");
}

#[test]
fn compact_resume_over_budget_keeps_the_next_step_and_the_traps() {
    let directory = hook_workspace();
    let root = directory.path();
    for number in 1..=5 {
        run(
            root,
            &[
                "ticket",
                "create",
                &format!("Child {number}"),
                "-p",
                "acme-web",
                "--parent",
                "callback-work",
            ],
        );
    }
    long_handoff(root, 200);
    provider_doc(root);

    let resume = compact_resume(root);
    assert!(resume.chars().count() <= 4_800, "{resume}");
    assert!(resume.contains("state line 001"), "{resume}");
    assert!(!resume.contains("state line 200"), "{resume}");
    assert!(resume.contains("state trimmed"), "{resume}");
    assert!(resume.contains("- persist state per attempt"), "{resume}");
    assert!(resume.contains("- empty state cookie"), "{resume}");
    assert!(!resume.contains("## Pointers"), "{resume}");
    assert!(!resume.contains("## Evidence"), "{resume}");
    assert_eq!(resume.matches("- child-").count(), 3, "{resume}");
}

fn require_verify(root: &std::path::Path) {
    run(root, &["project", "update", "acme-web", "--require-verify"]);
}

fn mark_done(root: &std::path::Path, extra: &[&str]) -> (i32, String) {
    let done = [
        "ticket",
        "update",
        "callback-work",
        "-p",
        "acme-web",
        "--status",
        "done",
    ];
    attempt(root, &[&done[..], extra].concat())
}

fn ticket_state(root: &std::path::Path) -> serde_json::Value {
    let shown = run(
        root,
        &[
            "ticket",
            "show",
            "callback-work",
            "-p",
            "acme-web",
            "--json",
        ],
    );
    serde_json::from_str(&shown).unwrap()
}

#[test]
fn done_needs_no_verify_run_unless_the_project_opts_in() {
    let directory = hook_workspace();
    assert_eq!(mark_done(directory.path(), &[]).0, 0);
}

#[test]
fn an_opted_in_project_refuses_done_without_a_passing_run() {
    let directory = hook_workspace();
    let root = directory.path();
    require_verify(root);
    let shown = run(root, &["project", "show", "acme-web"]);
    assert!(
        shown.contains("done requires a passing verify run"),
        "{shown}"
    );

    let (code, _) = mark_done(root, &["--note", "not yet"]);
    assert_ne!(code, 0);
    let ticket = ticket_state(root);
    assert_eq!(ticket["status"], "open");
    assert_eq!(ticket["note"], "");

    let resolve = [
        "ticket",
        "resolve",
        "callback-work",
        "shipped",
        "-p",
        "acme-web",
    ];
    assert_ne!(attempt(root, &resolve).0, 0);

    verify_log(root, "run1", "1");
    assert_ne!(mark_done(root, &[]).0, 0);

    verify_log(root, "run2", "0");
    assert_eq!(mark_done(root, &[]).0, 0);
}

#[test]
fn a_run_before_the_last_written_handoff_does_not_open_the_gate() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();
    require_verify(root);
    verify_log(root, "run1", "0");
    long_handoff(root, 1);
    assert_ne!(mark_done(root, &[]).0, 0);

    verify_log(root, "run2", "0");
    let (status, _, stderr) = stop_in(root, code.path(), "one", &["--auto"]);
    assert_eq!(status, 0, "{stderr}");
    assert_eq!(mark_done(root, &[]).0, 0);
}

#[test]
fn force_closes_past_the_gate_and_records_why() {
    let directory = hook_workspace();
    let root = directory.path();
    require_verify(root);
    assert_eq!(mark_done(root, &["--force", "docs only"]).0, 0);
    let history = run(
        root,
        &[
            "ticket",
            "history",
            "callback-work",
            "-p",
            "acme-web",
            "--json",
        ],
    );
    assert!(history.contains("docs only"), "{history}");
}

#[test]
fn an_opted_in_project_refuses_a_new_ticket_that_is_already_done() {
    let directory = hook_workspace();
    let root = directory.path();
    require_verify(root);
    let create = |title: &str, status: &str| {
        attempt(
            root,
            &[
                "ticket", "create", title, "-p", "acme-web", "--status", status,
            ],
        )
    };

    assert_eq!(create("Shipped before", "done").0, 4);
    assert_ne!(
        attempt(
            root,
            &["ticket", "show", "shipped-before", "-p", "acme-web"]
        )
        .0,
        0
    );
    assert_eq!(create("Dropped before", "cancelled").0, 0);
}

#[test]
fn a_refused_status_saves_nothing_from_the_update() {
    let directory = hook_workspace();
    let root = directory.path();
    require_verify(root);
    let title = ticket_state(root)["title"].clone();

    let (code, _) = mark_done(root, &["--force", "", "--title", "Changed"]);
    assert_ne!(code, 0);
    assert_eq!(ticket_state(root)["title"], title);

    let update = |extra: &[&str]| {
        let base = ["ticket", "update", "callback-work", "-p", "acme-web"];
        attempt(root, &[&base[..], extra].concat())
    };
    assert_eq!(update(&["--status", "cancelled"]).0, 0);
    let (code, _) = update(&["--status", "open", "--title", "Changed"]);
    assert_ne!(code, 0);
    assert_eq!(ticket_state(root)["title"], title);
}

fn pre_compact_hook(root: &std::path::Path, directory: &std::path::Path) -> String {
    use std::io::Write;
    use std::process::Stdio;

    let transcript = root.join("s1.jsonl");
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": "a1",
        "timestamp": "2026-11-30T16:00:01Z",
        "cwd": directory,
        "message": {"role": "assistant", "content": [{"type": "text", "text": "Retry is next"}]}
    });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();
    let payload = serde_json::json!({
        "session_id": "s1",
        "transcript_path": transcript,
        "cwd": directory,
        "hook_event_name": "PreCompact",
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .arg("--root")
        .arg(root)
        .args(["hook", "pre-compact"])
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn checkpoints(root: &std::path::Path) -> Vec<serde_json::Value> {
    let list = run(
        root,
        &[
            "log",
            "list",
            "--ticket",
            "callback-work",
            "-p",
            "acme-web",
            "--json",
        ],
    );
    let logs: Vec<serde_json::Value> = serde_json::from_str(&list).unwrap();
    logs.into_iter()
        .filter(|log| log["meta"]["source"] == "hook")
        .collect()
}

#[test]
fn pre_compact_hook_writes_a_checkpoint_log() {
    let directory = hook_workspace();
    let root = directory.path();
    start_working(root, "Other work");
    let code = checkout();
    git(code.path(), &["checkout", "-qb", "feat/callback-work"]);
    std::fs::write(code.path().join("retry.rs"), "new\n").unwrap();
    verify_log(root, "run1", "0");
    let interview = ["-p", "acme-web"];
    run(
        root,
        &[&["interview", "create", "Retry rules"][..], &interview].concat(),
    );
    run(
        root,
        &[
            &[
                "interview",
                "add-question",
                "retry-rules",
                "How many retries?",
            ][..],
            &interview,
        ]
        .concat(),
    );

    assert_eq!(pre_compact_hook(root, code.path()), "");

    let written = checkpoints(root);
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(written[0]["meta"]["session"], "s1");
    assert_eq!(written[0]["branch"], "feat/callback-work");
    let body = written[0]["body"].as_str().unwrap();
    assert!(
        body.starts_with("Checkpoint before compaction: feat/callback-work @ "),
        "{body}"
    );
    assert!(
        body.contains("- verify: 3 passed, 0 failed · run run1"),
        "{body}"
    );
    assert!(
        body.contains("- retry-rules q1: How many retries?"),
        "{body}"
    );
    assert!(body.contains("- uncommitted: retry.rs"), "{body}");
    assert!(handoffs(root).is_empty());
}

#[test]
fn pre_compact_hook_does_not_repeat_an_unchanged_checkpoint() {
    let directory = hook_workspace();
    let root = directory.path();
    start_working(root, "Other work");
    let code = checkout();
    git(code.path(), &["checkout", "-qb", "feat/callback-work"]);

    pre_compact_hook(root, code.path());
    pre_compact_hook(root, code.path());
    assert_eq!(checkpoints(root).len(), 1);

    std::fs::write(code.path().join("retry.rs"), "new\n").unwrap();
    pre_compact_hook(root, code.path());
    assert_eq!(checkpoints(root).len(), 2);
}

fn init_project(root: &std::path::Path, code: &std::path::Path, project: &str) -> String {
    let (status, stdout, stderr) = attempt_in(
        root,
        code,
        None,
        &["init", "--project", project, "--agent", "claude", "--hooks"],
    );
    assert_eq!(status, 0, "{stderr}");
    stdout
}

#[test]
fn init_with_a_project_wires_the_code_folder_and_not_the_workspace() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = hook_workspace();
    let root = directory.path();
    let code = tempfile::tempdir().unwrap();

    let report = init_project(root, code.path(), "acme-web");
    assert!(report.contains("project acme-web: found"), "{report}");
    assert!(report.contains("next: "), "{report}");
    assert!(!root.join(".claude").exists());
    assert!(!root.join("CLAUDE.md").exists());
    let block = std::fs::read_to_string(code.path().join("CLAUDE.md")).unwrap();
    assert!(block.contains("<!-- folio:start -->"), "{block}");

    let settings_path = code.path().join(".claude/settings.local.json");
    let settings = std::fs::read_to_string(&settings_path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&settings).unwrap();
    let command = value["hooks"]["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    let payload = serde_json::json!({"cwd": code.path(), "hook_event_name": "SessionStart"});
    let mut hook = Command::new("sh")
        .args(["-c", command])
        .current_dir(code.path())
        .env("FOLIO_TICKET", "callback-work")
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_ROOT")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = hook
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes());
    let context = String::from_utf8(hook.wait_with_output().unwrap().stdout).unwrap();
    assert!(context.contains("callback-work"), "{command}: {context}");

    let again = init_project(root, code.path(), "acme-web");
    assert!(again.contains("CLAUDE.md: unchanged"), "{again}");
    assert!(again.contains("settings.local.json: unchanged"), "{again}");
    assert_eq!(std::fs::read_to_string(&settings_path).unwrap(), settings);
}

#[test]
fn init_with_an_unknown_project_creates_it_once() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = tempfile::tempdir().unwrap();

    let report = init_project(root, code.path(), "Billing API");
    assert!(report.contains("project billing-api: created"), "{report}");
    let again = init_project(root, code.path(), "Billing API");
    assert!(again.contains("project billing-api: found"), "{again}");

    let (status, _, stderr) =
        attempt_in(root, code.path(), None, &["ticket", "create", "Invoices"]);
    assert_eq!(status, 0, "{stderr}");
    let listed = run(root, &["ticket", "list", "-p", "billing-api"]);
    assert!(listed.contains("invoices"), "{listed}");
}

fn init_git(root: &std::path::Path, code: &std::path::Path, extra: &[&str]) -> (i32, String) {
    let init = ["init", "--project", "acme-web", "--git"];
    let (status, stdout, stderr) = attempt_in(root, code, None, &[&init[..], extra].concat());
    (status, format!("{stdout}{stderr}"))
}

fn commit_as(code: &std::path::Path, session: Option<&str>, file: &str) {
    std::fs::write(code.join(file), "new\n").unwrap();
    git(code, &["add", "."]);
    let mut commit = Command::new("git");
    commit
        .arg("-C")
        .arg(code)
        .args(["-c", "user.name=Folio Test"])
        .args(["-c", "user.email=folio@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(["commit", "-qm", file])
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .env_remove("CLAUDE_CODE_SESSION_ID");
    if let Some(session) = session {
        commit.env("CLAUDE_CODE_SESSION_ID", session);
    }
    assert!(commit.output().unwrap().status.success());
}

fn snapshots(root: &std::path::Path) -> Vec<String> {
    let shown = run(root, &["session", "show", "s1", "-p", "acme-web", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&shown).unwrap();
    value["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "snapshot")
        .map(|event| event["payload"].to_string())
        .collect()
}

#[test]
fn the_git_hook_records_a_commit_on_the_session_that_made_it() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();
    let folder = std::fs::canonicalize(code.path()).unwrap();
    let (status, report) = init_git(root, code.path(), &[]);
    assert_eq!(status, 0, "{report}");

    let transcript = root.join("s1.jsonl");
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": "a1",
        "timestamp": "2026-11-30T16:00:01Z",
        "cwd": folder,
        "message": {"role": "assistant", "content": [{"type": "text", "text": "Committing"}]}
    });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();
    run(
        root,
        &[
            "capture",
            "import",
            transcript.to_str().unwrap(),
            "-p",
            "acme-web",
        ],
    );
    let before = snapshots(root).len();

    commit_as(code.path(), None, "human.rs");
    assert_eq!(snapshots(root).len(), before);

    commit_as(code.path(), Some("s1"), "agent.rs");
    let after = snapshots(root);
    assert_eq!(after.len(), before + 1, "{after:?}");
    let head = Command::new("git")
        .arg("-C")
        .arg(code.path())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let head = String::from_utf8(head.stdout).unwrap();
    assert!(after.last().unwrap().contains(head.trim()), "{after:?}");
}

#[test]
fn init_git_keeps_a_hook_it_did_not_write_unless_forced() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();
    let hook = code.path().join(".git/hooks/post-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho mine\n").unwrap();

    let (status, report) = init_git(root, code.path(), &[]);
    assert_eq!(status, 0, "{report}");
    assert!(report.contains("left alone"), "{report}");
    assert_eq!(
        std::fs::read_to_string(&hook).unwrap(),
        "#!/bin/sh\necho mine\n"
    );

    let (status, report) = init_git(root, code.path(), &["--force"]);
    assert_eq!(status, 0, "{report}");
    let written = std::fs::read_to_string(&hook).unwrap();
    assert!(written.contains("hook post-commit"), "{written}");

    let (_, again) = init_git(root, code.path(), &[]);
    assert!(again.contains("post-commit: unchanged"), "{again}");
}

#[test]
fn init_git_needs_a_repository_and_a_hooks_folder_inside_it() {
    let directory = hook_workspace();
    let root = directory.path();
    let plain = tempfile::tempdir().unwrap();
    let (status, report) = init_git(root, plain.path(), &[]);
    assert_ne!(status, 0);
    assert!(report.contains("not a git repository"), "{report}");

    let code = checkout();
    let shared = tempfile::tempdir().unwrap();
    git(
        code.path(),
        &["config", "core.hooksPath", shared.path().to_str().unwrap()],
    );
    let (status, report) = init_git(root, code.path(), &["--force"]);
    assert_ne!(status, 0);
    assert!(report.contains("outside this repository"), "{report}");
    assert!(!shared.path().join("post-commit").exists());
}

fn doctor_in(root: &std::path::Path, directory: &std::path::Path) -> serde_json::Value {
    let (status, stdout, stderr) = attempt_in(root, directory, None, &["doctor", "--json"]);
    assert_eq!(status, 0, "{stderr}");
    serde_json::from_str(&stdout).unwrap()
}

#[test]
fn doctor_looks_for_the_folio_block_and_not_only_the_file() {
    let directory = hook_workspace();
    let root = directory.path();
    std::fs::write(root.join("CLAUDE.md"), "# Notes\n").unwrap();
    assert_eq!(doctor_in(root, root)["claude_block"], false);
    run(root, &["init", "--agent", "claude"]);
    assert_eq!(doctor_in(root, root)["claude_block"], true);
}

#[test]
fn doctor_reports_what_is_wired_in_the_current_folder() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();

    let bare = doctor_in(root, code.path());
    assert_eq!(bare["project"], serde_json::Value::Null);
    assert_eq!(bare["hooks"], serde_json::json!([]));
    assert_eq!(bare["claude_block"], false);
    assert_eq!(bare["last_handoff"], serde_json::Value::Null);

    let (status, report) = init_git(root, code.path(), &["--agent", "claude", "--hooks"]);
    assert_eq!(status, 0, "{report}");
    long_handoff(root, 1);

    let wired = doctor_in(root, code.path());
    assert_eq!(wired["project"], "acme-web");
    assert_eq!(
        wired["hooks"],
        serde_json::json!([
            "session-start",
            "stop",
            "pre-compact",
            "post-tool",
            "post-commit"
        ])
    );
    assert_eq!(wired["claude_block"], true);
    assert!(wired["last_handoff"].is_string(), "{wired}");

    let (_, text, _) = attempt_in(root, code.path(), None, &["doctor"]);
    assert!(text.contains("project: acme-web"), "{text}");
    assert!(text.contains("last written handoff: 0 days ago"), "{text}");
}

fn stats_json(root: &std::path::Path, since: &[&str]) -> serde_json::Value {
    let out = run(root, &[&["stats", "--json"][..], since].concat());
    serde_json::from_str(&out).unwrap()
}

fn import_session(root: &std::path::Path, session: &str) {
    let transcript = root.join(format!("{session}.jsonl"));
    let line = serde_json::json!({
        "type": "assistant",
        "uuid": session,
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "cwd": root,
        "message": {"role": "assistant", "content": [{"type": "text", "text": "Working"}]}
    });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();
    run(
        root,
        &[
            "capture",
            "import",
            transcript.to_str().unwrap(),
            "-p",
            "acme-web",
        ],
    );
}

fn handoff_from(root: &std::path::Path, session: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("CLAUDE_SESSION_ID")
        .env_remove("CODEX_SESSION_ID")
        .env("FOLIO_SESSION", session)
        .arg("--root")
        .arg(root)
        .args(["handoff", "write", "Stopped", "-p", "acme-web"])
        .args(["--ticket", "callback-work", "--outcome", "succeeded"])
        .output()
        .unwrap();
    assert!(output.status.success());
}

#[test]
fn stats_counts_the_sessions_that_ended_with_a_handoff() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();
    start_working(root, "Other work");
    git(code.path(), &["checkout", "-qb", "feat/callback-work"]);

    stop_hook(root, code.path(), "drafted");
    import_session(root, "written");
    handoff_from(root, "written");
    import_session(root, "silent");

    let all = stats_json(root, &[]);
    assert_eq!(all["since_days"], serde_json::Value::Null);
    assert_eq!(all["loop_sessions"], 3, "{all}");
    assert_eq!(all["sessions_with_written_handoff"], 1, "{all}");
    assert_eq!(all["sessions_with_draft_handoff"], 1, "{all}");

    let week = stats_json(root, &["--since", "7d"]);
    assert_eq!(week["since_days"], 7);
    assert_eq!(week["loop_sessions"], 2, "{week}");
    assert_eq!(week["sessions_with_draft_handoff"], 0, "{week}");
}

#[test]
fn stats_reports_stale_work_and_time_to_the_first_log() {
    let directory = hook_workspace();
    let root = directory.path();
    start_working(root, "Other work");
    start_working(root, "Old work");
    run(
        root,
        &[
            "log",
            "write",
            "Started",
            "--ticket",
            "other-work",
            "-p",
            "acme-web",
        ],
    );

    let fresh = stats_json(root, &[]);
    assert_eq!(fresh["stale_tickets"], serde_json::json!([]));
    assert_eq!(fresh["median_minutes_to_first_log"], 0);

    backdate_start(root, "old-work");
    let stats = stats_json(root, &[]);
    assert_eq!(stats["stale_tickets"], serde_json::json!(["old-work"]));
    let text = run(root, &["stats"]);
    assert!(text.contains("stale tickets: old-work"), "{text}");

    assert_ne!(attempt(root, &["stats", "--since", "soon"]).0, 0);
}

fn backdate_start(root: &std::path::Path, slug: &str) {
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for item in std::fs::read_dir(folder).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if !text.contains(&format!("slug: {slug}\n")) {
                continue;
            }
            let lines: Vec<String> = text
                .lines()
                .map(|line| match line.starts_with("started_at:") {
                    true => "started_at: 2020-01-01T00:00:00Z".to_string(),
                    false => line.to_string(),
                })
                .collect();
            std::fs::write(&path, format!("{}\n", lines.join("\n"))).unwrap();
        }
    }
}

fn with_usage(root: &std::path::Path, switch: Option<&str>, args: &[&str]) -> (bool, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_folio"));
    command
        .current_dir(root)
        .env_remove("FOLIO_USAGE")
        .env("FOLIO_PROJECT", "acme-web")
        .arg("--root")
        .arg(root)
        .args(args);
    if let Some(value) = switch {
        command.env("FOLIO_USAGE", value);
    }
    let output = command.output().unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
    )
}

#[test]
fn usage_is_not_recorded_unless_switched_on() {
    let directory = hook_workspace();
    let root = directory.path();
    with_usage(root, None, &["resume", "callback-work", "--compact"]);
    assert!(!root.join(".folio/usage.ndjson").exists());

    let (_, json) = with_usage(root, None, &["stats", "--json"]);
    let stats: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(stats["resumes"], serde_json::Value::Null);
    assert_eq!(stats["claim_conflicts"], serde_json::Value::Null);
    let (_, text) = with_usage(root, None, &["stats"]);
    assert!(text.contains("usage: not recorded"), "{text}");
}

#[test]
fn stats_counts_recorded_resumes_and_claim_conflicts() {
    let directory = hook_workspace();
    let root = directory.path();
    let on = Some("1");
    with_usage(root, on, &["resume", "callback-work", "--compact"]);
    with_usage(root, on, &["resume", "callback-work", "--compact"]);
    with_usage(root, on, &["resume", "callback-work"]);
    let claim = ["claim", "callback-work", "--session"];
    assert!(with_usage(root, on, &[&claim[..], &["a"]].concat()).0);
    assert!(!with_usage(root, on, &[&claim[..], &["b"]].concat()).0);

    let (_, json) = with_usage(root, on, &["stats", "--since", "1d", "--json"]);
    let stats: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(stats["resumes"], 3, "{stats}");
    assert_eq!(stats["resumes_per_day"], 3.0, "{stats}");
    assert_eq!(stats["claim_conflicts"], 1, "{stats}");
    assert!(
        stats["median_resume_tokens"].as_i64().unwrap() > 0,
        "{stats}"
    );
}

#[test]
fn init_finds_a_project_by_name_when_its_slug_differs() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = tempfile::tempdir().unwrap();
    run(root, &["project", "create", "UI Packages"]);
    run(root, &["project", "rename", "ui-packages", "Kid-A"]);

    let report = init_project(root, code.path(), "Kid-A");
    assert!(report.contains("project ui-packages: found"), "{report}");

    run(root, &["project", "create", "Kid-A"]);
    run(root, &["project", "archive", "kid-a"]);
    let report = init_project(root, code.path(), "kid-a ui");
    assert!(report.contains("project kid-a-ui: created"), "{report}");
    let report = init_project(root, code.path(), "KID-A");
    assert!(report.contains("project ui-packages: found"), "{report}");

    run(root, &["project", "unarchive", "kid-a"]);
    let (status, _, stderr) = attempt_in(root, code.path(), None, &["init", "--project", "Kid-A"]);
    assert_ne!(status, 0);
    assert!(stderr.contains("kid-a, ui-packages"), "{stderr}");
}

fn unbound_start(root: &std::path::Path, directory: &std::path::Path) -> String {
    use std::io::Write;
    use std::process::Stdio;

    let payload = serde_json::json!({"cwd": directory, "hook_event_name": "SessionStart"});
    let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(directory)
        .arg("--root")
        .arg(root)
        .args(["hook", "session-start"])
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET")
        .env_remove("FOLIO_HOOKS")
        .env_remove("FOLIO_CAPTURE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let out = String::from_utf8(output.stdout).unwrap();
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    value["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn session_start_says_how_to_bind_a_ticket() {
    let directory = hook_workspace();
    let root = directory.path();
    let code = checkout();

    let hint = unbound_start(root, code.path());
    assert!(hint.starts_with("folio: no ticket bound"), "{hint}");
    assert!(hint.contains("session start --ticket"), "{hint}");
    assert_eq!(hint.matches("--root").count(), 2, "{hint}");

    start_working(root, "First work");
    start_working(root, "Second work");
    let hint = unbound_start(root, code.path());
    assert!(
        hint.contains("\nin progress:\n- first-work\n- second-work\n"),
        "{hint}"
    );
}

#[test]
fn an_error_ends_with_the_flag_that_solves_it() {
    let directory = hook_workspace();
    let root = directory.path();
    require_verify(root);
    run(root, &["project", "create", "Other"]);
    run(root, &["ticket", "create", "Callback work", "-p", "other"]);
    run(root, &["doc", "create", "Callback work", "-p", "acme-web"]);
    let refused = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_folio"))
            .current_dir(root)
            .arg("--root")
            .arg(root)
            .args(args)
            .env_remove("FOLIO_PROJECT")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(4));
        String::from_utf8(output.stderr).unwrap()
    };
    let done = ["ticket", "update", "callback-work", "--status", "done"];

    let gate = refused(&[&done[..], &["-p", "acme-web"]].concat());
    assert!(
        gate.contains("; run folio-verify --ticket callback-work, or pass --force <reason>"),
        "{gate}"
    );
    let projects = refused(&done);
    assert!(projects.contains("; pass --project"), "{projects}");
    let records = refused(&["pin", "callback-work", "-p", "acme-web"]);
    assert!(
        records.contains("; add --kind ticket, doc or knowledge"),
        "{records}"
    );

    let history = run(
        root,
        &[
            "ticket",
            "history",
            "callback-work",
            "-p",
            "acme-web",
            "--json",
        ],
    );
    let history: serde_json::Value = serde_json::from_str(&history).unwrap();
    assert_eq!(history[0]["source"], "cli");
}

fn unzipped(path: &std::path::Path) -> String {
    let mut text = String::new();
    std::io::Read::read_to_string(
        &mut flate2::read::GzDecoder::new(std::fs::File::open(path).unwrap()),
        &mut text,
    )
    .unwrap();
    text
}

#[test]
fn a_check_log_is_a_compressed_file_beside_its_work_log_and_goes_with_it() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    workspace_with_ticket(root);
    let write = || {
        run(
            root,
            &[
                "worklog", "write", "Run", "--ticket", "callback", "-p", "acme-web",
            ],
        )
        .trim()
        .to_string()
    };
    let (log, other) = (write(), write());
    let attach = |log: &str, check: &str| {
        pipe(
            root,
            &["worklog", "attach", log, "-", "--check", check, "--json"],
            "needle\nDB_PASSWORD=correcthorse\n",
        )
    };

    let (code, out, error) = attach(&log, "apps/cli:test");
    assert_eq!(code, 0, "{error}");
    assert_eq!(attach(&log, "lint").0, 0);
    assert_eq!(attach(&other, "lint").0, 0);
    assert_eq!(attach("nope", "lint").0, 3);

    let kept: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(kept["cut"], false);
    assert_eq!(kept["redacted"], 1);
    let logs = root.join("projects/acme-web/entries/logs");
    let test = logs.join(format!("{log}.apps%2Fcli%3Atest.log.gz"));
    assert_eq!(unzipped(&test), "needle\nDB_PASSWORD=[redacted]\n");
    assert!(
        !std::fs::read(&test)
            .unwrap()
            .windows(6)
            .any(|part| part == b"needle")
    );
    assert!(
        !run(
            root,
            &["worklog", "list", "--ticket", "callback", "-p", "acme-web"]
        )
        .contains("needle")
    );

    run(root, &["worklog", "delete", &log, "-p", "acme-web"]);
    assert!(test.exists());
    run(root, &["purge", "--yes"]);

    let left: Vec<String> = std::fs::read_dir(&logs)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with(&log))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    assert!(logs.join(format!("{other}.lint.log.gz")).exists());
}
