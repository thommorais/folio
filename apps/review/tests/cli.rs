use std::cell::{Cell, RefCell};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use folio_review::cli::{Env, VerifyError, run, verify_args};
use folio_review::llm::{
    Backend, Citation, DiscoverRequest, Finding as LlmFinding, LlmError, Location, ValidateRequest,
    Verdict,
};
use folio_review::review::Run;
use serde::Deserialize;
use tempfile::TempDir;
use verify_events::{Event, EventType, Review};

const REPORT: &str = r#"{"failed":true,"passed":["apps/web:lint"],"failures":[{"name":"test","package":"apps/web","status":"fail"}],"not_configured":["security"],"skipped":[{"name":"ui","reason":"no page"}]}"#;

const FINDING: &str = r#"{"action":"finding_submitted","payload":{"id":"f1","snapshot":"%s","category":"correctness","severity":"high","claim":"c","trigger":"t","impact":"i","location":{"file":"a.go","line":3}}}"#;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn write(dir: &Path, name: &str, body: &str) {
    fs::write(dir.join(name), body).unwrap();
}

type During = Box<dyn Fn(&Path)>;
type Edit = Rc<dyn Fn(&str) -> String>;

struct Fixture {
    dir: TempDir,
    files: TempDir,
    verify_out: String,
    verify_code: i32,
    verify_base: Rc<RefCell<String>>,
    during: Option<During>,
    sent: Rc<RefCell<Vec<Event>>>,
    ids: Rc<Cell<usize>>,
    edit: Option<Edit>,
    seen: Rc<RefCell<String>>,
    inner: bool,
    agent: Rc<RefCell<Agent>>,
    copies: TempDir,
    config: TempDir,
}

#[derive(Default)]
struct Agent {
    discover: Vec<DiscoverRequest>,
    validate: Vec<ValidateRequest>,
    seen: String,
    copy: Option<PathBuf>,
    findings: Vec<LlmFinding>,
    verdicts: Vec<Verdict>,
    error: Option<String>,
}

struct FakeBackend(Rc<RefCell<Agent>>);

fn tree(dir: &Path) -> String {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let body = fs::read_to_string(entry.path()).unwrap_or_default();
            format!("{}\n{body}\n", entry.path().display())
        })
        .collect()
}

fn fake_run(prompt: &str) -> Run {
    Run {
        model: "fake".into(),
        prompt: prompt.into(),
        schema: "1".into(),
    }
}

impl Backend for FakeBackend {
    fn discover(&mut self, req: &DiscoverRequest) -> Result<(Vec<LlmFinding>, Run), LlmError> {
        let mut agent = self.0.borrow_mut();
        agent.discover.push(req.clone());
        agent.seen = tree(&req.dir);
        agent.copy = Some(req.dir.clone());
        if let Some(error) = agent.error.take() {
            return Err(LlmError::Runner(claude_runner::Error::Run(error)));
        }
        Ok((agent.findings.clone(), fake_run("sha256:p")))
    }

    fn validate(&mut self, req: &ValidateRequest) -> Result<(Vec<Verdict>, Run), LlmError> {
        let mut agent = self.0.borrow_mut();
        agent.validate.push(req.clone());
        if let Some(error) = agent.error.take() {
            return Err(LlmError::Runner(claude_runner::Error::Run(error)));
        }
        Ok((agent.verdicts.clone(), fake_run("sha256:v")))
    }
}

