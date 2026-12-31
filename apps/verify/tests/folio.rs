use std::cell::RefCell;
use std::io;

use folio_verify::folio::{Evidence, Logged, Ran, Target, body, keep_outputs, log};
use folio_verify::report::{Measured, Report};
use verify_events::{Check, Judgment, Status};

type Call = RefCell<(Vec<String>, String)>;

fn fake(result: io::Result<Ran>, call: &Call) -> impl Fn(&[String], &str) -> io::Result<Ran> + '_ {
    let result = RefCell::new(Some(result));
    move |argv: &[String], stdin: &str| {
        *call.borrow_mut() = (argv.to_vec(), stdin.to_string());
        result.borrow_mut().take().unwrap()
    }
}

fn ran(stdout: &str, stderr: &str, code: i32) -> io::Result<Ran> {
    Ok(Ran {
        stdout: stdout.into(),
        stderr: stderr.into(),
        code,
    })
}

fn evidence() -> Evidence {
    Evidence {
        run_id: "run1".into(),
        passed: 2,
        failed: 0,
        checks: "types=pass,lint=pass".into(),
        ran_at: None,
    }
}

fn ticket(id: &str) -> Target {
    Target {
        ticket: id.into(),
        ..Target::default()
    }
}

#[test]
fn log_writes_a_worklog_on_the_ticket() {
    let call = Call::default();
    let target = Target {
        project: "journ/folio/folio".into(),
        ..ticket("abc")
    };

    let note = log(
        &target,
        &evidence(),
        "body",
        &fake(ran("wl123\n", "", 0), &call),
    );

    assert_eq!(
        call.borrow().0,
        [
            "folio",
            "worklog",
            "write",
            "-",
            "--ticket",
            "abc",
            "--project",
            "journ/folio/folio",
            "--run-id",
            "run1",
            "--passed",
            "2",
            "--failed",
            "0",
            "--checks",
            "types=pass,lint=pass"
        ]
    );
    assert_eq!(call.borrow().1, "body");
    assert_eq!(note.id, "wl123");
    assert_eq!(
        note.note,
        "Wrote the run log to ticket abc as work log wl123."
    );
}

#[test]
fn log_writes_on_the_plan_without_a_project() {
    let call = Call::default();
    let target = Target {
        plan: "p1".into(),
        ..Target::default()
    };

    let note = log(
        &target,
        &evidence(),
        "body",
        &fake(ran("wl9\n", "", 0), &call),
    );

    assert_eq!(
        call.borrow().0,
        [
            "folio",
            "worklog",
            "write",
            "-",
            "--plan",
            "p1",
            "--run-id",
            "run1",
            "--passed",
            "2",
            "--failed",
            "0",
            "--checks",
            "types=pass,lint=pass"
        ]
    );
    assert_eq!(note.id, "wl9");
    assert_eq!(note.note, "Wrote the run log to plan p1 as work log wl9.");
}

#[test]
fn log_says_why_nothing_was_written() {
    for (result, want) in [
        (
            Err(io::Error::from(io::ErrorKind::NotFound)),
            "folio is not installed, so the run log was not written.",
        ),
        (
            ran("", "folio: not logged in", 2),
            "folio refused the command, so the run log was not written: folio: not logged in",
        ),
        (
            ran("", "folio: 404", 3),
            "folio did not find ticket abc, so the run log was not written.",
        ),
        (
            ran("", "folio: body is too long", 4),
            "folio refused the run log, so it was not written: folio: body is too long",
        ),
        (
            ran("", "folio: dial tcp: connection refused", 1),
            "folio is not available, so the run log was not written: folio: dial tcp: connection refused",
        ),
        (
            Err(io::Error::other("signal: killed")),
            "folio is not available, so the run log was not written: signal: killed",
        ),
    ] {
        let call = Call::default();
        assert_eq!(
            log(&ticket("abc"), &evidence(), "body", &fake(result, &call)),
            Logged {
                id: String::new(),
                note: want.into()
            }
        );
    }
}

