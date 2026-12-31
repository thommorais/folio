use std::sync::Mutex;
use std::time::Duration;

use folio_verify::capture::MAX_LOG;
use folio_verify::check::{Observer, initial, run};
use folio_verify::plan::{Status as Planned, Step};
use folio_verify::profile::Check as Kind;
use folio_verify::runner::Cancel;
use verify_events::{Check, Status};

fn step(check: Kind, status: Planned, argv: &[&str]) -> Step {
    Step {
        check,
        status,
        argv: argv.iter().map(|arg| arg.to_string()).collect(),
        source: String::new(),
        reason: String::new(),
        changed_only: false,
        file: String::new(),
        url: String::new(),
    }
}

#[test]
fn run_reports_measured_facts_per_step() {
    let dir = tempfile::tempdir().unwrap();
    let steps = vec![
        Step {
            source: "package.json".into(),
            ..step(Kind::Types, Planned::Pending, &["sh", "-c", "echo typed"])
        },
        Step {
            source: "biome.json".into(),
            changed_only: true,
            ..step(
                Kind::Lint,
                Planned::Pending,
                &["sh", "-c", "echo bad >&2; exit 2"],
            )
        },
        Step {
            reason: "--skip".into(),
            ..step(Kind::Test, Planned::Skipped, &[])
        },
        step(Kind::Ui, Planned::NotConfigured, &[]),
    ];

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(5),
        &Cancel::default(),
        None,
        None,
    );

    assert_eq!(got.len(), 4);
    let types = &got[0];
    assert_eq!(types.name, "types");
    assert_eq!(types.status, Status::Pass);
    assert_eq!(types.exit_code, Some(0));
    assert_eq!(types.output, "typed");
    assert_eq!(types.source, "package.json");
    assert_eq!(types.command, r#"sh -c "echo typed""#);
    assert_eq!(types.scope, "all");
    let lint = &got[1];
    assert_eq!(lint.status, Status::Fail);
    assert_eq!(lint.exit_code, Some(2));
    assert_eq!(lint.output, "bad");
    assert_eq!(lint.scope, "changed");
    assert_eq!(got[2].status, Status::Skipped);
    assert_eq!(got[2].exit_code, None);
    assert_eq!(got[2].reason, "--skip");
    assert_eq!(got[3].status, Status::NotConfigured);
    assert_eq!(got[3].exit_code, None);
}

#[test]
fn one_test_file_has_the_file_scope() {
    let dir = tempfile::tempdir().unwrap();
    let steps = vec![Step {
        file: "a_test.go".into(),
        ..step(Kind::Test, Planned::Pending, &["true"])
    }];

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(5),
        &Cancel::default(),
        None,
        None,
    );

    assert_eq!(got[0].scope, "file");
}

#[test]
fn lint_and_types_run_together_and_tests_run_alone() {
    let dir = tempfile::tempdir().unwrap();
    let steps = vec![
        step(
            Kind::Types,
            Planned::Pending,
            &[
                "sh",
                "-c",
                "touch types.started; while [ ! -f lint.started ]; do sleep 0.01; done",
            ],
        ),
        step(
            Kind::Lint,
            Planned::Pending,
            &[
                "sh",
                "-c",
                "touch lint.started; while [ ! -f types.started ]; do sleep 0.01; done",
            ],
        ),
        step(
            Kind::Test,
            Planned::Pending,
            &["sh", "-c", "[ -f types.started ] && [ -f lint.started ]"],
        ),
    ];

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(3),
        &Cancel::default(),
        None,
        None,
    );

    for c in &got {
        assert_eq!(c.status, Status::Pass, "{c:?}");
    }
}

#[derive(Default)]
struct Recorder(Mutex<Vec<String>>);

impl Observer for Recorder {
    fn check_started(&self, c: &Check) {
        self.0
            .lock()
            .unwrap()
            .push(format!("start {} {} {}", c.name, c.command, c.source));
    }

    fn check_finished(&self, c: &Check) {
        self.0
            .lock()
            .unwrap()
            .push(format!("finish {} {}", c.name, c.status));
    }
}

#[test]
fn run_tells_the_observer_about_each_check_that_runs() {
    let dir = tempfile::tempdir().unwrap();
    let steps = vec![
        Step {
            source: "Makefile".into(),
            ..step(Kind::Test, Planned::Pending, &["true"])
        },
        step(Kind::Ui, Planned::NotConfigured, &[]),
    ];
    let recorder = Recorder::default();

    run(
        dir.path(),
        &steps,
        Duration::from_secs(5),
        &Cancel::default(),
        Some(&recorder),
        None,
    );

    assert_eq!(
        *recorder.0.lock().unwrap(),
        vec!["start test true Makefile", "finish test pass"]
    );
}