fn setup(verify_out: &str, verify_code: i32) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    write(root, "a.go", "package a\n");
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "base"]);
    write(root, "a.go", "package a\n\nfunc A() {}\n");
    Fixture {
        dir,
        files: tempfile::tempdir().unwrap(),
        verify_out: verify_out.into(),
        verify_code,
        verify_base: Rc::default(),
        during: None,
        sent: Rc::default(),
        ids: Rc::default(),
        edit: None,
        seen: Rc::default(),
        inner: false,
        agent: Rc::new(RefCell::new(Agent {
            findings: vec![LlmFinding {
                category: "correctness".into(),
                severity: "high".into(),
                claim: "A has no test".into(),
                trigger: "go test".into(),
                impact: "a regression is not caught".into(),
                location: Location {
                    file: "a.go".into(),
                    symbol: "A".into(),
                    line: 3,
                },
                citations: vec![Citation {
                    file: "a.go".into(),
                    line: 3,
                    text: "func A() {}".into(),
                }],
            }],
            ..Agent::default()
        })),
        copies: tempfile::tempdir().unwrap(),
        config: tempfile::tempdir().unwrap(),
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct StatusJson {
    status: String,
    revision: u64,
    snapshot: String,
    reasons: Vec<String>,
    not_configured: Vec<String>,
    excluded: Vec<String>,
    notes: Vec<String>,
}

fn contains(list: &[String], part: &str) -> bool {
    list.iter().any(|item| item.contains(part))
}

impl Fixture {
    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn env(&self, tty: bool, input: &str) -> Env<'_> {
        let ids = Rc::clone(&self.ids);
        let sent = Rc::clone(&self.sent);
        let seen = Rc::clone(&self.seen);
        let edit = self.edit.clone();
        Env {
            tty,
            inner: self.inner,
            stdin: Box::new(Cursor::new(input.as_bytes().to_vec())),
            verify: Box::new(move |dir: &Path, base: &str, _goal: &str| {
                *self.verify_base.borrow_mut() = base.into();
                if let Some(during) = &self.during {
                    during(dir);
                }
                if self.verify_code == 2 {
                    return Err(VerifyError::CouldNotRun("boom".into()));
                }
                Ok(self.verify_out.as_bytes().to_vec())
            }),
            new_id: Box::new(move || {
                ids.set(ids.get() + 1);
                format!("rv_test{}", "x".repeat(ids.get()))
            }),
            notify: Box::new(move |event: &Event| sent.borrow_mut().push(event.clone())),
            edit: Box::new(move |path: &Path| {
                let Some(edit) = &edit else {
                    panic!("the editor opened");
                };
                let buffer = fs::read_to_string(path)?;
                *seen.borrow_mut() = buffer.clone();
                fs::write(path, edit(&buffer))
            }),
            backend: Box::new(FakeBackend(Rc::clone(&self.agent))),
            copies: Some(self.copies.path().to_path_buf()),
            plugin_dir: Some(self.config.path().join("folio-review").join("plugin")),
            settings: Some(self.config.path().join("claude").join("settings.json")),
        }
    }

    fn call(&self, tty: bool, input: &str, args: &[&str]) -> (i32, String, String) {
        let mut argv: Vec<String> = vec![
            "folio-review".into(),
            "--repo".into(),
            self.root().display().to_string(),
        ];
        argv.extend(args.iter().map(|arg| arg.to_string()));
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run(&argv, &mut self.env(tty, input), &mut stdout, &mut stderr);
        (
            code,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    fn run(&self, args: &[&str]) -> (i32, String, String) {
        self.call(false, "", args)
    }

    fn decide(&self, tty: bool, input: &str, args: &[&str]) -> (i32, String, String) {
        let mut argv = vec!["decide"];
        argv.extend(args);
        self.call(tty, input, &argv)
    }

    fn start(&self) -> String {
        let (code, out, err) = self.run(&["start", "--base", "main"]);
        assert_eq!(code, 0, "start: {out}{err}");
        out.lines().next().unwrap().to_string()
    }

    fn file(&self, name: &str, body: &str) -> String {
        let path = self.files.path().join(name);
        fs::write(&path, body).unwrap();
        path.display().to_string()
    }

    fn finding_file(&self, snapshot: &str) -> String {
        self.file("f.json", &FINDING.replacen("%s", snapshot, 1))
    }

    fn status(&self, id: &str) -> (i32, StatusJson) {
        let (code, out, err) = self.run(&["status", id, "--format", "json"]);
        let status = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{err}"));
        (code, status)
    }

    fn common(&self) -> PathBuf {
        PathBuf::from(git(self.root(), &["rev-parse", "--absolute-git-dir"])).join("folio-review")
    }

    fn events(&self, id: &str) -> String {
        fs::read_to_string(self.common().join(format!("{id}.ndjson"))).unwrap()
    }

    fn last_review(&self) -> Review {
        let sent = self.sent.borrow();
        let event = sent.last().expect("nothing was sent to the desktop");
        assert_eq!(event.event_type, EventType::ReviewChanged);
        event.review.clone().unwrap()
    }
}

#[test]
fn start_records_the_snapshot_and_requires_only_checks_that_ran() {
    let f = setup(REPORT, 1);
    write(f.root(), ".env", "TOKEN=x\n");

    let id = f.start();

    let (code, s) = f.status(&id);
    assert_eq!(code, 1);
    assert_eq!(s.status, "incomplete");
    assert_eq!(s.revision, 3);
    assert!(s.snapshot.starts_with("snap_"));
    assert!(
        contains(&s.reasons, "required check apps/web:test is fail"),
        "{:?}",
        s.reasons
    );
    assert!(!contains(&s.reasons, "security"), "{:?}", s.reasons);
    assert_eq!(s.not_configured, vec!["security"]);
    assert_eq!(s.excluded, vec![".env"]);
    assert!(
        contains(&s.notes, "can write to the review file"),
        "{:?}",
        s.notes
    );
}

#[test]
fn start_gives_folio_verify_the_commit_of_the_base() {
    let f = setup(REPORT, 1);
    let base = git(f.root(), &["rev-parse", "main"]);
    git(f.root(), &["switch", "-q", "-c", "topic"]);
    git(f.root(), &["commit", "-q", "-am", "change"]);

    f.start();

    assert_eq!(*f.verify_base.borrow(), base);
}

fn moved_base() -> (Fixture, String) {
    let f = setup(REPORT, 0);
    let fork = git(f.root(), &["rev-parse", "main"]);
    git(f.root(), &["switch", "-q", "-c", "topic"]);
    git(f.root(), &["commit", "-q", "-am", "change"]);
    git(f.root(), &["switch", "-q", "main"]);
    write(f.root(), "newer.go", "package newer\n");
    git(f.root(), &["add", "."]);
    git(f.root(), &["commit", "-q", "-m", "main moves"]);
    git(f.root(), &["switch", "-q", "topic"]);
    (f, fork)
}

#[test]
fn a_review_leaves_out_newer_commits_of_the_base_branch() {
    let (f, fork) = moved_base();

    let id = f.start();
    let (code, _, err) = f.run(&["discover", &id, "--as", "b"]);

    assert_eq!(code, 0, "{err}");
    assert_eq!(*f.verify_base.borrow(), fork);
    let agent = f.agent.borrow();
    let request = &agent.discover[0];
    assert_eq!(request.base, fork);
    assert!(request.diff.contains("func A()"), "{}", request.diff);
    assert!(!request.diff.contains("newer.go"), "{}", request.diff);
}

#[test]
fn a_review_is_not_stale_when_only_the_base_branch_moves() {
    let (f, _) = moved_base();
    let id = f.start();
    git(f.root(), &["branch", "-q", "-f", "main", "main~1"]);

    assert_ne!(f.status(&id).1.status, "stale");
}

#[test]
fn a_base_without_a_common_commit_exits_two() {
    let f = setup(REPORT, 0);
    git(f.root(), &["commit", "-q", "-am", "change"]);
    git(f.root(), &["switch", "-q", "--orphan", "alone"]);
    git(f.root(), &["commit", "-q", "--allow-empty", "-m", "alone"]);
    for (base, want) in [
        ("main", "the base \"main\" and HEAD have no common commit"),
        ("missing", "the base \"missing\" is not a commit"),
    ] {
        let (code, _, err) = f.run(&["start", "--base", base]);
        assert_eq!(code, 2, "{base}");
        assert!(err.contains(want), "{base}: {err}");
        assert!(!err.contains("shallow"), "{base}: {err}");
    }
}

#[test]
fn folio_verify_gets_the_base_and_the_goal() {
    let base = ["--format", "json", "--no-model", "--base", "abc"];
    assert_eq!(verify_args("abc", ""), base);
    assert_eq!(
        verify_args("abc", "fix it"),
        [&base[..], &["--goal", "fix it"]].concat()
    );
}

#[test]
fn status_says_when_the_verify_report_is_incomplete() {
    for (report, noted) in [
        (
            r#"{"failed":false,"passed":["lint"],"complete":false}"#,
            true,
        ),
        (
            r#"{"failed":false,"passed":["lint"],"complete":true}"#,
            false,
        ),
        (r#"{"failed":false,"passed":["lint"]}"#, false),
    ] {
        let f = setup(report, 0);
        let id = f.start();

        let (_, s) = f.status(&id);

        assert_eq!(s.status, "in_review", "{report}");
        assert_eq!(
            contains(&s.notes, "folio-verify report is incomplete"),
            noted,
            "{report}: {:?}",
            s.notes
        );
    }
}

#[test]
fn start_keeps_the_verify_report_as_evidence() {
    let f = setup(REPORT, 1);
    let id = f.start();

    assert!(f.events(&id).contains(r#""kind":"verify_run""#));
    let reports: Vec<_> = fs::read_dir(f.common().join(&id))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("verify-snap_") && name.ends_with(".json"))
        .collect();
    assert_eq!(reports.len(), 1, "{reports:?}");
}

#[test]
fn start_refuses_when_the_code_changes_during_verification() {
    let mut f = setup(REPORT, 1);
    f.during = Some(Box::new(|dir| {
        write(dir, "a.go", "package a\n\nfunc Later() {}\n")
    }));

    let (code, _, err) = f.run(&["start", "--base", "main"]);

    assert_eq!(code, 2);
    assert!(err.contains("changed while folio-verify ran"), "{err}");
    let reviews = fs::read_dir(f.common()).map_or(0, |entries| {
        entries
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|x| x == "ndjson")
            })
            .count()
    });
    assert_eq!(reviews, 0);
}

#[test]
fn start_fails_when_folio_verify_cannot_run() {
    let f = setup("", 2);

    let (code, _, err) = f.run(&["start", "--base", "main"]);

    assert_eq!(code, 2);
    assert!(err.contains("folio-verify"), "{err}");
}

#[test]
fn submit_appends_a_finding_that_status_and_findings_show() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);

    let (code, out, err) = f.run(&[
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &f.finding_file(&s.snapshot),
        "--expected-revision",
        "3",
    ]);

    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("4\n"), "{out}");
    assert!(contains(&f.status(&id).1.reasons, "finding f1 is open"));
    let (code, out, _) = f.run(&["findings", &id]);
    assert_eq!(code, 0);
    assert!(
        out.contains("f1") && out.contains("a.go:3") && out.contains("open"),
        "{out}"
    );
}