#[test]
fn a_target_is_set_by_a_ticket_or_a_plan() {
    assert!(!Target::default().is_set());
    assert!(ticket("a").is_set());
    assert!(
        Target {
            plan: "p".into(),
            ..Target::default()
        }
        .is_set()
    );
}

fn check(name: &str, status: Status) -> Check {
    Check {
        name: name.into(),
        status,
        ..Check::default()
    }
}

#[test]
fn the_body_summarises_the_run() {
    let r = Report {
        repo: "git@github.com:thom/folio.git".into(),
        path: "apps/web".into(),
        goal: "add login".into(),
        measured: Measured {
            checks: vec![
                Check {
                    command: "pnpm lint".into(),
                    source: "package.json".into(),
                    exit_code: Some(0),
                    duration_ms: 1200,
                    ..check("lint", Status::Pass)
                },
                Check {
                    command: "pnpm test".into(),
                    source: "package.json".into(),
                    exit_code: Some(1),
                    duration_ms: 340,
                    ..check("test", Status::Fail)
                },
                check("security", Status::NotConfigured),
                Check {
                    reason: "node is not installed".into(),
                    ..check("ui", Status::Skipped)
                },
            ],
        },
        judgment: vec![
            Judgment {
                kind: "failure".into(),
                check: "test".into(),
                verdict: "One test fails.".into(),
                ..Judgment::default()
            },
            Judgment {
                kind: "ui".into(),
                check: "ui".into(),
                verdict: "The form shows.".into(),
                evidence: "/cache/a.png".into(),
                ..Judgment::default()
            },
        ],
        ..Report::default()
    };

    let text = body(&r);

    for want in [
        "## folio-verify: 1 check failed",
        "- Goal: add login",
        "- Repo: `git@github.com:thom/folio.git` `apps/web`",
        "- pass `lint`: `pnpm lint` (package.json), 1.2s",
        "- fail `test`: `pnpm test` (package.json), exit 1, 340ms",
        "- not configured `security`",
        "- skipped `ui`: node is not installed",
        "## Judgment",
        "- failure, test: One test fails.",
        "- ui, ui: The form shows. Evidence: `/cache/a.png`",
    ] {
        assert!(text.contains(want), "missing {want:?}:\n{text}");
    }
}

#[test]
fn the_body_headline_counts_failures() {
    let quiet = Report {
        repo: "r".into(),
        measured: Measured {
            checks: vec![Check {
                exit_code: Some(0),
                ..check("lint", Status::Pass)
            }],
        },
        ..Report::default()
    };
    let text = body(&quiet);
    assert!(
        text.starts_with("## folio-verify: no check failed\n"),
        "{text}"
    );
    assert!(!text.contains("Judgment") && !text.contains("Goal"));

    let loud = Report {
        measured: Measured {
            checks: vec![check("lint", Status::Fail), check("test", Status::Fail)],
        },
        ..Report::default()
    };
    assert!(body(&loud).starts_with("## folio-verify: 2 checks failed\n"));
}

#[test]
fn the_body_names_the_package_of_each_check() {
    let r = Report {
        repo: "r".into(),
        measured: Measured {
            checks: vec![
                Check {
                    package: "packages/ui".into(),
                    command: "make test".into(),
                    source: "Makefile".into(),
                    exit_code: Some(0),
                    ..check("test", Status::Pass)
                },
                Check {
                    package: "packages/ui".into(),
                    ..check("security", Status::NotConfigured)
                },
            ],
        },
        judgment: vec![Judgment {
            kind: "failure".into(),
            check: "test".into(),
            package: "packages/ui".into(),
            verdict: "v".into(),
            ..Judgment::default()
        }],
        ..Report::default()
    };

    let text = body(&r);

    for want in [
        "- pass `test` in `packages/ui`: `make test` (Makefile), 0ms",
        "- not configured `security` in `packages/ui`",
        "- failure, test in packages/ui: v",
    ] {
        assert!(text.contains(want), "missing {want:?}:\n{text}");
    }
}

