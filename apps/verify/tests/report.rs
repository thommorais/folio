use folio_verify::report::{Desktop, Measured, Report, duration};
use serde_json::Value;
use verify_events::{Check, Judgment, Status};

fn sample() -> Report {
    Report {
        repo: "https://github.com/acme/app.git".into(),
        goal: "make labels green".into(),
        measured: Measured {
            checks: vec![
                Check {
                    name: "types".into(),
                    status: Status::Pass,
                    command: "pnpm run typecheck".into(),
                    source: "package.json".into(),
                    exit_code: Some(0),
                    duration_ms: 1200,
                    scope: "all".into(),
                    ..Check::default()
                },
                Check {
                    name: "lint".into(),
                    status: Status::Fail,
                    command: "pnpm exec biome lint src/a.tsx".into(),
                    source: "biome.json".into(),
                    exit_code: Some(1),
                    duration_ms: 300,
                    output: "src/a.tsx:3 unused import".into(),
                    scope: "changed".into(),
                    ..Check::default()
                },
                Check {
                    name: "ui".into(),
                    status: Status::NotConfigured,
                    ..Check::default()
                },
            ],
        },
        ..Report::default()
    }
}

#[test]
fn json_keeps_measured_and_judgment_apart() {
    let decoded: Value = serde_json::from_str(&sample().json()).unwrap();

    assert!(decoded["measured"]["checks"].is_array());
    assert_eq!(decoded["judgment"], serde_json::json!([]));
    assert_eq!(decoded["stacks"], serde_json::json!([]));
    assert_eq!(decoded["changed_files"], serde_json::json!([]));
    let ui = &decoded["measured"]["checks"][2];
    assert!(ui["exit_code"].is_null());
    assert_eq!(ui["status"], "not_configured");
    assert!(decoded.get("desktop").is_none() && decoded.get("notes").is_none());
}

#[test]
fn json_keys_follow_the_go_order_with_two_space_indent() {
    let json = Report {
        repo: "r".into(),
        path: "apps/web".into(),
        ..Report::default()
    }
    .json();

    assert_eq!(
        json,
        "{\n  \"repo\": \"r\",\n  \"path\": \"apps/web\",\n  \"goal\": \"\",\n  \"stacks\": [],\n  \"changed_files\": [],\n  \"outcome\": \"incomplete\",\n  \"complete\": false,\n  \"measured\": {\n    \"checks\": []\n  },\n  \"judgment\": []\n}"
    );
}

#[test]
fn failed_when_any_check_fails() {
    let mut r = sample();
    assert!(r.failed());

    r.measured.checks[1].status = Status::Pass;

    assert!(!r.failed());
}

#[test]
fn text_shows_each_check_and_failing_output() {
    let text = sample().text();

    for want in [
        "make labels green",
        "pass  types  pnpm run typecheck  (package.json)  1.2s",
        "fail  lint   pnpm exec biome lint src/a.tsx  (biome.json)  300ms  changed files only",
        "      src/a.tsx:3 unused import",
        "--    ui     not configured",
    ] {
        assert!(text.contains(want), "missing {want:?}:\n{text}");
    }
}

#[test]
fn text_groups_checks_by_package() {
    let mut r = sample();
    r.measured.checks.push(Check {
        name: "test".into(),
        package: "apps/web".into(),
        status: Status::Skipped,
        reason: "--skip".into(),
        ..Check::default()
    });

    let text = r.text();

    assert!(text.contains("\n\n.\npass  types"), "{text}");
    assert!(
        text.contains("\napps/web\n--    test   skipped: --skip\n"),
        "{text}"
    );
}

#[test]
fn text_says_whether_the_desktop_received_the_run() {
    let mut r = sample();
    assert!(!r.text().contains("desktop"));

    r.desktop = Some(Desktop {
        connected: true,
        reason: String::new(),
        ..Desktop::default()
    });
    assert!(
        r.text()
            .contains("\ndesktop: streamed to the folio desktop app\n")
    );

    r.desktop = Some(Desktop {
        connected: false,
        reason: "no desktop listening at /x/verify.sock".into(),
        ..Desktop::default()
    });
    assert!(
        r.text()
            .contains("\ndesktop: not connected, no desktop listening at /x/verify.sock\n")
    );
}

#[test]
fn text_shows_the_evidence_of_a_judgment() {
    let r = Report {
        repo: "app".into(),
        judgment: vec![Judgment {
            kind: "proposal".into(),
            check: "lint".into(),
            verdict: "The repo uses eslint.".into(),
            lines: vec!["checks:".into()],
            evidence: "package.json:3".into(),
            ..Judgment::default()
        }],
        ..Report::default()
    };

    let text = r.text();

    for want in [
        "judgment (proposal, lint): The repo uses eslint.",
        "      checks:",
        "      evidence: package.json:3",
    ] {
        assert!(text.contains(want), "missing {want:?}:\n{text}");
    }
}

#[test]
fn compact_gives_detail_only_for_failures() {
    let mut r = sample();
    r.measured.checks.extend([
        Check {
            name: "test".into(),
            package: "apps/web".into(),
            status: Status::Pass,
            command: "pnpm run test".into(),
            exit_code: Some(0),
            output: "42 tests passed".into(),
            ..Check::default()
        },
        Check {
            name: "security".into(),
            package: "apps/web".into(),
            status: Status::Skipped,
            reason: "--skip".into(),
            ..Check::default()
        },
    ]);
    r.notes = vec!["a note".into()];

    let raw = r.compact();
    let decoded: Value = serde_json::from_str(&raw).unwrap();

    assert_eq!(decoded["failed"], true);
    assert_eq!(
        decoded["passed"],
        serde_json::json!(["types", "apps/web:test"])
    );
    assert_eq!(decoded["not_configured"], serde_json::json!(["ui"]));
    assert_eq!(decoded["failures"].as_array().unwrap().len(), 1);
    assert_eq!(
        decoded["failures"][0]["output"],
        "src/a.tsx:3 unused import"
    );
    assert_eq!(
        decoded["failures"][0]["command"],
        "pnpm exec biome lint src/a.tsx"
    );
    assert_eq!(
        decoded["skipped"],
        serde_json::json!([{"check": "apps/web:security", "reason": "--skip"}])
    );
    assert_eq!(decoded["notes"], serde_json::json!(["a note"]));
    for gone in ["42 tests passed", "make labels green", "github.com", "\n"] {
        assert!(!raw.contains(gone), "compact report holds {gone:?}: {raw}");
    }
}

#[test]
fn compact_leaves_out_empty_lists() {
    let r = Report {
        measured: Measured {
            checks: vec![Check {
                name: "lint".into(),
                status: Status::Pass,
                ..Check::default()
            }],
        },
        ..Report::default()
    };

    assert_eq!(
        r.compact(),
        r#"{"outcome":"incomplete","failed":false,"passed":["lint"],"complete":false}"#
    );
}

#[test]
fn compact_names_the_run_only_when_the_desktop_received_it() {
    let report = |connected| Report {
        desktop: Some(Desktop {
            connected,
            run_id: "r1".into(),
            ..Desktop::default()
        }),
        ..Report::default()
    };

    assert_eq!(
        report(true).compact(),
        r#"{"run_id":"r1","outcome":"incomplete","failed":false,"complete":false}"#
    );
    assert_eq!(
        report(false).compact(),
        r#"{"outcome":"incomplete","failed":false,"complete":false}"#
    );
}

#[test]
fn durations_switch_to_seconds_at_one_second() {
    assert_eq!(duration(999), "999ms");
    assert_eq!(duration(1000), "1.0s");
    assert_eq!(duration(1250), "1.2s");
}