#[test]
fn submit_compacts_a_pretty_printed_payload_onto_one_line() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);
    let pretty = serde_json::to_string_pretty(
        &serde_json::from_str::<serde_json::Value>(&FINDING.replacen("%s", &s.snapshot, 1))
            .unwrap(),
    )
    .unwrap();

    let (code, _, err) = f.run(&[
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &f.file("p.json", &pretty),
        "--expected-revision",
        "3",
    ]);

    assert_eq!(code, 0, "{err}");
    assert_eq!(f.events(&id).lines().count(), 4);
    assert_eq!(f.status(&id).1.revision, 4);
}

#[test]
fn submit_reads_the_submission_from_stdin() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);

    let (code, out, err) = f.call(
        false,
        &FINDING.replacen("%s", &s.snapshot, 1),
        &[
            "submit",
            &id,
            "--as",
            "a",
            "--file",
            "-",
            "--expected-revision",
            "3",
        ],
    );

    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "4\nrevision: 4\n");
}

#[test]
fn submit_twice_with_the_same_content_appends_once() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);
    let path = f.finding_file(&s.snapshot);
    let args = [
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &path,
        "--expected-revision",
        "3",
    ];

    f.run(&args);
    let (code, out, _) = f.run(&args);

    assert_eq!(code, 0);
    assert!(out.starts_with("4\n"), "{out}");
    assert_eq!(f.status(&id).1.revision, 4);
}

