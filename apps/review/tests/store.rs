use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use chrono::{DateTime, TimeZone, Utc};
use folio_review::store::{Event, Store, StoreError};
use serde_json::value::RawValue;

fn fixed_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 25, 12, 0, 0).unwrap()
}

fn open(dir: &Path) -> (Store, PathBuf) {
    let path = dir.join("folio-review").join("rv1.ndjson");
    (Store::with_clock(&path, fixed_now), path)
}

fn event(key: &str, expected: u64) -> Event {
    Event {
        key: key.into(),
        actor: "agent_a".into(),
        action: "finding_submitted".into(),
        expected_revision: expected,
        payload: Some(RawValue::from_string(r#"{"claim":"x"}"#.into()).unwrap()),
        ..Event::default()
    }
}

fn append_raw(path: &Path, text: &str) {
    OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

#[test]
fn append_numbers_events_from_one() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = open(dir.path());

    let first = store.append(event("k1", 0)).unwrap();
    let second = store.append(event("k2", 1)).unwrap();

    assert_eq!(first.seq, 1);
    assert_eq!(second.seq, 2);
    assert_eq!(first.at, fixed_now());
    let log = store.read().unwrap();
    assert_eq!(log.events.len(), 2);
    assert_eq!(log.events[1].key, "k2");
    assert_eq!(log.revision(), 2);
    assert!(!log.truncated);
}

#[test]
fn read_of_a_missing_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = open(dir.path());

    let log = store.read().unwrap();

    assert!(log.events.is_empty());
    assert_eq!(log.revision(), 0);
}

#[test]
fn append_with_a_repeated_key_returns_the_original_and_appends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (store, path) = open(dir.path());
    let original = store.append(event("k1", 0)).unwrap();
    let before = fs::read(&path).unwrap();

    let again = store.append(event("k1", 0)).unwrap();

    assert_eq!(again.seq, original.seq);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn append_with_a_stale_revision_is_refused_and_the_file_does_not_change() {
    let dir = tempfile::tempdir().unwrap();
    let (store, path) = open(dir.path());
    store.append(event("k1", 0)).unwrap();
    store.append(event("k2", 1)).unwrap();
    let before = fs::read(&path).unwrap();

    let err = store.append(event("k3", 1)).unwrap_err();

    assert!(
        matches!(
            err,
            StoreError::Stale {
                expected: 1,
                current: 2
            }
        ),
        "{err}"
    );
    assert_eq!(
        err.to_string(),
        "the review is at revision 2, not 1. Read it again and resubmit"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn concurrent_appends_get_consecutive_seqs_and_lose_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (_, path) = open(dir.path());
    let path = Arc::new(path);
    let writers = 20u8;

    let handles: Vec<_> = (0..writers)
        .map(|i| {
            let path = Arc::clone(&path);
            thread::spawn(move || {
                let store = Store::open(path.as_path());
                let key = char::from(b'a' + i).to_string();
                loop {
                    let revision = store.read().unwrap().revision();
                    match store.append(event(&key, revision)) {
                        Err(StoreError::Stale { .. }) => continue,
                        result => return result.unwrap(),
                    }
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }

    let log = Store::open(path.as_path()).read().unwrap();
    let seqs: Vec<u64> = log.events.iter().map(|e| e.seq).collect();
    let keys: HashSet<&str> = log.events.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(seqs, (1..=u64::from(writers)).collect::<Vec<_>>());
    assert_eq!(keys.len(), usize::from(writers));
}

#[test]
fn read_ignores_a_truncated_last_line_and_reports_it() {
    let dir = tempfile::tempdir().unwrap();
    let (store, path) = open(dir.path());
    store.append(event("k1", 0)).unwrap();
    append_raw(&path, r#"{"seq":2,"idempotency_key":"k2","act"#);

    let log = store.read().unwrap();

    assert_eq!(log.events.len(), 1);
    assert!(log.truncated);
    assert_eq!(log.revision(), 1);
}

#[test]
fn append_after_a_truncated_line_drops_the_fragment() {
    let dir = tempfile::tempdir().unwrap();
    let (store, path) = open(dir.path());
    store.append(event("k1", 0)).unwrap();
    append_raw(&path, r#"{"seq":2,"idem"#);

    let appended = store.append(event("k2", 1)).unwrap();

    assert_eq!(appended.seq, 2);
    let log = store.read().unwrap();
    assert_eq!(log.events.len(), 2);
    assert!(!log.truncated);
}

#[test]
fn read_refuses_a_corrupt_line_before_the_end() {
    let dir = tempfile::tempdir().unwrap();
    let (store, path) = open(dir.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "not json\n{\"seq\":1}\n").unwrap();

    let err = store.read().unwrap_err();

    assert!(
        err.to_string()
            .starts_with("event 1 of the review file is not valid"),
        "{err}"
    );
}

#[test]
fn append_writes_the_go_line_format() {
    let dir = tempfile::tempdir().unwrap();
    let (store, path) = open(dir.path());

    store.append(event("k1", 0)).unwrap();

    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "{\"seq\":1,\"idempotency_key\":\"k1\",\"actor\":\"agent_a\",\"action\":\"finding_submitted\",\"expected_revision\":0,\"payload\":{\"claim\":\"x\"},\"at\":\"2026-11-25T12:00:00Z\"}\n"
    );
}
