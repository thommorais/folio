use std::fs::{self, Permissions};
use std::io::{self, BufReader};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, Utc};
use verify_events::{Check, Decoder, Event, EventType, Judgment, Status};

use crate::verify::{VerifyCheck, VerifyRun, label};

const KEPT_RUNS: usize = 50;

struct LiveRun {
    id: String,
    repo: String,
    goal: String,
    status: &'static str,
    started_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    checks: Vec<Check>,
    judgments: Vec<Judgment>,
}

#[derive(Clone, Debug)]
pub struct WaitingReview {
    pub id: String,
    pub repo: String,
    pub dir: String,
    pub goal: String,
    pub at: DateTime<Utc>,
}

#[derive(Default)]
struct Records {
    runs: Vec<LiveRun>,
    reviews: Vec<WaitingReview>,
}

#[derive(Default)]
pub struct Feed {
    records: Mutex<Records>,
}

impl Feed {
    pub fn runs(&self) -> Vec<VerifyRun> {
        self.records().runs.iter().map(LiveRun::view).collect()
    }

    pub fn reviews(&self) -> Vec<WaitingReview> {
        let mut reviews = self.records().reviews.clone();
        reviews.sort_by_key(|review| std::cmp::Reverse(review.at));
        reviews
    }

    fn records(&self) -> MutexGuard<'_, Records> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn apply(&self, event: &Event) -> bool {
        let mut records = self.records();
        match event.event_type {
            EventType::ReviewChanged => return records.apply_review(event),
            EventType::RunStarted => {
                records.runs.retain(|run| run.id != event.run_id);
                records.runs.insert(0, LiveRun::start(event));
                records.runs.truncate(KEPT_RUNS);
                return true;
            }
            _ => {}
        }
        let Some(run) = records.runs.iter_mut().find(|run| run.id == event.run_id) else {
            return false;
        };
        run.apply(event);
        true
    }

    fn lose(&self, id: &str, at: DateTime<Utc>) {
        if let Some(run) = self.records().runs.iter_mut().find(|run| run.id == id) {
            run.status = "lost";
            run.finished_at = Some(at);
        }
    }
}

impl Records {
    fn apply_review(&mut self, event: &Event) -> bool {
        let Some(review) = &event.review else {
            return false;
        };
        let before = self.reviews.len();
        self.reviews.retain(|held| held.id != review.id);
        let held = self.reviews.len() < before;
        let waiting = matches!(review.status.as_str(), "awaiting_human" | "needs_human");
        if waiting {
            self.reviews.push(WaitingReview {
                id: review.id.clone(),
                repo: repo_name(&review.repo),
                dir: review.dir.clone(),
                goal: review.goal.clone(),
                at: event.at,
            });
        }
        held || waiting
    }
}

impl LiveRun {
    fn start(event: &Event) -> Self {
        Self {
            id: event.run_id.clone(),
            repo: repo_name(&event.repo),
            goal: event.goal.clone(),
            status: "running",
            started_at: event.at,
            finished_at: None,
            checks: event.checks.clone(),
            judgments: Vec::new(),
        }
    }

    fn apply(&mut self, event: &Event) {
        if let Some(check) = &event.check {
            let known = self
                .checks
                .iter_mut()
                .find(|item| item.name == check.name && item.package == check.package);
            match known {
                Some(item) => *item = check.clone(),
                None => self.checks.push(check.clone()),
            }
        }
        self.judgments.extend(event.judgment.clone());
        if event.event_type == EventType::RunFinished {
            self.status = match event.outcome {
                Some(outcome) => outcome.as_str(),
                None if event.failed => "failed",
                None => "passed",
            };
            self.finished_at = Some(event.at);
        }
    }

    fn view(&self) -> VerifyRun {
        let mut view = VerifyRun {
            id: self.id.clone(),
            goal: self.goal.clone(),
            repo: self.repo.clone(),
            status: self.status.to_string(),
            started_at: self.started_at,
            finished_at: self.finished_at,
            checks: Vec::new(),
            judgments: self
                .judgments
                .iter()
                .map(|judgment| {
                    if judgment.check.is_empty() {
                        judgment.verdict.clone()
                    } else {
                        let name = label(&judgment.package, &judgment.check);
                        format!("{name}: {}", judgment.verdict)
                    }
                })
                .collect(),
            not_configured: Vec::new(),
            skipped: Vec::new(),
        };
        for check in &self.checks {
            let name = label(&check.package, &check.name);
            match check.status {
                Status::NotConfigured => view.not_configured.push(name),
                Status::Skipped if check.reason.is_empty() => view.skipped.push(name),
                Status::Skipped => view.skipped.push(format!("{name} ({})", check.reason)),
                status => view.checks.push(VerifyCheck {
                    name,
                    command: check.command.clone(),
                    source: check.source.clone(),
                    status: match status {
                        Status::Pending | Status::Running if self.status == "lost" => "unfinished",
                        status => status.as_str(),
                    }
                    .to_string(),
                    output: check.output.clone(),
                    duration_ms: u64::try_from(check.duration_ms).ok().filter(|ms| *ms > 0),
                }),
            }
        }
        view
    }
}