#[test]
fn submit_with_a_stale_revision_exits_two_and_changes_nothing() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);

    let (code, _, err) = f.run(&[
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &f.finding_file(&s.snapshot),
        "--expected-revision",
        "2",
    ]);

    assert_eq!(code, 2);
    assert!(err.contains("revision 3"), "{err}");
    assert_eq!(f.status(&id).1.revision, 3);
}

#[test]
fn submit_refuses_a_decision_and_a_broken_rule() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);
    let decision = format!(
        r#"{{"action":"decision_recorded","payload":{{"snapshot":"{}","outcome":"accept"}}}}"#,
        s.snapshot
    );
    let signoff = r#"{"action":"agent_signed_off","payload":{"snapshot":"snap_old"}}"#;

    for body in [decision.as_str(), signoff] {
        let (code, _, err) = f.run(&[
            "submit",
            &id,
            "--as",
            "b",
            "--file",
            &f.file("e.json", body),
            "--expected-revision",
            "3",
        ]);
        assert_eq!(code, 2, "{body}");
        assert!(!err.is_empty());
    }
}

#[test]
fn status_is_stale_after_a_code_change() {
    let f = setup(REPORT, 1);
    let id = f.start();

    write(f.root(), "a.go", "package a\n\nfunc B() {}\n");

    let (code, s) = f.status(&id);
    assert_eq!(code, 1);
    assert_eq!(s.status, "stale");
}

#[test]
fn an_unknown_or_invalid_review_id_exits_two() {
    let f = setup(REPORT, 1);

    for id in ["rv_missing", "../../etc/passwd"] {
        assert_eq!(f.run(&["status", id]).0, 2, "{id}");
    }
}

#[test]
fn start_tells_the_desktop_about_the_review() {
    let f = setup(REPORT, 1);

    let (code, out, err) = f.run(&["start", "--base", "main", "--goal", "gate the release"]);
    assert_eq!(code, 0, "{out}{err}");
    let id = out.lines().next().unwrap().to_string();

    let top = git(f.root(), &["rev-parse", "--show-toplevel"]);
    assert_eq!(
        f.last_review(),
        Review {
            id,
            repo: top.clone(),
            dir: top,
            goal: "gate the release".into(),
            status: "incomplete".into(),
        }
    );
    assert_eq!(f.sent.borrow().len(), 1);
}

#[test]
fn submit_tells_the_desktop_and_names_the_remote() {
    let f = setup(REPORT, 1);
    git(
        f.root(),
        &["remote", "add", "origin", "git@github.com:thom/folio.git"],
    );
    let id = f.start();
    let (_, s) = f.status(&id);
    f.sent.borrow_mut().clear();

    f.run(&[
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &f.finding_file(&s.snapshot),
        "--expected-revision",
        "3",
    ]);

    let got = f.last_review();
    assert_eq!(got.id, id);
    assert_eq!(got.repo, "git@github.com:thom/folio.git");
    assert_eq!(got.status, "incomplete");
}

