use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

const CLEARED: [&str; 10] = [
    "FOLIO_PROJECT",
    "FOLIO_TICKET",
    "FOLIO_HOOKS",
    "FOLIO_CAPTURE",
    "FOLIO_SESSION",
    "FOLIO_MODEL",
    "FOLIO_ROOT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_SESSION_ID",
    "CODEX_SESSION_ID",
];

fn folio(root: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_folio"));
    command.current_dir(root);
    for name in CLEARED {
        command.env_remove(name);
    }
    command.arg("--root").arg(root).args(args).output().unwrap()
}

fn run(root: &Path, args: &[&str]) -> String {
    let output = folio(root, &[args, &["-p", "acme-web"]].concat());
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn json(root: &Path, args: &[&str]) -> Value {
    serde_json::from_str(&run(root, &[args, &["--json"]].concat())).unwrap()
}

fn slugs(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|ticket| ticket["slug"].as_str().unwrap())
        .collect()
}

fn empty() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(root)
        .output()
        .unwrap();
    assert!(init.status.success());
    let created = folio(
        root,
        &[
            "project",
            "create",
            "Acme Web",
            "--description",
            "Sell anvils online.",
        ],
    );
    assert!(created.status.success());
    directory
}

fn create(root: &Path, title: &str, extra: &[&str]) {
    run(root, &[&["ticket", "create", title], extra].concat());
}

fn workspace() -> tempfile::TempDir {
    let directory = empty();
    let root = directory.path();
    create(root, "Checkout", &[]);
    create(root, "Cart", &["--parent", "checkout"]);
    create(root, "Old idea", &["--parent", "checkout"]);
    create(root, "Payment", &["--parent", "checkout"]);
    create(
        root,
        "Receipt",
        &["--parent", "checkout", "--depends-on", "payment"],
    );
    create(root, "Stuck", &["--status", "blocked"]);
    create(root, "Noted", &["--note", "Waiting for the logo"]);
    create(root, "Handed off", &[]);
    create(root, "Urgent", &["--priority", "high"]);
    run(root, &["ticket", "resolve", "cart", "Built"]);
    run(root, &["ticket", "resolve", "old-idea", "No", "--cancel"]);
    for ticket in ["noted", "handed-off"] {
        run(
            root,
            &["ticket", "update", ticket, "--status", "in_progress"],
        );
    }
    run(
        root,
        &[
            "handoff",
            "write",
            "## State\n\nThe form saves.\nMore detail.",
            "--ticket",
            "handed-off",
            "--outcome",
            "succeeded",
        ],
    );
    directory
}

#[test]
fn resume_without_a_ticket_prints_the_project() {
    let directory = workspace();

    let text = run(directory.path(), &["resume"]);

    assert_eq!(
        text,
        "\
acme-web  Acme Web
  goal: Sell anvils online.
  1 of 8 tickets done, 2 can start

in progress:
  handed-off  Handed off
    The form saves.
  noted  Noted
    Waiting for the logo

blocked:
  receipt  Receipt
    waits on: payment
  stuck  Stuck
    no blocker recorded

open features:
  checkout  Checkout
    1 of 3 done

next:
  high    urgent  Urgent
  medium  payment  Payment
    1 ticket waits on it
"
    );
}

#[test]
fn resume_without_a_ticket_gives_the_same_facts_as_json() {
    let directory = workspace();

    let view = json(directory.path(), &["resume"]);

    assert_eq!(view["project"]["slug"], "acme-web");
    assert_eq!(view["project"]["description"], "Sell anvils online.");
    assert_eq!(view["done"], 1);
    assert_eq!(view["total"], 8);
    assert_eq!(view["can_start"], 2);
    assert_eq!(slugs(&view["in_progress"]), ["handed-off", "noted"]);
    assert_eq!(view["in_progress"][0]["state"], "The form saves.");
    assert_eq!(slugs(&view["blocked"]), ["receipt", "stuck"]);
    assert_eq!(slugs(&view["blocked"][0]["blockers"]), ["payment"]);
    assert_eq!(view["blocked"][1]["blockers"], serde_json::json!([]));
    assert_eq!(slugs(&view["features"]), ["checkout"]);
    assert_eq!(view["features"][0]["done"], 1);
    assert_eq!(view["features"][0]["total"], 3);
    assert_eq!(slugs(&view["next"]), ["urgent", "payment"]);
    assert_eq!(view["next"][0]["waiting"], 0);
    assert_eq!(view["next"][1]["waiting"], 1);
}