#[test]
fn the_ui_step_runs_through_the_ui_runner_after_tests() {
    let dir = tempfile::tempdir().unwrap();
    let steps = vec![
        Step {
            url: "http://localhost:5173".into(),
            source: ".verify.yaml".into(),
            ..step(Kind::Ui, Planned::Pending, &["pnpm", "dev"])
        },
        step(
            Kind::Test,
            Planned::Pending,
            &["sh", "-c", "sleep 0.2; touch test.done"],
        ),
    ];
    let seen = Mutex::new(String::new());
    let done = dir.path().join("test.done");
    let ui = |s: &Step, _: &Cancel| {
        *seen.lock().unwrap() = s.url.clone();
        Check {
            name: "ui".into(),
            status: if done.exists() {
                Status::Pass
            } else {
                Status::Fail
            },
            ..Check::default()
        }
    };

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(3),
        &Cancel::default(),
        None,
        Some(&ui),
    );

    assert_eq!(*seen.lock().unwrap(), "http://localhost:5173");
    assert_eq!(got[0].status, Status::Pass);
    assert_eq!(got[0].source, ".verify.yaml");
    assert_eq!(got[0].scope, "all");
}

#[test]
fn the_ui_step_is_skipped_without_a_ui_runner() {
    let dir = tempfile::tempdir().unwrap();
    let steps = vec![step(Kind::Ui, Planned::Pending, &["pnpm", "dev"])];

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(1),
        &Cancel::default(),
        None,
        None,
    );

    assert_eq!(got[0].status, Status::Skipped);
    assert_eq!(got[0].reason, "the UI check is not available in this run");
}

#[test]
fn initial_lists_pending_steps_with_their_command() {
    let steps = vec![
        Step {
            source: "Makefile".into(),
            ..step(Kind::Test, Planned::Pending, &["make", "test"])
        },
        Step {
            reason: "--skip".into(),
            ..step(Kind::Lint, Planned::Skipped, &[])
        },
    ];

    let got = initial(&steps);

    assert_eq!(got[0].status, Status::Pending);
    assert_eq!(got[0].command, "make test");
    assert_eq!(got[0].source, "Makefile");
    assert_eq!(got[1].status, Status::Skipped);
    assert_eq!(got[1].reason, "--skip");
}

#[test]
fn a_very_long_failure_has_a_limited_log_and_says_what_was_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let steps = [step(
        Kind::Test,
        Planned::Pending,
        &[
            "sh",
            "-c",
            "echo 'a.ts(1,2): error TS1: early'; head -c 40000000 /dev/zero | tr '\\0' x; exit 1",
        ],
    )];

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(30),
        &Cancel::default(),
        None,
        None,
    );

    assert_eq!(got[0].exit_code, Some(1));
    assert_eq!(got[0].diagnostics[0].file, "a.ts");
    assert!(
        got[0]
            .diagnostics_note
            .contains("bytes in its middle were not read"),
        "{}",
        got[0].diagnostics_note
    );
    assert!(got[0].log.starts_with("a.ts"));
    assert!(got[0].log.len() < MAX_LOG + 100, "{}", got[0].log.len());
}

#[test]
fn json_that_was_read_is_left_out_of_the_output_and_kept_in_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let json = r#"[{"filePath":"/repo/a.js","messages":[{"ruleId":"no-var","severity":2,"message":"no var","line":3,"column":1}]}]"#;
    std::fs::write(dir.path().join("out.json"), json).unwrap();
    let steps = [step(
        Kind::Lint,
        Planned::Pending,
        &["sh", "-c", "cat out.json; echo; echo done; exit 1"],
    )];

    let got = run(
        dir.path(),
        &steps,
        Duration::from_secs(30),
        &Cancel::default(),
        None,
        None,
    );

    assert_eq!(got[0].exit_code, Some(1));
    assert_eq!(got[0].diagnostics[0].name, "no-var");
    assert_eq!(
        got[0].output,
        "… 1 line of JSON is read into the diagnostics\ndone"
    );
    assert!(got[0].output_cut);
    assert!(got[0].log.starts_with(json));
}