#[test]
fn a_refused_submit_sends_nothing() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);
    f.sent.borrow_mut().clear();

    f.run(&[
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &f.finding_file(&s.snapshot),
        "--expected-revision",
        "2",
    ]);

    assert!(f.sent.borrow().is_empty());
}

#[test]
fn decide_records_an_override_with_the_user_after_confirmation() {
    let f = setup(REPORT, 1);
    let id = f.start();

    let (code, out, err) = f.decide(
        true,
        "accept\n",
        &[&id, "--outcome", "accept", "--reason", "test is flaky"],
    );

    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("required check apps/web:test is fail"),
        "{out}"
    );
    assert!(out.contains("accepted_override"), "{out}");
    assert_eq!(f.status(&id).1.status, "accepted_override");
    assert!(f.events(&id).contains(r#""by":""#));
    let got = f.last_review();
    assert_eq!(got.id, id);
    assert_eq!(got.status, "accepted_override");
}

#[test]
fn decide_without_a_terminal_exits_two_and_records_nothing() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let before = f.events(&id);

    let (code, _, err) = f.decide(
        false,
        "accept\n",
        &[&id, "--outcome", "accept", "--reason", "r"],
    );

    assert_eq!(code, 2);
    assert!(err.contains("terminal"), "{err}");
    assert_eq!(f.events(&id), before);
}

#[test]
fn decide_inside_a_reviewer_agent_exits_two_and_records_nothing() {
    let mut f = setup(REPORT, 1);
    let id = f.start();
    let before = f.events(&id);
    f.inner = true;

    let (code, _, err) = f.decide(
        true,
        "accept\n",
        &[&id, "--outcome", "accept", "--reason", "r"],
    );

    assert_eq!(code, 2);
    assert!(err.contains("FOLIO_REVIEW_INNER"), "{err}");
    assert_eq!(f.events(&id), before);
}

#[test]
fn decide_without_the_confirmation_word_records_nothing() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let before = f.events(&id);

    let (code, _, _) = f.decide(
        true,
        "yes\n",
        &[&id, "--outcome", "accept", "--reason", "r"],
    );

    assert_eq!(code, 2);
    assert_eq!(f.events(&id), before);
}

#[test]
fn decide_on_stale_code_is_refused() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let before = f.events(&id);
    write(f.root(), "a.go", "package a\n\nfunc Later() {}\n");

    let (code, _, err) = f.decide(
        true,
        "accept\n",
        &[&id, "--outcome", "accept", "--reason", "r"],
    );

    assert_eq!(code, 2);
    assert!(err.contains("changed"), "{err}");
    assert_eq!(f.events(&id), before);
}

fn hook(tool: &str, command: &str) -> String {
    let f = setup(REPORT, 1);
    let event =
        serde_json::json!({"tool_name": tool, "tool_input": {"command": command}}).to_string();
    let (code, out, err) = f.call(false, &event, &["hook", "pre-tool-use"]);
    assert_eq!(code, 0, "{err}");
    out
}

#[test]
fn the_hook_denies_decide_and_allows_the_rest() {
    for command in [
        "folio-review decide rv_abc --outcome accept --reason x",
        "cd /repo && folio-review --repo . decide rv_abc",
        r#"/usr/local/bin/folio-review "decide" rv_abc"#,
        "sh -c 'folio-review decide rv_abc'",
    ] {
        let out = hook("Bash", command);
        assert!(
            out.contains(r#""permissionDecision":"deny""#),
            "{command}: {out}"
        );
        assert!(out.contains("human"), "{command}: {out}");
    }
    for command in [
        "folio-review status rv_abc",
        "folio-review submit rv_abc --as a --file f.json --expected-revision 3",
        "git commit -m decide",
    ] {
        assert_eq!(hook("Bash", command), "", "{command}");
    }
    assert_eq!(hook("Read", "folio-review decide rv_abc"), "");
}

fn comment_under(line: &str, text: &str) -> impl Fn(&str) -> String {
    let (line, text) = (line.to_string(), text.to_string());
    move |buffer| buffer.replacen(&format!("{line}\n"), &format!("{line}\n> {text}\n"), 1)
}

#[test]
fn decide_with_comments_rejects_with_every_comment() {
    let mut f = setup(REPORT, 1);
    write(f.root(), "b.go", "package b\n");
    let id = f.start();
    let first = comment_under("+func A() {}", "Add a test.");
    let second = comment_under("+package b", "Name the package for what it does.");
    f.edit = Some(Rc::new(move |buffer| second(&first(buffer))));

    let (code, out, err) = f.decide(true, "reject\n", &[&id, "--outcome", "reject", "--comment"]);

    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("2 line comments") && out.contains("rejected"),
        "{out}"
    );
    let seen = f.seen.borrow();
    assert!(seen.contains("## a.go"), "{seen}");
    assert!(
        seen.contains("## b.go\n@@ -0,0 +1,1 @@\n+package b\n"),
        "{seen}"
    );
    let (_, s) = f.status(&id);
    assert_eq!(s.status, "rejected");
    assert!(contains(&s.reasons, "2 line comments"));
}

