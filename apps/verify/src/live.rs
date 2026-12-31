use std::fs::File;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use verify_events::{Check, Encoder, Event, EventType, Judgment, Outcome, Status};

use crate::check::Observer;
use crate::report::Report;

const WRITE_TIMEOUT: Duration = Duration::from_secs(1);

struct State {
    encoder: Option<Encoder<UnixStream>>,
    stream: Option<UnixStream>,
    dialed: bool,
    lost: bool,
}

pub struct Session {
    run_id: String,
    state: Mutex<State>,
}

impl Session {
    pub fn dial(path: &Path) -> Session {
        let session = Session::off();
        if let Ok(stream) = UnixStream::connect(path)
            && stream.set_write_timeout(Some(WRITE_TIMEOUT)).is_ok()
            && let Ok(writer) = stream.try_clone()
        {
            let mut state = session.state.lock().unwrap();
            state.encoder = Some(Encoder::new(writer));
            state.stream = Some(stream);
            state.dialed = true;
        }
        session
    }

    pub fn off() -> Session {
        Session {
            run_id: new_id(),
            state: Mutex::new(State {
                encoder: None,
                stream: None,
                dialed: false,
                lost: false,
            }),
        }
    }

    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    pub fn connected(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.dialed && !state.lost
    }

    pub fn start(&self, report: &Report, checks: &[Check]) {
        let mut event = self.event(EventType::RunStarted);
        event.repo = report.repo.clone();
        event.path = report.path.clone();
        event.goal = report.goal.clone();
        event.checks = checks.to_vec();
        self.send(event);
    }

    pub fn judged(&self, judgment: &Judgment) {
        let mut event = self.event(EventType::Judgment);
        event.judgment = Some(judgment.clone());
        self.send(event);
    }

    pub fn finish(&self, outcome: Outcome) {
        let mut event = self.event(EventType::RunFinished);
        event.failed = !matches!(outcome, Outcome::Passed | Outcome::Incomplete);
        event.outcome = Some(outcome);
        self.send(event);
        let mut state = self.state.lock().unwrap();
        state.encoder = None;
        if let Some(stream) = state.stream.take() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
    }

    fn event(&self, event_type: EventType) -> Event {
        Event::new(event_type, self.run_id.clone(), chrono::Utc::now())
    }

    fn send(&self, event: Event) {
        let mut state = self.state.lock().unwrap();
        let Some(encoder) = state.encoder.as_mut() else {
            return;
        };
        if encoder.encode(&event).is_err() {
            state.encoder = None;
            if let Some(stream) = state.stream.take() {
                let _ = stream.shutdown(std::net::Shutdown::Both);
            }
            state.lost = true;
        }
    }
}

impl Observer for Session {
    fn check_started(&self, check: &Check) {
        let mut event = self.event(EventType::CheckStarted);
        event.check = Some(Check {
            status: Status::Running,
            ..check.clone()
        });
        self.send(event);
    }

    fn check_finished(&self, check: &Check) {
        let mut event = self.event(EventType::CheckFinished);
        event.check = Some(check.clone());
        self.send(event);
    }
}

fn new_id() -> String {
    let mut bytes = [0u8; 8];
    let read = File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes));
    if read.is_err() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let seed = nanos as u64 ^ u64::from(std::process::id()).rotate_left(32);
        bytes = seed.to_be_bytes();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