#[test]
fn evidence_names_the_checks_a_run_covered() {
    let check = |name: &str, package: &str, status| Check {
        name: name.into(),
        package: package.into(),
        status,
        ..Check::default()
    };
    let covered = |checks: Vec<Check>| {
        let report = Report {
            measured: Measured { checks },
            ..Report::default()
        };
        Evidence::of(&report, "run1").checks
    };

    assert_eq!(
        covered(vec![
            check("types", "", Status::Pass),
            check("test", "", Status::Pass),
            check("ui", "", Status::NotConfigured),
            check("types", "apps/web", Status::NotConfigured),
            check("test", "apps/web", Status::Fail),
        ]),
        "types=pass,test=fail,ui=not_configured"
    );
    assert_eq!(
        covered(vec![Check {
            reason: "--skip".into(),
            ..check("lint", "", Status::Skipped)
        }]),
        ""
    );
    let file = |status| Check {
        scope: "file".into(),
        ..check("test", "", status)
    };
    assert_eq!(covered(vec![file(Status::Pass)]), "");
    assert_eq!(covered(vec![file(Status::Fail)]), "test=fail");
}

fn failed(package: &str, name: &str, log: &str) -> Check {
    Check {
        package: package.into(),
        log: log.into(),
        output: "tail".into(),
        ..check(name, Status::Fail)
    }
}

#[test]
fn the_complete_output_of_each_failed_check_is_kept_with_the_log() {
    let calls = RefCell::new(Vec::new());
    let target = Target {
        project: "folio".into(),
        ..ticket("abc")
    };
    let checks = [
        failed("apps/cli", "test", "complete"),
        failed("", "ui", ""),
        check("lint", Status::Pass),
        check("types", Status::Skipped),
    ];

    let notes = keep_outputs(&target, "wl1", &checks, &|argv, stdin| {
        calls.borrow_mut().push((argv.to_vec(), stdin.to_string()));
        ran(r#"{"cut":false,"redacted":0}"#, "", 0)
    });

    let calls = calls.into_inner();
    assert_eq!(
        calls[0].0,
        [
            "folio",
            "worklog",
            "attach",
            "wl1",
            "-",
            "--check",
            "apps/cli:test",
            "--json",
            "--project",
            "folio"
        ]
    );
    assert_eq!(calls[0].1, "complete");
    assert_eq!(
        (calls[1].0[6].as_str(), calls[1].1.as_str()),
        ("ui", "tail")
    );
    assert_eq!(calls.len(), 2);
    assert_eq!(
        notes,
        ["Kept the complete output of 2 failed checks with the work log."]
    );
}

#[test]
fn the_report_says_when_an_output_was_cut_changed_or_not_kept() {
    let keep = |result: fn() -> io::Result<Ran>| {
        keep_outputs(
            &ticket("abc"),
            "wl1",
            &[failed("", "test", "x")],
            &|_, _| result(),
        )
    };

    assert_eq!(
        keep(|| ran(r#"{"cut":true,"redacted":3}"#, "", 0)),
        [
            "Kept the output of 1 failed check with the work log.",
            "The kept output of test was cut to 2 MB. Its middle is left out.",
            "Replaced 3 possible secrets in the kept output. Other secrets can remain.",
        ]
    );
    assert_eq!(
        keep(|| ran("", "error: unrecognized subcommand 'attach'", 2)),
        [
            "The complete output of test was not kept: this folio does not support it. Install the current folio."
        ]
    );
    assert_eq!(
        keep(|| ran("", "storage error: disk full", 1)),
        ["The complete output of test was not kept: storage error: disk full"]
    );
    assert_eq!(
        keep(|| Err(io::Error::other("signal: killed"))),
        ["The complete output of test was not kept: signal: killed"]
    );
}

#[test]
fn without_a_work_log_no_output_is_kept() {
    let refuse = |_: &[String], _: &str| -> io::Result<Ran> { panic!("nothing to attach to") };

    assert_eq!(
        keep_outputs(&ticket("abc"), "", &[failed("", "test", "x")], &refuse),
        ["The complete output of 1 failed check was not kept, because there is no work log."]
    );
    assert!(keep_outputs(&ticket("abc"), "", &[check("test", Status::Pass)], &refuse).is_empty());
}