#[test]
fn comments_lists_the_comments_of_the_rejection_at_once() {
    let mut f = setup(REPORT, 1);
    let id = f.start();
    f.edit = Some(Rc::new(comment_under(
        "+func A() {}",
        "Add a test.\n> And a doc comment.",
    )));
    let (code, out, err) = f.decide(
        true,
        "reject\n",
        &[
            &id,
            "--outcome",
            "reject",
            "--comment",
            "--reason",
            "not done",
        ],
    );
    assert_eq!(code, 0, "{out}{err}");

    let (code, out, _) = f.run(&["comments", &id]);
    assert_eq!(code, 0);
    assert!(
        out.contains("not done\n\na.go:3\n  + func A() {}\n  Add a test.\n  And a doc comment.\n"),
        "{out}"
    );

    let (code, out, _) = f.run(&["comments", &id, "--format", "json"]);
    assert_eq!(code, 0);
    let rows: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(rows["reason"], "not done");
    assert_eq!(rows["comments"].as_array().unwrap().len(), 1);
    assert_eq!(rows["comments"][0]["file"], "a.go");
    assert_eq!(rows["comments"][0]["line"], 3);
}

#[test]
fn comments_says_when_there_are_none() {
    let f = setup(REPORT, 1);
    let id = f.start();

    let (code, out, _) = f.run(&["comments", &id]);

    assert_eq!(code, 0);
    assert_eq!(out, format!("no line comments on {id}\n"));
}

#[test]
fn decide_with_comments_only_rejects() {
    let mut f = setup(REPORT, 1);
    let id = f.start();
    f.edit = Some(Rc::new(|buffer: &str| buffer.to_string()));
    let before = f.events(&id);

    let (code, _, err) = f.decide(
        true,
        "accept\n",
        &[&id, "--outcome", "accept", "--reason", "r", "--comment"],
    );

    assert_eq!(code, 2);
    assert!(err.contains("--outcome reject"), "{err}");
    assert!(f.seen.borrow().is_empty());
    assert_eq!(f.events(&id), before);
}

#[test]
fn decide_with_no_comment_written_records_nothing() {
    let mut f = setup(REPORT, 1);
    let id = f.start();
    f.edit = Some(Rc::new(|buffer: &str| buffer.to_string()));
    let before = f.events(&id);

    let (code, _, err) = f.decide(true, "reject\n", &[&id, "--outcome", "reject", "--comment"]);

    assert_eq!(code, 2);
    assert!(err.contains("no line comment"), "{err}");
    assert_eq!(f.events(&id), before);
}

#[test]
fn findings_filters_by_state_and_prints_json() {
    let f = setup(REPORT, 1);
    let id = f.start();
    let (_, s) = f.status(&id);
    f.run(&[
        "submit",
        &id,
        "--as",
        "a",
        "--file",
        &f.finding_file(&s.snapshot),
        "--expected-revision",
        "3",
    ]);

    let (_, out, _) = f.run(&["findings", &id, "--state", "fixed,dismissed"]);
    assert_eq!(out, "no findings\n");

    let (_, out, _) = f.run(&["findings", &id, "--state", "open", "--format", "json"]);
    let rows: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(rows[0]["id"], "f1");
    assert_eq!(rows[0]["location"], "a.go:3");
    assert_eq!(rows[0]["stances"]["agent_a"], "confirmed");
}

#[test]
fn an_unknown_format_exits_two() {
    let f = setup(REPORT, 1);
    let id = f.start();

    let (code, _, err) = f.run(&["comments", &id, "--format", "yaml"]);

    assert_eq!(code, 2);
    assert!(err.contains("--format must be text or json"), "{err}");
}

const SECRET_CLAIM: &str = r#"{"action":"finding_submitted","payload":{"id":"f1","snapshot":"%s","category":"correctness","severity":"high","claim":"ZEBRA-CLAIM","trigger":"ZEBRA-TRIGGER","impact":"ZEBRA-IMPACT","location":{"file":"a.go","line":3}}}"#;