fn repo_name(key: &str) -> String {
    let key = key.trim_end_matches('/').trim_end_matches(".git");
    key.rsplit(['/', ':']).next().unwrap_or(key).to_string()
}

pub fn listen(
    path: &Path,
    feed: Arc<Feed>,
    changed: impl Fn() + Send + Sync + 'static,
) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    if UnixStream::connect(path).is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            format!("another folio desktop is listening at {}", path.display()),
        ));
    }
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_socket()) {
        fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, Permissions::from_mode(0o600))?;
    let changed = Arc::new(changed);
    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let feed = feed.clone();
                    let changed = changed.clone();
                    thread::spawn(move || receive(stream, &feed, changed.as_ref()));
                }
                Err(_) => thread::sleep(Duration::from_millis(100)),
            }
        }
    });
    Ok(())
}

fn receive(stream: UnixStream, feed: &Feed, changed: &(impl Fn() + ?Sized)) {
    let mut open: Vec<String> = Vec::new();
    let mut decoder = Decoder::new(BufReader::new(stream));
    while let Ok(Some(event)) = decoder.decode() {
        match event.event_type {
            EventType::RunStarted => open.push(event.run_id.clone()),
            EventType::RunFinished => open.retain(|id| *id != event.run_id),
            _ => {}
        }
        if feed.apply(&event) {
            changed();
        }
    }
    for id in &open {
        feed.lose(id, Utc::now());
        changed();
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use std::sync::mpsc::{Receiver, channel};
    use std::time::Duration;

    use chrono::{DateTime, TimeZone, Utc};
    use verify_events::{Check, Encoder, Event, EventType, Judgment, Outcome, Review, Status};

    use super::{Feed, listen};

    fn at(second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 22, 12, 0, second).unwrap()
    }

    fn check(package: &str, name: &str, status: Status) -> Check {
        Check {
            package: package.to_string(),
            name: name.to_string(),
            status,
            ..Check::default()
        }
    }

    fn started(id: &str, second: u32) -> Event {
        let mut event = Event::new(EventType::RunStarted, id, at(second));
        event.repo = "git@github.com:work/acme.git".to_string();
        event.goal = "green labels".to_string();
        event.checks = vec![
            check("", "types", Status::Pending),
            check("web", "test", Status::Pending),
            check("", "ui", Status::NotConfigured),
        ];
        event
    }

    fn finished_check(id: &str, check: Check) -> Event {
        let mut event = Event::new(EventType::CheckFinished, id, at(5));
        event.check = Some(check);
        event
    }

    fn review(status: &str) -> Event {
        let mut event = Event::new(EventType::ReviewChanged, "", at(9));
        event.review = Some(Review {
            id: "rv_1".to_string(),
            repo: "/work/acme".to_string(),
            dir: "/work/acme".to_string(),
            goal: "labels".to_string(),
            status: status.to_string(),
        });
        event
    }

    #[test]
    fn follows_a_run_until_it_finishes() {
        let feed = Feed::default();
        assert!(feed.apply(&started("r1", 0)));
        let run = &feed.runs()[0];
        assert_eq!(
            (run.status.as_str(), run.repo.as_str()),
            ("running", "acme")
        );
        assert_eq!(run.not_configured, ["ui"]);
        let names: Vec<_> = run.checks.iter().map(|check| check.name.as_str()).collect();
        assert_eq!(names, ["types", "web:test"]);

        feed.apply(&finished_check(
            "r1",
            Check {
                output: "boom".to_string(),
                duration_ms: 1200,
                ..check("web", "test", Status::Fail)
            },
        ));
        feed.apply(&finished_check(
            "r1",
            Check {
                reason: "no server".to_string(),
                ..check("", "ui", Status::Skipped)
            },
        ));
        let mut judged = Event::new(EventType::Judgment, "r1", at(6));
        judged.judgment = Some(Judgment {
            check: "test".to_string(),
            package: "web".to_string(),
            verdict: "A label is red.".to_string(),
            ..Judgment::default()
        });
        feed.apply(&judged);
        let mut finished = Event::new(EventType::RunFinished, "r1", at(7));
        finished.failed = true;
        feed.apply(&finished);

        let run = &feed.runs()[0];
        assert_eq!(run.status, "failed");
        assert_eq!(run.finished_at, Some(at(7)));
        assert_eq!(run.checks[1].status, "fail");
        assert_eq!(run.checks[1].output, "boom");
        assert_eq!(run.checks[1].duration_ms, Some(1200));
        assert_eq!(run.checks[0].duration_ms, None);
        assert_eq!(run.skipped, ["ui (no server)"]);
        assert!(run.not_configured.is_empty());
        assert_eq!(run.judgments, ["web:test: A label is red."]);
    }

    #[test]
    fn shows_the_outcome_that_verify_gives() {
        let feed = Feed::default();
        for (outcome, status) in [
            (Some(Outcome::Incomplete), "incomplete"),
            (Some(Outcome::Cancelled), "cancelled"),
            (Some(Outcome::Error), "error"),
            (None, "passed"),
        ] {
            feed.apply(&Event::new(EventType::RunStarted, "r1", at(0)));
            let mut finished = Event::new(EventType::RunFinished, "r1", at(1));
            finished.outcome = outcome;
            feed.apply(&finished);

            assert_eq!(feed.runs()[0].status, status);
        }
    }

    #[test]
    fn ignores_a_run_it_did_not_see_start() {
        let feed = Feed::default();
        assert!(!feed.apply(&finished_check("r9", check("", "test", Status::Pass))));
        assert!(feed.runs().is_empty());
    }

    #[test]
    fn keeps_the_newest_fifty_runs() {
        let feed = Feed::default();
        for number in 0..55 {
            feed.apply(&started(&format!("r{number}"), number));
        }
        let runs = feed.runs();
        assert_eq!(runs.len(), 50);
        assert_eq!(runs[0].id, "r54");
    }

    #[test]
    fn holds_a_review_only_while_it_waits_for_the_human() {
        let feed = Feed::default();
        assert!(!feed.apply(&review("in_progress")));
        assert!(feed.apply(&review("awaiting_human")));
        assert!(feed.apply(&review("needs_human")));
        let reviews = feed.reviews();
        assert_eq!(reviews.len(), 1);
        assert_eq!((reviews[0].repo.as_str(), reviews[0].at), ("acme", at(9)));
        assert!(feed.apply(&review("accepted")));
        assert!(feed.reviews().is_empty());
    }

    fn wait(changes: &Receiver<()>, done: impl Fn() -> bool) {
        while !done() {
            changes
                .recv_timeout(Duration::from_secs(5))
                .expect("the feed did not change");
        }
    }

    #[test]
    fn receives_events_and_marks_a_dropped_run_as_lost() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("config/verify.sock");
        let feed = Arc::new(Feed::default());
        let (sender, changes) = channel();
        listen(&path, feed.clone(), move || {
            let _ = sender.send(());
        })
        .unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);

        let mut broken = UnixStream::connect(&path).unwrap();
        broken.write_all(b"not json\n").unwrap();

        let mut stream = UnixStream::connect(&path).unwrap();
        Encoder::new(&mut stream).encode(&started("r1", 0)).unwrap();
        wait(&changes, || feed.runs().len() == 1);
        assert_eq!(feed.runs()[0].status, "running");
        drop(stream);
        wait(&changes, || feed.runs()[0].status == "lost");
        assert_eq!(feed.runs()[0].checks[0].status, "unfinished");

        let mut stream = UnixStream::connect(&path).unwrap();
        let mut encoder = Encoder::new(&mut stream);
        encoder.encode(&started("r2", 1)).unwrap();
        encoder
            .encode(&Event::new(EventType::RunFinished, "r2", at(2)))
            .unwrap();
        drop(stream);
        wait(&changes, || {
            feed.runs()
                .first()
                .is_some_and(|run| run.id == "r2" && run.status == "passed")
        });
    }

    #[test]
    fn replaces_a_stale_socket_but_not_a_live_one() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("verify.sock");
        drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while UnixStream::connect(&path).is_ok() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        listen(&path, Arc::new(Feed::default()), || {}).unwrap();
        let error = listen(&path, Arc::new(Feed::default()), || {}).unwrap_err();
        assert!(error.to_string().contains("another folio desktop"));
        assert!(UnixStream::connect(&path).is_ok());

        let file = folder.path().join("notes.txt");
        std::fs::write(&file, "keep").unwrap();
        assert!(listen(&file, Arc::new(Feed::default()), || {}).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");
    }
}
