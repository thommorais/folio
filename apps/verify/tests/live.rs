use std::io::BufReader;
use std::os::unix::net::UnixListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use folio_verify::check::Observer;
use folio_verify::live::Session;
use folio_verify::report::Report;
use verify_events::{Check, Decoder, Event, EventType, Outcome, Status, zero_time};

fn socket() -> (tempfile::TempDir, std::path::PathBuf, UnixListener) {
    let dir = tempfile::Builder::new()
        .prefix("fv")
        .tempdir_in("/tmp")
        .unwrap();
    let path = dir.path().join("verify.sock");
    let listener = UnixListener::bind(&path).unwrap();
    (dir, path, listener)
}

fn received(listener: UnixListener) -> mpsc::Receiver<Vec<Event>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let Ok((conn, _)) = listener.accept() else {
            let _ = sender.send(Vec::new());
            return;
        };
        let mut decoder = Decoder::new(BufReader::new(conn));
        let mut got = Vec::new();
        while let Ok(Some(event)) = decoder.decode() {
            got.push(event);
        }
        let _ = sender.send(got);
    });
    receiver
}

fn check(name: &str, status: Status) -> Check {
    Check {
        name: name.into(),
        status,
        ..Check::default()
    }
}

#[test]
fn a_session_streams_a_run() {
    let (_dir, path, listener) = socket();
    let got = received(listener);

    let session = Session::dial(&path);
    session.start(
        &Report {
            repo: "repo".into(),
            path: "apps/web".into(),
            goal: "green labels".into(),
            ..Report::default()
        },
        &[
            check("types", Status::Pending),
            check("ui", Status::NotConfigured),
        ],
    );
    session.check_started(&Check {
        command: "tsc".into(),
        ..check("types", Status::Pending)
    });
    session.check_finished(&check("types", Status::Pass));
    session.finish(Outcome::Passed);
    assert!(session.connected());

    let run = got
        .recv_timeout(Duration::from_secs(2))
        .expect("the desktop received nothing");
    let types: Vec<EventType> = run.iter().map(|e| e.event_type).collect();
    assert_eq!(
        types,
        [
            EventType::RunStarted,
            EventType::CheckStarted,
            EventType::CheckFinished,
            EventType::RunFinished
        ]
    );
    for event in &run {
        assert_eq!(event.run_id, run[0].run_id);
        assert_eq!(event.run_id.len(), 16);
        assert_ne!(event.at, zero_time());
    }
    assert_eq!(run[0].goal, "green labels");
    assert_eq!(run[0].path, "apps/web");
    assert_eq!(run[0].checks.len(), 2);
    let started = run[1].check.as_ref().unwrap();
    assert_eq!(started.status, Status::Running);
    assert_eq!(started.command, "tsc");
}

#[test]
fn no_desktop_means_not_connected_and_no_errors() {
    let session = Session::dial(&std::env::temp_dir().join("folio-verify-no-desktop.sock"));

    session.start(&Report::default(), &[]);
    session.check_started(&check("types", Status::Pending));
    session.finish(Outcome::Failed);

    assert!(!session.connected());
}

#[test]
fn an_off_session_is_not_connected() {
    let session = Session::off();

    session.finish(Outcome::Passed);

    assert!(!session.connected());
    assert_eq!(session.run_id().len(), 16);
}

#[test]
fn a_desktop_that_goes_away_stops_the_stream() {
    let (_dir, path, listener) = socket();
    let (accepted, conn) = mpsc::channel();
    thread::spawn(move || {
        let _ = accepted.send(listener.accept().map(|(conn, _)| conn));
    });
    let session = Session::dial(&path);
    session.start(&Report::default(), &[]);
    drop(conn.recv().unwrap());

    let (done, finished) = mpsc::channel();
    let sender = thread::spawn(move || {
        for _ in 0..50 {
            session.check_finished(&Check {
                output: "x".repeat(64 << 10),
                ..check("test", Status::Pass)
            });
        }
        session.finish(Outcome::Passed);
        let _ = done.send(session.connected());
    });

    let connected = finished
        .recv_timeout(Duration::from_secs(5))
        .expect("sending to a closed desktop blocked");
    assert!(!connected);
    sender.join().unwrap();
}