impl Fixture {
    fn submit_a(&self, id: &str) {
        let (_, s) = self.status(id);
        let body = SECRET_CLAIM.replacen("%s", &s.snapshot, 1);
        let (code, out, err) = self.run(&[
            "submit",
            id,
            "--as",
            "a",
            "--file",
            &self.file("f.json", &body),
            "--expected-revision",
            "3",
        ]);
        assert_eq!(code, 0, "submit: {out}{err}");
    }
}

#[test]
fn discover_gives_b_no_text_from_the_findings_of_a() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.submit_a(&id);

    let (code, out, err) = f.run(&["discover", &id, "--as", "b"]);

    assert_eq!(code, 0, "{out}{err}");
    let agent = f.agent.borrow();
    assert_eq!(agent.discover.len(), 1);
    let sent = serde_json::to_string(&agent.discover[0]).unwrap();
    for secret in ["ZEBRA-CLAIM", "ZEBRA-TRIGGER", "ZEBRA-IMPACT"] {
        assert!(
            !sent.contains(secret) && !agent.seen.contains(secret),
            "agent B saw {secret}"
        );
    }
    let req = &agent.discover[0];
    assert!(req.diff.contains("+func A() {}"), "{}", req.diff);
    assert!(req.verification.contains(r#""failed":true"#));
    assert!(!req.snapshot.is_empty());
    assert!(agent.seen.contains("func A() {}"), "{}", agent.seen);
    assert!(!agent.seen.contains("/.git/"), "{}", agent.seen);
}

#[test]
fn discover_stores_the_findings_of_b_and_the_run() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.sent.borrow_mut().clear();

    let (code, out, err) = f.run(&["discover", &id, "--as", "b"]);

    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.starts_with("agent_b found 1 findings on snap_"),
        "{out}"
    );
    let got = f.last_review();
    assert_eq!(got.id, id);
    assert_eq!(got.status, "incomplete");
    let (code, out, _) = f.run(&["findings", &id, "--format", "json"]);
    assert_eq!(code, 0);
    let rows: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 1, "{out}");
    assert_eq!(rows[0]["author"], "agent_b");
    assert_eq!(rows[0]["claim"], "A has no test");
    assert_eq!(rows[0]["state"], "open");
    assert!(rows[0]["id"].as_str().unwrap().starts_with("b_"));
    let events = f.events(&id);
    for want in [
        r#""action":"discovery_completed""#,
        r#""model":"fake""#,
        r#""text":"func A() {}""#,
    ] {
        assert!(events.contains(want), "{want} not in {events}");
    }
}

#[test]
fn a_step_that_times_out_says_so_and_can_run_again() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.submit_a(&id);

    for step in ["discover", "validate"] {
        f.agent.borrow_mut().error = Some("no answer within 900s".into());
        let (code, _, err) = f.run(&[step, &id, "--as", "b"]);
        assert_eq!(code, 2, "{step}");
        assert!(
            err.contains("claude: no answer within 900s"),
            "{step}: {err}"
        );

        let (code, out, err) = f.run(&[step, &id, "--as", "b"]);
        assert_eq!(code, 0, "{step}: {out}{err}");
    }
}

#[test]
fn discover_runs_once_per_snapshot() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.run(&["discover", &id, "--as", "b"]);

    let (code, _, err) = f.run(&["discover", &id, "--as", "b"]);

    assert_eq!(code, 2);
    assert!(err.contains("already"), "{err}");
    assert_eq!(f.agent.borrow().discover.len(), 1);
}

#[test]
fn discover_on_stale_code_does_not_call_the_model() {
    let f = setup(REPORT, 1);
    let id = f.start();
    write(f.root(), "a.go", "package a\n\nfunc Later() {}\n");

    let (code, _, err) = f.run(&["discover", &id, "--as", "b"]);

    assert_eq!(code, 2);
    assert!(err.contains("changed"), "{err}");
    assert!(f.agent.borrow().discover.is_empty());
}

#[test]
fn discover_and_validate_run_only_as_b() {
    let f = setup(REPORT, 1);
    let id = f.start();

    for command in ["discover", "validate"] {
        let (code, _, err) = f.run(&[command, &id, "--as", "a"]);
        assert_eq!(code, 2, "{command}");
        assert!(err.contains("--as b"), "{command}: {err}");
    }
    let agent = f.agent.borrow();
    assert!(agent.discover.is_empty() && agent.validate.is_empty());
}

#[test]
fn discover_and_validate_pass_the_budget_to_b() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.submit_a(&id);

    let (code, out, err) = f.run(&["discover", &id, "--as", "b", "--budget", "2"]);
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = f.run(&["validate", &id, "--as", "b", "--budget", "5.50"]);
    assert_eq!(code, 0, "{out}{err}");

    let agent = f.agent.borrow();
    assert_eq!(agent.discover[0].budget.unwrap().to_string(), "2.00");
    assert_eq!(agent.validate[0].budget.unwrap().to_string(), "5.50");
}

