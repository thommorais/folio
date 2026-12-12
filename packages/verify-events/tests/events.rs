use std::io::Cursor;
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::{TimeZone, Utc};
use verify_events::{
    Check, Decoder, Encoder, Event, EventType, Judgment, Review, Status, config_dir, socket_path,
};

static ENV: Mutex<()> = Mutex::new(());

fn encode_all(events: &[Event]) -> Vec<u8> {
    let mut wire = Vec::new();
    let mut encoder = Encoder::new(&mut wire);
    for event in events {
        encoder.encode(event).unwrap();
    }
    wire
}

#[test]
fn encode_writes_one_event_per_line_and_decodes_back() {
    let at = Utc.with_ymd_and_hms(2026, 10, 22, 12, 0, 0).unwrap();
    let sent = vec![
        Event {
            repo: "https://github.com/acme/app.git".into(),
            path: "apps/web".into(),
            goal: "make labels green".into(),
            checks: vec![
                Check {
                    name: "types".into(),
                    status: Status::Pending,
                    ..Check::default()
                },
                Check {
                    name: "ui".into(),
                    status: Status::NotConfigured,
                    ..Check::default()
                },
            ],
            ..Event::new(EventType::RunStarted, "r1", at)
        },
        Event {
            check: Some(Check {
                name: "types".into(),
                status: Status::Running,
                command: "pnpm run typecheck".into(),
                source: "package.json".into(),
                ..Check::default()
            }),
            ..Event::new(EventType::CheckStarted, "r1", at)
        },
        Event {
            check: Some(Check {
                name: "types".into(),
                status: Status::Fail,
                exit_code: Some(1),
                duration_ms: 900,
                output: "a\nb".into(),
                ..Check::default()
            }),
            ..Event::new(EventType::CheckFinished, "r1", at)
        },
        Event {
            judgment: Some(Judgment {
                kind: "ui".into(),
                verdict: "labels are green".into(),
                ..Judgment::default()
            }),
            ..Event::new(EventType::Judgment, "r1", at)
        },
        Event {
            failed: true,
            ..Event::new(EventType::RunFinished, "r1", at)
        },
    ];
    let wire = encode_all(&sent);
    let text = String::from_utf8(wire.clone()).unwrap();
    assert_eq!(text.matches('\n').count(), sent.len(), "{text}");

    let mut decoder = Decoder::new(Cursor::new(wire));
    for want in &sent {
        let got = decoder.decode().unwrap().unwrap();
        assert_eq!(&got, want);
    }
    assert!(decoder.decode().unwrap().is_none());
}

#[test]
fn decode_keeps_check_and_run_details() {
    let line = r#"{"type":"check_finished","run_id":"r1","at":"2026-10-22T12:00:00Z","check":{"name":"lint","status":"pass","command":"make lint","source":"Makefile","exit_code":0,"duration_ms":12,"output":"ok","scope":"changed"}}"#;
    let got = Decoder::new(Cursor::new(format!("{line}\n")))
        .decode()
        .unwrap()
        .unwrap();
    let check = got.check.unwrap();
    assert_eq!(check.name, "lint");
    assert_eq!(check.status, Status::Pass);
    assert_eq!(check.exit_code, Some(0));
    assert_eq!(check.duration_ms, 12);
    assert_eq!(check.scope, "changed");
    assert_eq!(check.source, "Makefile");
}

#[test]
fn decode_reads_a_last_line_without_a_newline() {
    let line = r#"{"type":"run_finished","run_id":"r1","at":"2026-10-22T12:00:00Z"}"#;
    let mut decoder = Decoder::new(Cursor::new(line));
    assert_eq!(
        decoder.decode().unwrap().unwrap().event_type,
        EventType::RunFinished
    );
    assert!(decoder.decode().unwrap().is_none());
}

#[test]
fn decode_rejects_an_unknown_type() {
    let err = Decoder::new(Cursor::new("{\"type\":\"surprise\",\"run_id\":\"r1\"}\n"))
        .decode()
        .unwrap_err();
    assert!(
        err.to_string().contains(r#"unknown event type "surprise""#),
        "{err}"
    );
}

#[test]
fn decode_reads_long_output() {
    let long = "x".repeat(200_000);
    let wire = encode_all(&[Event {
        check: Some(Check {
            name: "test".into(),
            status: Status::Fail,
            output: long.clone(),
            ..Check::default()
        }),
        ..Event::new(EventType::CheckFinished, "r1", Utc::now())
    }]);
    let got = Decoder::new(Cursor::new(wire)).decode().unwrap().unwrap();
    assert_eq!(got.check.unwrap().output, long);
}

#[test]
fn encode_matches_the_go_wire_format() {
    let at = Utc.with_ymd_and_hms(2026, 10, 22, 12, 0, 0).unwrap();
    let wire = encode_all(&[Event {
        check: Some(Check {
            name: "lint".into(),
            status: Status::Pending,
            ..Check::default()
        }),
        ..Event::new(EventType::CheckStarted, "r1", at)
    }]);
    assert_eq!(
        String::from_utf8(wire).unwrap(),
        "{\"type\":\"check_started\",\"run_id\":\"r1\",\"at\":\"2026-10-22T12:00:00Z\",\"check\":{\"name\":\"lint\",\"status\":\"pending\",\"exit_code\":null,\"duration_ms\":0,\"output\":\"\"}}\n"
    );
}

#[test]
fn a_review_event_round_trips() {
    let at = Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).unwrap();
    let sent = Event {
        review: Some(Review {
            id: "rv_1a2b".into(),
            repo: "git@github.com:thom/folio.git".into(),
            dir: "/src/folio".into(),
            goal: "gate the release".into(),
            status: "awaiting_human".into(),
        }),
        ..Event::new(EventType::ReviewChanged, "", at)
    };
    let got = Decoder::new(Cursor::new(encode_all(std::slice::from_ref(&sent))))
        .decode()
        .unwrap()
        .unwrap();
    assert_eq!(got, sent);
}

#[test]
fn config_dir_follows_the_desktop_config_dir() {
    let _guard = ENV.lock().unwrap();
    unsafe { std::env::set_var("FOLIO_DESKTOP_CONFIG_DIR", "/tmp/folio-desk") };
    assert_eq!(config_dir().unwrap(), PathBuf::from("/tmp/folio-desk"));
    assert_eq!(
        socket_path().unwrap(),
        PathBuf::from("/tmp/folio-desk/verify.sock")
    );
}

#[test]
fn config_dir_defaults_to_the_user_config_dir() {
    let _guard = ENV.lock().unwrap();
    unsafe { std::env::set_var("FOLIO_DESKTOP_CONFIG_DIR", "") };
    let Some(base) = dirs::config_dir() else {
        return;
    };
    assert_eq!(config_dir().unwrap(), base.join("folio-desktop"));
}