#[test]
fn a_blocked_ticket_says_when_its_blockers_are_finished() {
    let directory = workspace();
    let root = directory.path();
    run(root, &["ticket", "update", "stuck", "--depends-on", "cart"]);

    let text = run(root, &["resume"]);

    assert!(
        text.contains("  stuck  Stuck\n    every blocker is finished\n"),
        "{text}"
    );
}

#[test]
fn an_empty_project_has_no_sections() {
    let directory = empty();

    assert_eq!(
        run(directory.path(), &["resume"]),
        "acme-web  Acme Web\n  goal: Sell anvils online.\n  no tickets\n"
    );
}

#[test]
fn a_long_section_is_cut_and_counts_the_rest() {
    let directory = empty();
    let root = directory.path();
    for number in 0..12 {
        create(root, &format!("Stuck {number}"), &["--status", "blocked"]);
    }

    let text = run(root, &["resume"]);

    assert_eq!(text.matches("no blocker recorded").count(), 10, "{text}");
    assert!(text.contains("\n  2 more\n"), "{text}");
    let view = json(root, &["resume"]);
    assert_eq!(view["blocked"].as_array().unwrap().len(), 12);
}

#[test]
fn resume_without_a_ticket_needs_a_project() {
    let directory = workspace();

    let output = folio(directory.path(), &["resume"]);

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn a_parent_shows_its_counts_and_the_next_children() {
    let directory = workspace();
    let root = directory.path();

    let full = run(root, &["resume", "checkout"]);
    assert!(full.contains("\nopen children (1 of 3 done):\n"), "{full}");
    assert!(
        full.contains("\nnext children:\n  medium  payment  Payment\n"),
        "{full}"
    );

    let compact = run(root, &["resume", "checkout", "--compact"]);
    assert!(
        compact.contains("## Open children (1 of 3 done)\n"),
        "{compact}"
    );
    assert!(
        compact.contains("## Next children\n- payment — medium, 1 ticket waits on it\n"),
        "{compact}"
    );

    let view = json(root, &["resume", "checkout"]);
    assert_eq!(view["children"], serde_json::json!({"done": 1, "total": 3}));
    assert_eq!(slugs(&view["next_children"]), ["payment"]);
}

#[test]
fn next_says_how_many_tickets_wait_when_priority_comes_from_them() {
    let directory = empty();
    let root = directory.path();
    create(root, "Base", &["--priority", "low"]);
    for title in ["First", "Second"] {
        create(root, title, &["--priority", "high", "--depends-on", "base"]);
    }
    create(root, "Plain", &[]);

    let text = run(root, &["resume"]);

    assert!(
        text.ends_with(
            "next:\n  low     base  Base\n    2 tickets wait on it\n  medium  plain  Plain\n"
        ),
        "{text}"
    );
}

#[test]
fn a_ticket_with_no_children_does_not_mention_them() {
    let directory = workspace();
    let root = directory.path();

    let full = run(root, &["resume", "urgent"]);
    assert!(!full.contains("children"), "{full}");
    let compact = run(root, &["resume", "urgent", "--compact"]);
    assert!(!compact.contains("## Open children"), "{compact}");
    assert!(!compact.contains("## Next children"), "{compact}");
    let view = json(root, &["resume", "urgent"]);
    assert!(view.get("children").is_none() && view.get("next_children").is_none());
}