#[test]
fn a_budget_above_the_cap_is_refused_before_the_model_runs() {
    let f = setup(REPORT, 1);
    let id = f.start();

    for command in ["discover", "validate"] {
        let (code, _, err) = f.run(&[command, &id, "--as", "b", "--budget", "5.51"]);
        assert_eq!(code, 2, "{command}");
        assert!(err.contains("5.50"), "{command}: {err}");
    }
    let agent = f.agent.borrow();
    assert!(agent.discover.is_empty() && agent.validate.is_empty());
}

#[test]
fn validate_is_refused_until_the_findings_of_b_are_stored() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.submit_a(&id);
    let before = f.events(&id);

    let (code, _, err) = f.run(&["validate", &id, "--as", "b"]);

    assert_eq!(code, 2);
    assert!(err.contains("discover"), "{err}");
    assert!(f.agent.borrow().validate.is_empty());
    assert_eq!(f.events(&id), before);
}

#[test]
fn validate_records_the_stance_of_b_on_each_finding_of_a() {
    let f = setup(REPORT, 1);
    f.agent.borrow_mut().verdicts = vec![Verdict {
        finding: "f1".into(),
        stance: "disputed".into(),
        rationale: "A has a guard".into(),
        citations: vec![Citation {
            file: "a.go".into(),
            line: 3,
            text: "func A() {}".into(),
        }],
    }];
    let id = f.start();
    f.submit_a(&id);
    f.run(&["discover", &id, "--as", "b"]);
    f.sent.borrow_mut().clear();

    let (code, out, err) = f.run(&["validate", &id, "--as", "b"]);

    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out, "- f1  disputed  A has a guard\n");
    let got = f.last_review();
    assert_eq!(got.id, id);
    assert_eq!(got.status, "incomplete");
    {
        let agent = f.agent.borrow();
        assert_eq!(agent.validate.len(), 1);
        let req = &agent.validate[0];
        assert_eq!(req.findings.len(), 1);
        assert_eq!(req.findings[0].claim, "ZEBRA-CLAIM");
        assert_eq!(req.own.len(), 1);
        assert_eq!(req.own[0].claim, "A has no test");
    }
    let (_, list, _) = f.run(&["findings", &id, "--state", "disputed", "--format", "json"]);
    assert!(list.contains(r#""id":"f1""#), "{list}");
    assert!(list.contains(r#""agent_b":"disputed""#), "{list}");
    let (_, s) = f.status(&id);
    assert_eq!(s.status, "incomplete");
    assert!(
        contains(&s.reasons, "finding f1 is disputed"),
        "{:?}",
        s.reasons
    );
}

#[test]
fn validate_names_a_finding_without_a_verdict() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.submit_a(&id);
    f.run(&["discover", &id, "--as", "b"]);

    let (code, out, _) = f.run(&["validate", &id, "--as", "b"]);

    assert_eq!(code, 0);
    assert_eq!(out, "- f1  no verdict from agent_b\n");
}

#[test]
fn validate_with_nothing_to_assess_does_not_call_the_model() {
    let f = setup(REPORT, 1);
    let id = f.start();
    f.run(&["discover", &id, "--as", "b"]);

    let (code, out, _) = f.run(&["validate", &id, "--as", "b"]);

    assert_eq!(code, 0);
    assert!(out.contains("no findings of agent_a"), "{out}");
    assert!(f.agent.borrow().validate.is_empty());
}

#[test]
fn the_copy_is_removed_after_the_run() {
    let f = setup(REPORT, 1);
    let id = f.start();

    f.run(&["discover", &id, "--as", "b"]);

    let copy = f.agent.borrow().copy.clone().expect("no copy was made");
    assert!(copy.starts_with(f.copies.path()), "{}", copy.display());
    assert!(!copy.exists(), "{} still exists", copy.display());
}

#[test]
fn plugin_install_writes_the_plugin_and_registers_it() {
    let f = setup(REPORT, 1);

    for _ in 0..2 {
        let (code, _, err) = f.run(&["plugin", "install"]);
        assert_eq!(code, 0, "{err}");
    }

    let dest = f.config.path().join("folio-review").join("plugin");
    for name in [
        ".claude-plugin/plugin.json",
        "hooks/hooks.json",
        "hooks/reminder.sh",
        "hooks/guard.sh",
        "skills/folio-review/SKILL.md",
    ] {
        assert!(dest.join(name).is_file(), "{name}");
    }
    let settings: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(f.config.path().join("claude").join("settings.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        settings["env"]["CLAUDE_CODE_PLUGIN_DIRS"],
        dest.display().to_string()
    );
}
