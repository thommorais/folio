use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

struct Workspace {
    directory: tempfile::TempDir,
}

impl Workspace {
    fn new() -> Self {
        let workspace = Self {
            directory: tempfile::tempdir().unwrap(),
        };
        let root = workspace.root().to_str().unwrap().to_string();
        workspace.ok(&["init", "--path", &root]);
        for name in ["Club", "Web"] {
            workspace.ok(&["project", "create", name]);
        }
        workspace
    }

    fn root(&self) -> &Path {
        self.directory.path()
    }

    fn call_in(&self, folder: &Path, args: &[&str], stdin: &str) -> (i32, String, String) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_folio"))
            .current_dir(folder)
            .env("FOLIO_ROOT", self.root())
            .env_remove("FOLIO_PROJECT")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let output = child.wait_with_output().unwrap();
        (
            output.status.code().unwrap(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }

    fn call(&self, args: &[&str]) -> (i32, String, String) {
        self.call_in(self.root(), args, "from stdin")
    }

    fn ok(&self, args: &[&str]) -> String {
        let (code, stdout, stderr) = self.call(args);
        assert_eq!(code, 0, "{args:?}: {stdout}{stderr}");
        stdout
    }

    fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&self.ok(&[args, &["--json"]].concat())).unwrap()
    }

    fn ticket(&self, project: &str, title: &str) -> String {
        self.json(&["ticket", "create", title, "-p", project])["id"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

fn git(folder: &Path, args: &[&str]) {
    let done = Command::new("git")
        .current_dir(folder)
        .args(["-c", "user.name=Ana", "-c", "user.email=ana@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?}");
}

#[test]
fn an_id_needs_no_project() {
    let workspace = Workspace::new();
    let id = workspace.ticket("club", "Callback");
    let child = workspace.json(&["ticket", "create", "Child", "-p", "club", "--parent", &id]);

    for args in [
        &["ticket", "show", &id][..],
        &["ticket", "get", &id],
        &["ticket", "brief", &id],
        &["ticket", "history", &id],
        &["resume", &id],
        &["ticket", "update", &id, "--status", "in_progress"],
        &["worklog", "write", "-", "--ticket", &id],
        &["worklog", "list", "--ticket", &id],
        &["handoffs", "--ticket", &id],
        &["claim", &id],
        &["release", &id],
    ] {
        workspace.ok(args);
    }
    let frontier = workspace.json(&["ticket", "frontier", &id]);
    assert_eq!(frontier[0]["id"], child["id"]);
    let closed = workspace.json(&["ticket", "resolve", &id, "Fixed"]);
    assert_eq!(closed["status"], "done");
}

#[test]
fn an_id_reaches_a_ticket_outside_the_selected_project() {
    let workspace = Workspace::new();
    let id = workspace.ticket("club", "Callback");
    workspace.ok(&["use", "web", "--here"]);

    let shown = workspace.json(&["ticket", "get", &id]);

    assert_eq!(shown["slug"], "callback");
}

#[test]
fn a_slug_without_a_project_must_be_unique() {
    let workspace = Workspace::new();
    workspace.ticket("club", "Callback");
    assert_eq!(
        workspace.json(&["ticket", "get", "callback"])["slug"],
        "callback"
    );

    workspace.ticket("web", "Callback");
    let (code, _, stderr) = workspace.call(&["ticket", "get", "callback"]);

    assert_eq!(code, 4, "{stderr}");
    assert!(stderr.contains("--project"), "{stderr}");
}

#[test]
fn a_slug_never_leaves_the_selected_project() {
    let workspace = Workspace::new();
    workspace.ticket("club", "Callback");
    workspace.ok(&["use", "web", "--here"]);

    let (code, _, stderr) = workspace.call(&["ticket", "update", "callback", "--status", "done"]);

    assert_eq!(code, 3, "{stderr}");
    let ticket = workspace.json(&["ticket", "get", "callback", "-p", "club"]);
    assert_eq!(ticket["status"], "open");
}

#[test]
fn a_reference_that_no_project_has_exits_three() {
    let workspace = Workspace::new();

    let (code, _, stderr) = workspace.call(&["ticket", "get", "bjs960t4tyih9zy"]);

    assert_eq!(code, 3, "{stderr}");
}

#[test]
fn a_project_is_accepted_as_client_domain_slug() {
    let workspace = Workspace::new();
    for name in ["Default Rumpus", "Default Nina"] {
        workspace.ok(&["project", "create", name]);
    }
    workspace.ticket("club", "Callback");
    workspace.ticket("default-nina", "Menu");

    assert_eq!(
        workspace.json(&["ticket", "list", "-p", "journ/courtex/club"])[0]["slug"],
        "callback"
    );
    assert_eq!(
        workspace.json(&["ticket", "list", "-p", "nina/nina/default"])[0]["slug"],
        "menu"
    );
    assert!(
        workspace
            .ok(&["search", "callback", "-p", "journ/courtex/club"])
            .contains("club/callback")
    );
    workspace.ok(&[
        "worklog",
        "write",
        "x",
        "--ticket",
        "callback",
        "-p",
        "journ/courtex/club",
    ]);
    workspace.ok(&["use", "journ/courtex/club", "--here"]);
    assert_eq!(workspace.json(&["ticket", "list"])[0]["slug"], "callback");
    let (code, _, _) = workspace.call(&["ticket", "list", "-p", "journ/courtex/nope"]);
    assert_eq!(code, 3);
}

#[test]
fn the_old_names_reach_the_same_commands() {
    let workspace = Workspace::new();
    workspace.ticket("club", "Callback");
    workspace.ok(&["use", "club", "--here"]);

    workspace.ok(&["projects", "list"]);
    workspace.ok(&["project", "get", "club"]);
    workspace.ok(&["tickets", "list", "-q", "call"]);
    workspace.ok(&[
        "kb",
        "add",
        "Hooks",
        "--slug",
        "hook-notes",
        "--tags",
        "solid",
        "--body",
        "-",
    ]);
    assert_eq!(
        workspace.json(&["kb", "get", "hook-notes"])["body"],
        "from stdin"
    );
    workspace.ok(&["kb", "list", "-q", "hooks"]);
    workspace.ok(&["journal", "write", "Shipped nav", "--body", "Text"]);
    workspace.ok(&["journal", "append", "shipped-nav", "--section", "-"]);
    let entry = workspace.json(&["journal", "get", "shipped-nav"]);
    assert!(entry["body"].as_str().unwrap().contains("from stdin"));
    workspace.ok(&["docs", "create", "Quirks", "--body", "Text"]);
    workspace.ok(&["doc", "get", "quirks"]);
    workspace.ok(&["plan", "create", "Launch"]);
    workspace.ok(&["plan", "get", "launch"]);
    let log = workspace.ok(&["wl", "write", "--body", "-", "--ticket", "callback"]);
    assert!(
        workspace
            .ok(&["worklog", "list", "--ticket", "callback"])
            .contains("from stdin")
    );
    workspace.ok(&["worklog", "delete", log.trim()]);
    assert!(workspace.ok(&["skills", "get"]).contains("folio CLI"));
    workspace.ok(&["skills", "get", "--reference", "wayfinding"]);
}

#[test]
fn a_brief_holds_what_is_filed_under_the_ticket() {
    let workspace = Workspace::new();
    let id = workspace.ticket("club", "Callback");
    workspace.ok(&[
        "ticket", "create", "Closed", "-p", "club", "--parent", &id, "--status", "done",
    ]);
    workspace.ok(&["ticket", "create", "Open", "-p", "club", "--parent", &id]);
    workspace.ok(&["plan", "create", "Launch", "-p", "club", "--ticket", &id]);
    workspace.ok(&["doc", "create", "Quirks", "-p", "club", "--ticket", &id]);
    for title in ["First day", "Second day"] {
        workspace.ok(&["journal", "create", title, "-p", "club", "--ticket", &id]);
    }

    let brief = workspace.json(&["ticket", "brief", &id, "--recent-journal", "1"]);

    assert_eq!(brief["ticket"]["slug"], "callback");
    assert_eq!(brief["children"][0]["slug"], "open");
    assert_eq!(brief["children"][1]["slug"], "closed");
    assert_eq!(brief["plans"][0]["title"], "Launch");
    assert_eq!(brief["docs"][0]["title"], "Quirks");
    assert_eq!(brief["journal"].as_array().unwrap().len(), 1);
    assert_eq!(brief["journal"][0]["title"], "Second day");
    let text = workspace.ok(&["ticket", "brief", &id]);
    for part in ["children:", "plans:", "docs:", "journal:"] {
        assert!(text.contains(part), "{text}");
    }
}

#[test]
fn stop_records_the_commit_and_refuses_uncommitted_changes() {
    let workspace = Workspace::new();
    let id = workspace.ticket("club", "Callback");
    let checkout = tempfile::tempdir().unwrap();
    let folder = checkout.path();
    git(folder, &["init", "-b", "feat/callback"]);
    std::fs::write(folder.join("a.txt"), "a").unwrap();
    git(folder, &["add", "."]);
    git(folder, &["commit", "-m", "first"]);
    let stop = |extra: &[&str]| {
        workspace.call_in(
            folder,
            &[&["stop", &id, "--outcome", "succeeded", "-"], extra].concat(),
            "State: half done",
        )
    };

    let (code, stdout, stderr) = stop(&[]);
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.contains(&format!("folio resume {id}")), "{stdout}");
    let handoff = &workspace.json(&["resume", &id])["handoff"];
    assert_eq!(handoff["body"], "State: half done");
    assert_eq!(handoff["branch"], "feat/callback");
    assert_eq!(handoff["meta"]["commit"].as_str().unwrap().len(), 40);

    std::fs::write(folder.join("b.txt"), "b").unwrap();
    let (code, _, stderr) = stop(&[]);
    assert_eq!(code, 4, "{stderr}");
    assert!(stderr.contains("b.txt"), "{stderr}");
    assert_eq!(stop(&["--allow-dirty"]).0, 0);
    let handoff = &workspace.json(&["resume", &id])["handoff"];
    assert_eq!(handoff["meta"]["uncommitted"], "b.txt");
}

#[test]
fn me_is_the_git_email_of_the_workspace() {
    let workspace = Workspace::new();
    git(workspace.root(), &["init"]);
    git(
        workspace.root(),
        &["config", "user.email", "ana@example.com"],
    );

    let created = workspace.json(&["ticket", "create", "Mine", "-p", "club", "--assignee", "me"]);
    assert_eq!(created["assignee"], "ana@example.com");
    let id = workspace.ticket("club", "Other");
    let updated = workspace.json(&["ticket", "update", &id, "--assignee", "me"]);
    assert_eq!(updated["assignee"], "ana@example.com");
    let mine = workspace.json(&["ticket", "list", "-p", "club", "--assignee", "me"]);
    assert_eq!(mine.as_array().unwrap().len(), 2);
}
