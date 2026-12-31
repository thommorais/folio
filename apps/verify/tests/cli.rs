use std::fs;
use std::io::{self, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use folio_verify::cli::{Env, run};
use folio_verify::folio::Ran;
use folio_verify::llm::{
    Backend, Evidence, Excerpt, ExcerptRequest, JudgeRequest, LlmError, Proposal, ProposeRequest,
};
use folio_verify::runner::Cancel;
use folio_verify::ui::{Browser, CaptureError, CaptureRequest, Page};
use serde_json::Value;
use tempfile::TempDir;
use verify_events::{Decoder, EventType};

#[derive(Default)]
struct Model {
    excerpt_err: Option<String>,
    proposals: Vec<Proposal>,
    propose_err: Option<String>,
    judge_err: Option<String>,
    excerpts: Mutex<usize>,
    asked: Mutex<Vec<Vec<String>>>,
    judged: Mutex<Vec<JudgeRequest>>,
}

struct Shared(Arc<Model>);

impl Backend for Shared {
    fn excerpt(&self, req: &ExcerptRequest) -> Result<Excerpt, LlmError> {
        *self.0.excerpts.lock().unwrap() += 1;
        if let Some(err) = &self.0.excerpt_err {
            return Err(LlmError::Run(err.clone()));
        }
        Ok(Excerpt {
            summary: format!("The {} check failed.", req.check),
            lines: vec!["broken".into()],
        })
    }

    fn propose(&self, req: &ProposeRequest) -> Result<Vec<Proposal>, LlmError> {
        self.0.asked.lock().unwrap().push(req.checks.clone());
        match &self.0.propose_err {
            Some(err) => Err(LlmError::Run(err.clone())),
            None => Ok(self.0.proposals.clone()),
        }
    }

    fn judge(&self, req: &JudgeRequest) -> Result<String, LlmError> {
        self.0.judged.lock().unwrap().push(req.clone());
        match &self.0.judge_err {
            Some(err) => Err(LlmError::Run(err.clone())),
            None => Ok("The page shows the change.".into()),
        }
    }
}

#[derive(Clone)]
struct FakeBrowser(Result<Page, CaptureError>);

impl Browser for FakeBrowser {
    fn capture(&self, req: &CaptureRequest, _: &Cancel) -> Result<Page, CaptureError> {
        let page = self.0.clone()?;
        fs::write(&req.screenshot, "png").map_err(|e| CaptureError::Failed(e.to_string()))?;
        Ok(page)
    }
}

type FolioCalls = Arc<Mutex<Vec<(Vec<String>, String)>>>;

struct Harness {
    env: Env,
    _keep: Vec<TempDir>,
    cache: PathBuf,
}

fn harness() -> Harness {
    let cache = tempfile::tempdir().unwrap();
    let socket = tempfile::tempdir().unwrap();
    let cache_path = cache.path().to_path_buf();
    let env = Env {
        tty: false,
        inner: false,
        stdin: Box::new(io::empty()),
        backend: Box::new(|_: &Path| -> Box<dyn Backend> {
            Box::new(Shared(Arc::new(Model {
                excerpt_err: Some("no model in tests".into()),
                propose_err: Some("no model in tests".into()),
                judge_err: Some("no model in tests".into()),
                ..Model::default()
            })))
        }),
        browser: Box::new(|_: &Path| -> Box<dyn Browser> {
            Box::new(FakeBrowser(Err(CaptureError::Unavailable(
                "no browser in tests".into(),
            ))))
        }),
        cache_dir: Some(cache_path.clone()),
        runs_dir: Some(cache_path.join("runs")),
        folio: Box::new(|_: &[String], _: &str| -> io::Result<Ran> {
            panic!("a test reached the real folio CLI")
        }),
        socket: Ok(socket.path().join("verify.sock")),
        plugin_dir: None,
        settings: None,
        cancel: Cancel::default(),
    };
    Harness {
        env,
        _keep: vec![cache, socket],
        cache: cache_path,
    }
}

impl Harness {
    fn model(&mut self, model: Model) -> Arc<Model> {
        let model = Arc::new(model);
        let shared = Arc::clone(&model);
        self.env.backend =
            Box::new(move |_: &Path| -> Box<dyn Backend> { Box::new(Shared(Arc::clone(&shared))) });
        model
    }

    fn browser(&mut self, result: Result<Page, CaptureError>) {
        let browser = FakeBrowser(result);
        self.env.browser =
            Box::new(move |_: &Path| -> Box<dyn Browser> { Box::new(browser.clone()) });
    }

    fn folio(&mut self, ran: Ran) -> FolioCalls {
        let calls = FolioCalls::default();
        let record = Arc::clone(&calls);
        self.env.folio = Box::new(move |argv: &[String], stdin: &str| {
            record
                .lock()
                .unwrap()
                .push((argv.to_vec(), stdin.to_string()));
            Ok(ran.clone())
        });
        calls
    }

    fn run(&mut self, args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run(&args, &mut self.env, &mut stdout, &mut stderr);
        (
            code,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    fn full(&mut self, args: &[&str]) -> (i32, Value, String) {
        let mut args = args.to_vec();
        args.push("--full");
        let (code, stdout, stderr) = self.run(&args);
        let report = if stdout.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&stdout)
                .unwrap_or_else(|err| panic!("stdout is not JSON: {err}\n{stdout}\n{stderr}"))
        };
        (code, report, stderr)
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn repo(files: &[(&str, &str)], change: &[&str]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, body: &str| {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    };
    for (name, body) in files {
        write(name, body);
    }
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-qm", "init"]);
    for name in change {
        write(name, "changed");
    }
    dir
}

fn fixture(makefile: &str) -> TempDir {
    repo(&[("Makefile", makefile)], &[])
}

fn path(dir: &TempDir) -> &str {
    dir.path().to_str().unwrap()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn has_note(report: &Value, note: &str) -> bool {
    strings(&report["notes"]).iter().any(|n| n == note)
}

#[test]
fn a_passing_repo_exits_zero() {
    let dir = fixture("test:\n\t@echo ok\n");
    let mut h = harness();

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--goal",
        "parse a csv",
        "--scope",
        "test,lint",
    ]);

    assert_eq!(code, 0);
    assert_eq!(r["goal"], "parse a csv");
    let checks = r["measured"]["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0]["name"], "test");
    assert_eq!(checks[0]["status"], "pass");
    assert_eq!(checks[0]["exit_code"], 0);
    assert_eq!(checks[0]["output"], "ok");
    assert_eq!(checks[1]["status"], "not_configured");
    assert!(checks[1]["exit_code"].is_null());
}

#[test]
fn an_early_failure_is_in_the_compact_report() {
    let dir = fixture(
        "test:\n\t@echo 'a.ts(3,7): error TS2322: bad type'; seq 1 2000; exit 1\nlint:\n\t@echo 'b.ts(1,1): error TS1: short'; exit 1\n",
    );
    let mut h = harness();

    let (code, stdout, _) = h.run(&["--repo", path(&dir), "--scope", "test,lint", "--no-desktop"]);

    assert_eq!(code, 1);
    let r: Value = serde_json::from_str(&stdout).unwrap();
    let (test, lint) = (&r["failures"][0], &r["failures"][1]);
    assert_eq!(test["output_cut"], true);
    assert!(!test["output"].as_str().unwrap().contains("TS2322"));
    assert_eq!(test["diagnostics"][0]["file"], "a.ts");
    assert_eq!(test["diagnostics"][0]["message"], "bad type");
    assert!(lint["output"].as_str().unwrap().contains("TS1: short"));
    assert!(lint.get("diagnostics").is_none(), "{lint}");

    let (_, stdout, _) = h.run(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--format",
        "text",
    ]);
    assert!(stdout.contains("a.ts:3:7 TS2322"), "{stdout}");
}

#[test]
fn a_failing_check_exits_one() {
    let dir = fixture("test:\n\t@echo broken; exit 3\n");
    let mut h = harness();

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test"]);

    assert_eq!(code, 1);
    assert_eq!(r["measured"]["checks"][0]["status"], "fail");
    assert_eq!(r["measured"]["checks"][0]["exit_code"], 2);
}

#[test]
fn json_is_compact_unless_full() {
    let dir = fixture("test:\n\t@echo ok\n");
    let mut h = harness();

    let (code, stdout, stderr) = h.run(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint",
        "--no-desktop",
        "--no-model",
    ]);

    assert_eq!(code, 0, "{stderr}");
    assert!(
        stdout.starts_with(r#"{"run_id":""#)
            && stdout.contains(r#"","failed":false,"passed":["test"],"not_configured":["lint"]"#),
        "{stdout}"
    );
    assert!(stdout.ends_with("}\n"));
}

#[test]
fn usage_errors_exit_two() {
    let dir = fixture("test:\n\t@true\n");
    let missing = dir.path().join("missing");
    let mut h = harness();
    for (args, want) in [
        (
            vec!["--repo", path(&dir), "--scope", "format"],
            r#"unknown check "format""#,
        ),
        (
            vec!["--repo", missing.to_str().unwrap()],
            "no such directory",
        ),
        (
            vec!["--repo", path(&dir), "--format", "yaml"],
            "--format must be json or text",
        ),
        (vec!["--repo", path(&dir), "--timeout", "soon"], "--timeout"),
        (vec!["--repo", path(&dir), "--bogus"], "--bogus"),
        (vec!["--repo", path(&dir), "extra"], "extra"),
    ] {
        let (code, _, stderr) = h.full(&args);
        assert_eq!(code, 2, "{args:?}");
        assert!(stderr.starts_with("folio-verify: "), "{stderr}");
        assert!(stderr.contains(want), "{args:?}: {stderr}");
    }
}

#[test]
fn help_prints_to_stdout_and_exits_zero() {
    let mut h = harness();

    let (code, stdout, _) = h.run(&["--help"]);

    assert_eq!(code, 0);
    assert!(stdout.contains("Exit codes: 0 no check failed"), "{stdout}");
}

#[test]
fn changed_only_needs_git() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = harness();

    let (code, _, stderr) = h.full(&["--repo", path(&dir), "--changed-only"]);

    assert_eq!(code, 2);
    assert!(
        stderr.contains("--changed-only needs a git repository"),
        "{stderr}"
    );
}

#[test]
fn the_text_format() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();

    let (code, stdout, _) = h.run(&["--repo", path(&dir), "--scope", "test", "--format", "text"]);

    assert_eq!(code, 0);
    assert!(
        stdout.contains("pass  test  make test  (Makefile)"),
        "{stdout}"
    );
}

#[test]
fn a_terminal_gets_text_by_default() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.env.tty = true;

    let (_, stdout, _) = h.run(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

    assert!(stdout.contains("pass  test"), "{stdout}");
}

#[test]
fn the_timeout_flag_reads_go_durations() {
    let dir = fixture("test:\n\t@sleep 5\n");
    let mut h = harness();

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--timeout",
        "300ms",
    ]);

    assert_eq!(code, 1);
    let output = r["measured"]["checks"][0]["output"].as_str().unwrap();
    assert!(output.ends_with("timed out after 300ms"), "{output}");
}

#[test]
fn a_run_streams_to_the_desktop() {
    let socket_dir = tempfile::Builder::new()
        .prefix("fv")
        .tempdir_in("/tmp")
        .unwrap();
    let socket = socket_dir.path().join("verify.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let (sender, got) = mpsc::channel();
    thread::spawn(move || {
        let Ok((conn, _)) = listener.accept() else {
            let _ = sender.send(Vec::new());
            return;
        };
        let mut decoder = Decoder::new(BufReader::new(conn));
        let mut types = Vec::new();
        while let Ok(Some(event)) = decoder.decode() {
            types.push((event.event_type, event.run_id));
        }
        let _ = sender.send(types);
    });
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.env.socket = Ok(socket);

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test,lint"]);

    assert_eq!(code, 0);
    assert_eq!(r["desktop"]["connected"], true);
    let events = got.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(!events.is_empty());
    for (_, run_id) in &events {
        assert_eq!(r["desktop"]["run_id"], run_id.as_str());
    }
    let types: Vec<_> = events.into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        types,
        [
            EventType::RunStarted,
            EventType::CheckStarted,
            EventType::CheckFinished,
            EventType::RunFinished
        ]
    );
}

#[test]
fn no_desktop_is_reported_not_failed() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test"]);
    assert_eq!(code, 0);
    assert_eq!(r["desktop"]["connected"], false);
    assert!(
        r["desktop"]["reason"]
            .as_str()
            .unwrap()
            .starts_with("no desktop listening at "),
        "{r}"
    );

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);
    assert_eq!(code, 0);
    assert_eq!(r["desktop"]["reason"], "--no-desktop");

    h.env.socket = Err("cannot find the user config directory".into());
    let (_, r, _) = h.full(&["--repo", path(&dir), "--scope", "test"]);
    assert_eq!(
        r["desktop"]["reason"],
        "cannot find the user config directory"
    );
}

#[test]
fn invalid_overrides_exit_two() {
    let dir = fixture("test:\n\t@true\n");
    fs::write(
        dir.path().join(".verify.yaml"),
        "checks:\n  format:\n    run: prettier .\n",
    )
    .unwrap();
    let mut h = harness();

    let (code, _, stderr) = h.full(&["--repo", path(&dir), "--no-desktop"]);

    assert_eq!(code, 2);
    assert!(
        stderr.contains(r#".verify.yaml: unknown check "format""#),
        "{stderr}"
    );
}

#[test]
fn overrides_drive_the_run() {
    let dir = fixture("test:\n\t@exit 1\n");
    fs::write(
        dir.path().join(".verify.yaml"),
        "checks:\n  test:\n    run: echo from-override\n",
    )
    .unwrap();
    let mut h = harness();

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

    assert_eq!(code, 0);
    assert_eq!(r["measured"]["checks"][0]["status"], "pass");
    assert_eq!(r["measured"]["checks"][0]["output"], "from-override");
}

#[test]
fn failed_checks_get_an_excerpt_in_judgment() {
    let dir = fixture("test:\n\t@echo broken; exit 1\nlint:\n\t@true\n");
    let mut h = harness();
    let model = h.model(Model::default());

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint",
        "--no-desktop",
        "--interpret",
    ]);

    assert_eq!(code, 1);
    assert_eq!(*model.excerpts.lock().unwrap(), 1);
    let judgment = r["judgment"].as_array().unwrap();
    assert_eq!(judgment.len(), 1);
    assert_eq!(judgment[0]["kind"], "failure");
    assert_eq!(judgment[0]["check"], "test");
    assert_eq!(judgment[0]["verdict"], "The test check failed.");
    assert_eq!(strings(&judgment[0]["lines"]), ["broken"]);
}

#[test]
fn passing_runs_and_no_model_skip_the_model() {
    let mut h = harness();
    let model = h.model(Model::default());
    let passing = fixture("test:\n\t@true\n");
    let failing = fixture("test:\n\t@exit 1\n");

    h.full(&[
        "--repo",
        path(&passing),
        "--scope",
        "test",
        "--no-desktop",
        "--interpret",
    ]);
    h.full(&[
        "--repo",
        path(&failing),
        "--scope",
        "test",
        "--no-desktop",
        "--no-model",
    ]);

    assert_eq!(*model.excerpts.lock().unwrap(), 0);
}

#[test]
fn failing_runs_do_not_use_a_model_by_default() {
    let dir = fixture("test:\n\t@echo broken; exit 1\n");
    let mut h = harness();
    let model = h.model(Model::default());

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--goal",
        "repair a check",
    ]);

    assert_eq!(code, 1);
    assert_eq!(*model.excerpts.lock().unwrap(), 0);
    assert_eq!(r["judgment"], serde_json::json!([]));
}

#[test]
fn a_model_failure_is_a_note_not_a_verdict() {
    let dir = fixture("test:\n\t@exit 1\n");
    let mut h = harness();
    h.model(Model {
        excerpt_err: Some("not found".into()),
        ..Model::default()
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--interpret",
    ]);

    assert_eq!(code, 1);
    assert_eq!(r["judgment"], serde_json::json!([]));
    assert!(
        has_note(
            &r,
            "The failure excerpt for test is not available: claude: not found"
        ),
        "{r}"
    );
}

fn lint_from_makefile() -> Proposal {
    Proposal {
        check: "lint".into(),
        run: vec!["make".into(), "test".into()],
        paths: false,
        reason: "The Makefile has a test target.".into(),
        evidence: vec![Evidence {
            file: "Makefile".into(),
            line: 1,
            text: "test:".into(),
        }],
    }
}

#[test]
fn propose_asks_only_for_unconfigured_checks() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let model = h.model(Model {
        proposals: vec![lint_from_makefile()],
        ..Model::default()
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint,ui",
        "--no-desktop",
        "--propose",
    ]);

    assert_eq!(code, 0);
    assert_eq!(*model.asked.lock().unwrap(), [["lint"]]);
    let judgment = r["judgment"].as_array().unwrap();
    assert_eq!(judgment.len(), 1);
    assert_eq!(judgment[0]["kind"], "proposal");
    assert_eq!(judgment[0]["check"], "lint");
    assert_eq!(judgment[0]["evidence"], "Makefile:1");
    assert!(strings(&judgment[0]["lines"]).contains(&"    run: [make, test]".to_string()));
}

#[test]
fn propose_skips_the_model_when_every_check_is_configured() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let model = h.model(Model::default());

    h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--propose",
    ]);

    assert!(model.asked.lock().unwrap().is_empty());
}

#[test]
fn without_propose_a_gap_gets_a_note() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let model = h.model(Model::default());

    let (_, r, _) = h.full(&["--repo", path(&dir), "--scope", "test,lint", "--no-desktop"]);

    assert!(model.asked.lock().unwrap().is_empty());
    assert!(
        has_note(
            &r,
            "1 check is not configured: lint. Run folio-verify with --propose to get proposed commands."
        ),
        "{r}"
    );
}

#[test]
fn model_flags_need_the_model() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    for flag in [
        "--propose",
        "--write-proposals",
        "--interpret",
        "--judge-ui",
    ] {
        let (code, _, stderr) = h.full(&["--repo", path(&dir), "--no-desktop", "--no-model", flag]);
        assert_eq!(code, 2, "{flag}");
        assert!(stderr.contains("--no-model"), "{flag}: {stderr}");
    }
}

#[test]
fn proposals_are_not_written_without_the_flag() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.model(Model {
        proposals: vec![lint_from_makefile()],
        ..Model::default()
    });

    h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint",
        "--no-desktop",
        "--propose",
    ]);

    assert!(!dir.path().join(".verify.yaml").exists());
}

#[test]
fn write_proposals_writes_verify_yaml() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.model(Model {
        proposals: vec![lint_from_makefile()],
        ..Model::default()
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint",
        "--no-desktop",
        "--write-proposals",
    ]);

    assert_eq!(code, 0);
    let written = fs::read_to_string(dir.path().join(".verify.yaml")).unwrap();
    assert!(written.contains("run: [make, test]"), "{written}");
    assert!(
        has_note(
            &r,
            "Wrote the proposal for lint to .verify.yaml. Run folio-verify again to run it."
        ),
        "{r}"
    );
}

#[test]
fn ungrounded_proposals_and_model_errors_are_notes() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let mut ungrounded = lint_from_makefile();
    ungrounded.evidence[0].text = "lint:".into();
    h.model(Model {
        proposals: vec![ungrounded],
        ..Model::default()
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint",
        "--no-desktop",
        "--propose",
    ]);
    assert_eq!(code, 0);
    assert_eq!(r["judgment"], serde_json::json!([]));
    assert!(
        has_note(
            &r,
            "The lint proposal was dropped: no evidence matches a line in the repository."
        ),
        "{r}"
    );

    h.model(Model {
        propose_err: Some("not found".into()),
        ..Model::default()
    });
    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test,lint",
        "--no-desktop",
        "--propose",
    ]);
    assert_eq!(code, 0);
    assert!(
        has_note(&r, "Proposals are not available: claude: not found"),
        "{r}"
    );
}

fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            let mut buf = [0u8; 1024];
            let _ = conn.read(&mut buf);
            let _ = conn.write_all(b"HTTP/1.0 200 OK\r\nContent-Length: 0\r\n\r\n");
        }
    });
    format!("http://{addr}/")
}

fn ui_fixture() -> TempDir {
    let dir = fixture("test:\n\t@true\n");
    let yaml = format!("ui:\n  dev_server: [\"false\"]\n  url: {}\n", serve());
    fs::write(dir.path().join(".verify.yaml"), yaml).unwrap();
    dir
}

fn page_ok() -> Result<Page, CaptureError> {
    Ok(Page {
        status: 200,
        ..Page::default()
    })
}

#[test]
fn ui_goals_do_not_enable_model_judgment_by_default() {
    let dir = ui_fixture();
    let mut h = harness();
    h.browser(page_ok());
    let model = h.model(Model::default());

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "ui",
        "--no-desktop",
        "--goal",
        "add a login form",
    ]);

    assert_eq!(code, 0);
    assert!(model.judged.lock().unwrap().is_empty());
    assert_eq!(r["judgment"], serde_json::json!([]));
}

#[test]
fn the_ui_check_runs_and_the_judge_reads_the_screenshot() {
    let dir = ui_fixture();
    let mut h = harness();
    h.browser(page_ok());
    let model = h.model(Model::default());

    let (code, r, stderr) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "ui",
        "--no-desktop",
        "--judge-ui",
        "--goal",
        "add a login form",
    ]);

    assert_eq!(code, 0, "{stderr}");
    assert_eq!(r["measured"]["checks"][0]["status"], "pass", "{r}");
    let judged = model.judged.lock().unwrap();
    assert_eq!(judged.len(), 1);
    assert_eq!(judged[0].goal, "add a login form");
    assert!(
        judged[0]
            .screenshot
            .starts_with(h.cache.join("folio-verify/screenshots"))
    );
    let judgment = r["judgment"].as_array().unwrap();
    assert_eq!(judgment.len(), 1);
    assert_eq!(judgment[0]["kind"], "ui");
    assert_eq!(judgment[0]["check"], "ui");
    assert_eq!(
        judgment[0]["evidence"],
        judged[0].screenshot.display().to_string()
    );
}

#[test]
fn the_ui_judge_needs_a_goal_and_the_model() {
    let dir = ui_fixture();
    let mut h = harness();
    h.browser(page_ok());
    let model = h.model(Model::default());

    h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "ui",
        "--no-desktop",
        "--judge-ui",
    ]);
    h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "ui",
        "--no-desktop",
        "--goal",
        "g",
    ]);

    assert!(model.judged.lock().unwrap().is_empty());
}

#[test]
fn a_ui_judge_error_is_a_note() {
    let dir = ui_fixture();
    let mut h = harness();
    h.browser(page_ok());
    h.model(Model {
        judge_err: Some("not found".into()),
        ..Model::default()
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "ui",
        "--no-desktop",
        "--judge-ui",
        "--goal",
        "g",
    ]);

    assert_eq!(code, 0);
    assert_eq!(r["judgment"], serde_json::json!([]));
    assert!(
        has_note(&r, "The UI judgment is not available: claude: not found"),
        "{r}"
    );
}

#[test]
fn a_skipped_ui_check_gets_no_judgment() {
    let dir = ui_fixture();
    let mut h = harness();
    h.browser(Err(CaptureError::Unavailable(
        "node is not installed".into(),
    )));
    let model = h.model(Model::default());

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "ui",
        "--no-desktop",
        "--judge-ui",
        "--goal",
        "g",
    ]);

    assert_eq!(code, 0);
    assert_eq!(r["measured"]["checks"][0]["status"], "skipped");
    assert!(model.judged.lock().unwrap().is_empty());
}

#[test]
fn no_cache_folder_skips_the_ui_check() {
    let dir = ui_fixture();
    let mut h = harness();
    h.browser(page_ok());
    h.env.cache_dir = None;

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "ui", "--no-desktop"]);

    assert_eq!(code, 0);
    assert_eq!(r["measured"]["checks"][0]["status"], "skipped");
    assert!(
        r["measured"]["checks"][0]["reason"]
            .as_str()
            .unwrap()
            .starts_with("no cache folder for screenshots"),
        "{r}"
    );
}

#[test]
fn a_ticket_gets_the_run_log() {
    let dir = fixture("test:\n\t@seq 1 500; exit 1\n");
    let mut h = harness();
    let calls = h.folio(Ran {
        stdout: "wl1\n".into(),
        stderr: String::new(),
        code: 0,
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--no-model",
        "--goal",
        "g",
        "--ticket",
        "abc",
        "--folio-project",
        "journ/folio/folio",
    ]);

    assert_eq!(code, 1);
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].0[2..4], ["attach", "wl1"]);
    assert!(calls[1].1.starts_with("1\n2\n") && calls[1].1.contains("\n500\n"));
    assert!(!r.to_string().contains("1\\n2\\n3\\n"), "{r}");
    assert_eq!(
        calls[0].0[..8],
        [
            "folio",
            "worklog",
            "write",
            "-",
            "--ticket",
            "abc",
            "--project",
            "journ/folio/folio"
        ]
    );
    let evidence = &calls[0].0[8..];
    assert_eq!(evidence[0], "--run-id");
    assert!(!evidence[1].is_empty());
    assert_eq!(
        evidence[2..],
        ["--passed", "0", "--failed", "1", "--checks", "test=fail"]
    );
    assert!(calls[0].1.contains("## folio-verify: 1 check failed"));
    assert!(calls[0].1.contains("- Goal: g"));
    assert!(
        has_note(&r, "Wrote the run log to ticket abc as work log wl1."),
        "{r}"
    );
}

#[test]
fn an_older_folio_still_gets_the_run_log() {
    let dir = fixture("test:\n\t@true\n");
    for (unknown, wanted) in [(&["--checks"][..], 2), (&["--run-id", "--checks"][..], 2)] {
        older_folio_gets_the_run_log(&dir, unknown, wanted);
    }
}

fn older_folio_gets_the_run_log(dir: &TempDir, unknown: &'static [&str], wanted: usize) {
    let mut h = harness();
    let calls = FolioCalls::default();
    let record = Arc::clone(&calls);
    h.env.folio = Box::new(move |argv: &[String], stdin: &str| {
        record
            .lock()
            .unwrap()
            .push((argv.to_vec(), stdin.to_string()));
        let refused = argv.iter().find(|arg| unknown.contains(&arg.as_str()));
        let known = refused.is_none();
        Ok(Ran {
            stdout: if known { "wl1\n".into() } else { String::new() },
            stderr: refused.map_or_else(String::new, |flag| {
                format!("error: unexpected argument '{flag}' found")
            }),
            code: if known { 0 } else { 2 },
        })
    });

    let (_, r, _) = h.full(&[
        "--repo",
        path(dir),
        "--scope",
        "test",
        "--no-desktop",
        "--ticket",
        "abc",
    ]);

    assert_eq!(calls.lock().unwrap().len(), wanted);
    assert!(
        has_note(&r, "Wrote the run log to ticket abc as work log wl1."),
        "{r}"
    );
}

#[test]
fn no_target_means_no_run_log() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let calls = h.folio(Ran::default());

    h.full(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn a_folio_failure_is_a_note_not_a_verdict() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.folio(Ran {
        stdout: String::new(),
        stderr: "folio: dial tcp: connection refused".into(),
        code: 1,
    });

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--plan",
        "p1",
    ]);

    assert_eq!(code, 0);
    assert!(
        has_note(
            &r,
            "folio is not available, so the run log was not written: folio: dial tcp: connection refused"
        ),
        "{r}"
    );
}

#[test]
fn run_log_flags_are_checked() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.folio(Ran::default());
    for args in [
        vec!["--ticket", "a", "--plan", "b"],
        vec!["--folio-project", "journ/folio/folio"],
    ] {
        let mut all = vec!["--repo", path(&dir), "--no-desktop"];
        all.extend(&args);
        let (code, _, stderr) = h.full(&all);
        assert_eq!(code, 2, "{args:?}");
        assert!(!stderr.is_empty());
    }
}

fn workspace_repo(b_test: &str, change: &[&str]) -> TempDir {
    let b_makefile = format!("test:\n\t{b_test}\n");
    repo(
        &[
            ("package.json", r#"{"name":"root","workspaces":["pkgs/*"]}"#),
            ("Makefile", "lint:\n\t@true\n"),
            ("pkgs/a/package.json", r#"{"name":"a"}"#),
            ("pkgs/a/Makefile", "test:\n\t@true\n"),
            ("pkgs/a/src.txt", "a"),
            (
                "pkgs/b/package.json",
                r#"{"name":"b","dependencies":{"a":"workspace:*"}}"#,
            ),
            ("pkgs/b/Makefile", &b_makefile),
            ("pkgs/c/package.json", r#"{"name":"c"}"#),
            ("pkgs/c/Makefile", "test:\n\t@true\n"),
        ],
        change,
    )
}

fn ran(r: &Value) -> Vec<String> {
    r["measured"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["status"] == "pass" || c["status"] == "fail")
        .map(|c| {
            format!(
                "{}:{}",
                c["package"].as_str().unwrap_or_default(),
                c["name"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn a_workspace_root_checks_touched_packages_and_their_dependents() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    let mut h = harness();

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "lint,test",
        "--no-desktop",
        "--no-model",
    ]);

    assert_eq!(code, 0);
    assert_eq!(ran(&r), [":lint", "pkgs/a:test", "pkgs/b:test"]);
}

#[test]
fn a_failing_dependent_fails_the_run_and_its_excerpt_names_the_package() {
    let dir = workspace_repo("@exit 1", &["pkgs/a/src.txt"]);
    let mut h = harness();
    h.model(Model::default());

    let (code, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--interpret",
    ]);

    assert_eq!(code, 1);
    let judgment = r["judgment"].as_array().unwrap();
    assert_eq!(judgment.len(), 1);
    assert_eq!(judgment[0]["package"], "pkgs/b");
}

#[test]
fn a_workspace_root_with_no_package_changes_checks_only_the_root() {
    let dir = workspace_repo("@true", &["README.md"]);
    let mut h = harness();

    let (_, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "lint,test",
        "--no-desktop",
        "--no-model",
    ]);

    for c in r["measured"]["checks"].as_array().unwrap() {
        assert!(c.get("package").is_none(), "{c}");
    }
}

const QUIET: [&str; 4] = ["--scope", "lint,test", "--no-desktop", "--no-model"];

fn select(dir: &TempDir, args: &[&str]) -> (i32, Value, String) {
    let mut argv = vec!["--repo", path(dir)];
    argv.extend(QUIET);
    argv.extend(args);
    harness().full(&argv)
}

fn commit(dir: &TempDir) {
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "change"]);
}

#[test]
fn a_base_gives_the_same_packages_before_and_after_the_commit() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    git(dir.path(), &["branch", "start"]);
    let want = [":lint", "pkgs/a:test", "pkgs/b:test"];

    let (_, before, _) = select(&dir, &["--base", "start"]);
    commit(&dir);
    let (_, after, _) = select(&dir, &["--base", "start"]);
    let (_, worktree, _) = select(&dir, &[]);

    assert_eq!(ran(&before), want);
    assert_eq!(ran(&after), want);
    assert_eq!(
        before["selection"]["packages"],
        after["selection"]["packages"]
    );
    assert_eq!(ran(&worktree), [":lint"]);
    assert!(
        has_note(
            &worktree,
            "No file differs from HEAD, so only the root checks ran. Use --base <ref> to cover committed changes, or --all for every package."
        ),
        "{worktree}"
    );
}

#[test]
fn the_report_gives_the_selection() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    git(dir.path(), &["branch", "start"]);
    commit(&dir);

    let (_, r, _) = select(&dir, &["--base", "start"]);

    let selection = &r["selection"];
    assert_eq!(selection["mode"], "base");
    assert_eq!(selection["base"], "start");
    for key in ["base_commit", "head_commit"] {
        assert_eq!(selection[key].as_str().unwrap().len(), 40, "{key}");
    }
    assert_ne!(selection["base_commit"], selection["head_commit"]);
    assert_eq!(
        selection["packages"],
        serde_json::json!([
            {"package": "pkgs/a", "reason": "changed files"},
            {"package": "pkgs/b", "reason": "depends on pkgs/a"}
        ])
    );
    assert_eq!(selection["excluded"], serde_json::json!(["pkgs/c"]));
}

#[test]
fn all_selects_every_package() {
    let dir = workspace_repo("@true", &[]);

    let (code, r, _) = select(&dir, &["--all"]);

    assert_eq!(code, 0);
    assert_eq!(
        ran(&r),
        [":lint", "pkgs/a:test", "pkgs/b:test", "pkgs/c:test"]
    );
    assert_eq!(r["selection"]["mode"], "all");
    assert_eq!(r["selection"]["packages"][2]["reason"], "--all");
    assert!(r["selection"].get("excluded").is_none());
}

#[test]
fn no_failure_is_not_the_same_as_complete() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    for (args, complete) in [
        (vec!["--scope", "test"], false),
        (vec!["--scope", "test,lint", "--skip", "lint"], false),
    ] {
        let mut argv = vec!["--repo", path(&dir), "--no-desktop"];
        argv.extend(args);
        let (code, r, _) = harness().full(&argv);
        assert_eq!((code, &r["complete"]), (0, &Value::Bool(complete)), "{r}");
    }
    let solo = fixture("test:\n\t@true\n");
    for (scope, skip, complete) in [
        ("test", "", true),
        ("test,lint", "", false),
        ("test,lint", "lint", true),
    ] {
        let (code, stdout, _) = harness().run(&[
            "--repo",
            path(&solo),
            "--no-desktop",
            "--scope",
            scope,
            "--skip",
            skip,
        ]);
        let r: Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!((code, &r["complete"]), (0, &Value::Bool(complete)), "{r}");
    }
}

#[test]
fn unusable_selections_exit_two() {
    let dir = test_file_repo();
    let file = dir.path().join("pkgs/a/src/x.test.ts");
    let file = file.to_str().unwrap();
    let plain = tempfile::tempdir().unwrap();
    for (dir, args, want) in [
        (
            &dir,
            vec!["--base", "missing"],
            "--base: \"missing\" is not a commit",
        ),
        (&dir, vec!["--base", ""], "--base: \"\" is not a commit"),
        (&dir, vec!["--base", "HEAD~1..HEAD"], "not a range"),
        (&dir, vec!["--base", "HEAD", "--all"], "--base and --all"),
        (
            &dir,
            vec!["--all", "--changed-only"],
            "--all and --changed-only",
        ),
        (
            &dir,
            vec!["--test", file, "--base", "HEAD"],
            "--test and --base",
        ),
        (&dir, vec!["--test", file, "--all"], "--test and --all"),
        (&plain, vec!["--base", "HEAD"], "is not in a git repository"),
    ] {
        let mut argv = vec!["--repo", path(dir), "--no-desktop"];
        argv.extend(&args);
        let (code, _, stderr) = harness().full(&argv);
        assert_eq!(code, 2, "{args:?}: {stderr}");
        assert!(stderr.contains(want), "{args:?}: {stderr}");
    }
}

#[test]
fn changed_only_leaves_out_removed_files() {
    let dir = repo(
        &[
            (
                ".verify.yaml",
                "checks:\n  lint:\n    run: [echo]\n    paths: true\n",
            ),
            ("a.ts", ""),
            ("b.ts", ""),
        ],
        &["b.ts"],
    );
    fs::remove_file(dir.path().join("a.ts")).unwrap();

    let (_, r, _) = select(&dir, &["--changed-only", "--base", "HEAD"]);

    assert_eq!(r["measured"]["checks"][0]["output"], "b.ts");
}

#[test]
fn the_text_report_and_the_run_log_give_the_selection() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    let mut h = harness();
    let calls = h.folio(Ran {
        stdout: "log1\n".into(),
        ..Ran::default()
    });
    let mut argv = vec!["--repo", path(&dir), "--format", "text", "--ticket", "t1"];
    argv.extend(QUIET);
    argv.extend(["--base", "HEAD"]);

    let (_, stdout, _) = h.run(&argv);

    let calls = calls.lock().unwrap();
    for text in [&stdout, &calls[0].1] {
        for want in [
            "changes since HEAD (",
            "2 of 3 packages",
            "not selected: pkgs/c",
            "incomplete",
        ] {
            assert!(text.contains(want), "missing {want:?}:\n{text}");
        }
    }
}

fn test_file_repo() -> TempDir {
    repo(
        &[
            ("package.json", r#"{"name":"root","workspaces":["pkgs/*"]}"#),
            ("Makefile", "lint:\n\t@true\ntest:\n\t@true\n"),
            ("pkgs/a/package.json", r#"{"name":"a"}"#),
            (
                "pkgs/a/.verify.yaml",
                "checks:\n  test:\n    run: [echo]\n    paths: true\n",
            ),
            ("pkgs/a/src/x.test.ts", ""),
            (
                "pkgs/b/package.json",
                r#"{"name":"b","dependencies":{"a":"workspace:*"}}"#,
            ),
            ("pkgs/b/Makefile", "test:\n\t@true\n"),
            ("pkgs/b/y.test.ts", ""),
        ],
        &["pkgs/a/src/x.test.ts"],
    )
}

#[test]
fn one_test_file_runs_only_that_file_in_its_package() {
    let dir = test_file_repo();
    let file = dir.path().join("pkgs/a/src/x.test.ts");
    let mut h = harness();

    let (code, r, stderr) = h.full(&[
        "--repo",
        path(&dir),
        "--test",
        file.to_str().unwrap(),
        "--no-desktop",
        "--no-model",
    ]);

    assert_eq!(code, 0, "{stderr}");
    let checks = r["measured"]["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["name"], "test");
    assert_eq!(checks[0]["package"], "pkgs/a");
    assert_eq!(checks[0]["status"], "pass");
    assert_eq!(checks[0]["output"], "src/x.test.ts");
    assert_eq!(checks[0]["scope"], "file");
}

#[test]
fn test_flag_errors_exit_two() {
    let dir = test_file_repo();
    let file = dir.path().join("pkgs/a/src/x.test.ts");
    let file = file.to_str().unwrap();
    let missing = dir.path().join("missing.test.ts");
    let folder = dir.path().join("pkgs/a/src");
    let outside = tempfile::tempdir().unwrap();
    let b = dir.path().join("pkgs/b/y.test.ts");
    let mut h = harness();
    for (args, want) in [
        (
            vec!["--test", file, "--scope", "lint"],
            "--test runs only the test check",
        ),
        (vec!["--test", file, "--skip", "lint"], "--test and --skip"),
        (
            vec!["--test", file, "--changed-only"],
            "--test and --changed-only",
        ),
        (vec!["--test", missing.to_str().unwrap()], "no such file"),
        (vec!["--test", folder.to_str().unwrap()], "is a directory"),
        (vec!["--test", path(&outside)], "outside the repo"),
        (
            vec!["--test", b.to_str().unwrap()],
            "pkgs/b: the test command",
        ),
    ] {
        let mut all = vec!["--repo", path(&dir), "--no-desktop", "--no-model"];
        all.extend(&args);
        let (code, _, stderr) = h.full(&all);
        assert_eq!(code, 2, "{args:?}: {stderr}");
        assert!(stderr.contains(want), "{args:?}: {stderr:?}, want {want:?}");
    }
}

#[test]
fn gaps_are_grouped_by_check() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    let mut h = harness();

    let (_, r, _) = h.full(&[
        "--repo",
        path(&dir),
        "--scope",
        "lint,test,security",
        "--no-desktop",
        "--no-model",
    ]);

    assert!(
        has_note(
            &r,
            "6 checks are not configured: lint (pkgs/a, pkgs/b), security (., pkgs/a, pkgs/b), test (.). Run folio-verify with --propose to get proposed commands."
        ),
        "{r}"
    );
}

#[test]
fn text_groups_checks_by_package() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    let mut h = harness();

    let (_, stdout, _) = h.run(&[
        "--repo",
        path(&dir),
        "--scope",
        "test",
        "--no-desktop",
        "--no-model",
        "--format",
        "text",
    ]);

    for want in ["\npkgs/a\n", "\npkgs/b\n"] {
        assert!(stdout.contains(want), "missing {want:?}:\n{stdout}");
    }
}

#[test]
fn plugin_install_writes_the_plugin_and_registers_it() {
    let config = tempfile::tempdir().unwrap();
    let dest = config.path().join("folio-verify/plugin");
    let settings = config.path().join("claude/settings.json");
    let mut h = harness();
    h.env.plugin_dir = Some(dest.clone());
    h.env.settings = Some(settings.clone());

    let (code, first, stderr) = h.run(&["plugin", "install"]);
    assert_eq!(code, 0, "{stderr}");
    let (code, second, _) = h.run(&["plugin", "install"]);
    assert_eq!(code, 0);

    assert!(first.contains(&format!(
        "Added it to CLAUDE_CODE_PLUGIN_DIRS in {}",
        settings.display()
    )));
    assert!(second.contains("already names it"));
    for name in [
        ".claude-plugin/plugin.json",
        "hooks/hooks.json",
        "hooks/reminder.sh",
        "skills/folio-verify/SKILL.md",
    ] {
        assert!(dest.join(name).exists(), "{name}");
    }
    let saved: Value = serde_json::from_str(&fs::read_to_string(settings).unwrap()).unwrap();
    assert_eq!(
        saved["env"]["CLAUDE_CODE_PLUGIN_DIRS"],
        dest.display().to_string()
    );
}

fn hook(h: &mut Harness, input: &str) -> (i32, String) {
    h.env.stdin = Box::new(io::Cursor::new(input.to_string().into_bytes()));
    let (code, stdout, _) = h.run(&["hook", "pre-tool-use"]);
    (code, stdout)
}

#[test]
fn the_hook_denies_a_check_command() {
    let mut h = harness();

    let (code, out) = hook(
        &mut h,
        r#"{"tool_name":"Bash","tool_input":{"command":"pnpm test"}}"#,
    );

    assert_eq!(code, 0);
    let decision: Value = serde_json::from_str(&out).unwrap();
    let output = &decision["hookSpecificOutput"];
    assert_eq!(output["hookEventName"], "PreToolUse");
    assert_eq!(output["permissionDecision"], "deny");
    assert!(
        output["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .contains("folio-verify")
    );
    assert!(out.contains("<what you changed>"), "{out}");
    assert!(out.ends_with("}\n"));
}

#[test]
fn the_hook_stays_quiet() {
    let mut h = harness();
    for input in [
        r#"{"tool_name":"Bash","tool_input":{"command":"pnpm install"}}"#,
        r#"{"tool_name":"Read","tool_input":{"file_path":"go test"}}"#,
        "not json",
    ] {
        assert_eq!(hook(&mut h, input), (0, String::new()), "{input}");
    }
}

#[test]
fn the_hook_allows_everything_inside_a_verify_run() {
    let mut h = harness();
    h.env.inner = true;

    let out = hook(
        &mut h,
        r#"{"tool_name":"Bash","tool_input":{"command":"go test ./..."}}"#,
    );

    assert_eq!(out, (0, String::new()));
}

#[test]
fn the_hook_recognizes_nx_and_node_from_either_agent() {
    let mut h = harness();
    for input in [
        r#"{"tool_name":"Bash","tool_input":{"command":"pnpm nx run-many -t build test:run -p web"}}"#,
        r#"{"hook_event_name":"PreToolUse","session_id":"codex","tool_name":"Bash","tool_input":{"command":"node --test"}}"#,
    ] {
        let (code, out) = hook(&mut h, input);
        assert_eq!(code, 0);
        let decision: Value = serde_json::from_str(&out).unwrap_or_default();
        assert_eq!(
            decision["hookSpecificOutput"]["permissionDecision"], "deny",
            "{input}"
        );
    }
}

#[test]
fn a_cancelled_run_stops_its_checks() {
    let dir = fixture("test:\n\t@sleep 30\n");
    let mut h = harness();
    let cancel = h.env.cancel.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        cancel.cancel();
    });
    let start = std::time::Instant::now();

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(code, 1);
    assert_eq!(r["measured"]["checks"][0]["status"], "fail");
}

const FALLOW_FAIL: &str = r#"{"verdict":"fail","dead_code":{"unused_exports":[{"path":"src/a.ts","export_name":"zz","line":7,"finding_id":"dc1:unused-export:1","introduced":true}]}}"#;

fn fallow_repo(change: &[&str], script: &str) -> TempDir {
    let dir = repo(
        &[
            ("Makefile", "lint:\n\t@true\ntest:\n\t@true\n"),
            (".fallowrc.json", "{}"),
            (".gitignore", "node_modules\n"),
            ("src/a.ts", "export const a = 1\n"),
        ],
        change,
    );
    let bin = dir.path().join("node_modules/.bin");
    fs::create_dir_all(&bin).unwrap();
    let file = bin.join("fallow");
    fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn says(output: &str, code: i32) -> String {
    format!("printf '%s ' \"$@\" > node_modules/args\necho '{output}'\nexit {code}")
}

#[test]
fn a_fallow_fail_is_commentary_and_does_not_fail_the_run() {
    let dir = fallow_repo(&["src/a.ts"], &says(FALLOW_FAIL, 1));
    let mut h = harness();

    let (code, stdout, stderr) = h.run(&["--repo", path(&dir), "--no-desktop"]);

    assert_eq!(code, 0, "{stderr}");
    let report: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(report["failed"], false);
    assert_eq!(
        report["commentary"],
        serde_json::json!({
            "tool": "fallow",
            "verdict": "fail",
            "findings": ["src/a.ts:7 unused-export: zz"]
        })
    );
    let args = fs::read_to_string(dir.path().join("node_modules/args")).unwrap();
    assert_eq!(args, "audit --base HEAD --format json --quiet ");
}

#[test]
fn fallow_audits_against_the_base() {
    let dir = fallow_repo(&["src/a.ts"], &says(FALLOW_FAIL, 1));
    git(dir.path(), &["branch", "start"]);
    commit(&dir);
    let mut h = harness();

    let (_, r, stderr) = h.full(&["--repo", path(&dir), "--no-desktop", "--base", "start"]);

    let args = fs::read_to_string(dir.path().join("node_modules/args")).expect(&stderr);
    let base = r["selection"]["base_commit"].as_str().unwrap();
    assert_eq!(args, format!("audit --base {base} --format json --quiet "));
}

#[test]
fn fallow_runs_only_with_the_lint_check_and_a_file_it_reads() {
    for (change, args) in [
        (vec!["src/a.ts"], vec!["--scope", "test"]),
        (vec!["src/a.ts"], vec!["--skip", "lint"]),
        (vec!["README.md"], vec![]),
        (vec![], vec![]),
    ] {
        let dir = fallow_repo(&change, &says(FALLOW_FAIL, 1));
        let mut h = harness();

        let mut argv = vec!["--repo", path(&dir), "--no-desktop"];
        argv.extend(&args);
        let (code, report, stderr) = h.full(&argv);

        assert_eq!(code, 0, "{stderr}");
        assert!(report.get("commentary").is_none(), "{change:?} {args:?}");
        assert!(!dir.path().join("node_modules/args").exists());
    }
}

#[test]
fn a_fallow_that_cannot_run_is_a_note() {
    let dir = fallow_repo(&["src/a.ts"], "echo 'bad base ref' >&2\nexit 2");
    let mut h = harness();

    let (code, report, stderr) = h.full(&["--repo", path(&dir), "--no-desktop"]);

    assert_eq!(code, 0, "{stderr}");
    assert!(report.get("commentary").is_none());
    let notes = report["notes"].to_string();
    assert!(
        notes.contains("The fallow commentary is not available") && notes.contains("bad base ref"),
        "{notes}"
    );
}

#[test]
fn fallow_commentary_reaches_the_text_report_and_the_run_log() {
    let dir = fallow_repo(&["src/a.ts"], &says(FALLOW_FAIL, 1));
    let mut h = harness();
    let calls = h.folio(Ran {
        stdout: "log1\n".into(),
        ..Ran::default()
    });

    let (code, stdout, stderr) = h.run(&[
        "--repo",
        path(&dir),
        "--no-desktop",
        "--format",
        "text",
        "--ticket",
        "t1",
    ]);

    assert_eq!(code, 0, "{stderr}");
    assert!(
        stdout.contains("commentary (fallow, fail):\n      src/a.ts:7 unused-export: zz\n"),
        "{stdout}"
    );
    let calls = calls.lock().unwrap();
    assert!(
        calls[0]
            .1
            .contains("## Commentary from fallow: fail\n\n- src/a.ts:7 unused-export: zz\n"),
        "{}",
        calls[0].1
    );
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|err| panic!("{err}: {text}"))
}

const LONG_FAILURE: &str = "test:\n\t@echo '---- a::b stdout ----'; seq 1 40; echo '---- c stdout ----'; echo other; exit 1\n";

#[test]
fn a_saved_run_and_one_failure_of_it_are_shown_again_without_a_check() {
    let dir = fixture(LONG_FAILURE);
    let mut h = harness();
    let repo = ["--repo", path(&dir)];
    let (code, first, _) = h.run(
        &[
            &repo[..],
            &["--no-desktop", "--scope", "test", "--goal", "g"],
        ]
        .concat(),
    );
    assert_eq!(code, 1);
    let id = json(&first)["run_id"].as_str().unwrap().to_string();
    fs::write(dir.path().join("Makefile"), "test:\n\t@touch ran\n").unwrap();

    let (code, shown, stderr) = h.run(&[&["show"], &repo[..]].concat());

    assert_eq!(code, 0, "{stderr}");
    let shown = json(&shown);
    assert_eq!(shown["run_id"], id.as_str());
    assert_eq!(shown["outcome"], "failed");
    assert_eq!(shown["goal"], "g");
    let diagnostic = &shown["failures"][0]["diagnostics"][0];
    assert_eq!(diagnostic["name"], "a::b");
    assert!(
        diagnostic["message"]
            .as_str()
            .unwrap()
            .contains("lines cut")
    );

    let failure = diagnostic["id"].as_str().unwrap();
    let (_, one, _) = h.run(&["show", &id[..6], "--diagnostic", failure]);
    let one = json(&one);
    assert_eq!(one["failures"].as_array().unwrap().len(), 1);
    assert_eq!(one["failures"][0]["check"], "test");
    assert!(
        one["failures"][0]["diagnostic"]["message"]
            .as_str()
            .unwrap()
            .contains("\n40")
    );

    let (_, text, _) = h.run(&["show", &id, "--diagnostic", failure, "--format", "text"]);
    assert!(text.contains("a::b") && !text.contains("other"), "{text}");
    let (code, _, stderr) = h.run(&["show", &id, "--diagnostic", "nope"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("has no diagnostic"), "{stderr}");
    assert!(!dir.path().join("ran").exists());
}

#[test]
fn the_runs_of_a_folder_are_listed_with_their_outcome() {
    let dir = fixture("test:\n\t@true\n");
    let other = fixture("test:\n\t@true\n");
    let mut h = harness();
    for (repo, scope) in [(&dir, "test"), (&other, "test"), (&dir, "test,lint")] {
        h.run(&["--repo", path(repo), "--no-desktop", "--scope", scope]);
    }

    let (_, listed, _) = h.run(&["runs", "--repo", path(&dir)]);
    let (_, text, _) = h.run(&[
        "runs",
        "--repo",
        path(&dir),
        "--limit",
        "1",
        "--format",
        "text",
    ]);

    let listed = json(&listed);
    assert_eq!(listed["total"], 2);
    assert_eq!(listed["runs"][0]["outcome"], "incomplete");
    assert_eq!(listed["runs"][1]["outcome"], "passed");
    assert!(
        text.contains("incomplete") && text.contains("1 more runs"),
        "{text}"
    );
}

#[test]
fn a_run_that_cannot_be_saved_says_so_and_keeps_its_exit_code() {
    for (recipe, want) in [("true", 0), ("false", 1)] {
        let dir = fixture(&format!("test:\n\t@{recipe}\n"));
        let mut h = harness();
        let file = h.cache.join("file");
        fs::write(&file, "").unwrap();
        h.env.runs_dir = Some(file.join("runs"));

        let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

        assert_eq!(code, want);
        assert!(
            r["notes"].to_string().contains("This run was not saved: "),
            "{r}"
        );
    }
}

#[test]
fn a_stopped_run_is_saved_as_cancelled() {
    let dir = fixture("test:\n\t@sleep 5\n");
    let mut h = harness();
    h.env.cancel.cancel();

    h.run(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);
    let (_, shown, _) = h.run(&["show", "--repo", path(&dir)]);

    assert_eq!(json(&shown)["outcome"], "cancelled");
}

#[test]
fn a_saved_run_says_if_the_files_changed_after_it() {
    let dir = repo(
        &[("Makefile", "test:\n\t@true\n"), ("a.txt", "one")],
        &["a.txt"],
    );
    let mut h = harness();
    let repo = ["--repo", path(&dir)];
    h.run(&[&repo[..], &["--no-desktop", "--scope", "test"]].concat());
    let show = |h: &mut Harness| json(&h.run(&[&["show"], &repo[..]].concat()).1);

    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "same files"]);
    let same = show(&mut h);
    fs::write(dir.path().join("a.txt"), "after the run").unwrap();
    let edited = show(&mut h);

    assert_eq!(same["current"], true, "{same}");
    assert!(same.get("changed_files").is_none());
    assert_eq!(edited["current"], false);
    assert_eq!(edited["changed_files"], serde_json::json!(["a.txt"]));
    let (_, listed, _) = h.run(&[&["runs"], &repo[..]].concat());
    assert_eq!(json(&listed)["runs"][0]["current"], false);
    let (_, text, _) = h.run(&[&["show"], &repo[..], &["--format", "text"]].concat());
    assert!(
        text.contains("not current") && text.contains("changed files: a.txt"),
        "{text}"
    );
}

#[test]
fn a_file_that_changes_during_the_run_gets_a_note() {
    let dir = repo(&[("Makefile", "test:\n\t@echo x > made.txt\n")], &[]);
    let mut h = harness();

    let (code, r, _) = h.full(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

    assert_eq!(code, 0);
    assert!(
        has_note(
            &r,
            "Files changed while the checks ran, so this run is not current: made.txt"
        ),
        "{r}"
    );
}

#[test]
fn outside_git_a_saved_run_is_not_called_current() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("Makefile"), "test:\n\t@true\n").unwrap();
    let mut h = harness();
    h.run(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);

    let (_, shown, _) = h.run(&["show", "--repo", path(&dir)]);

    let shown = json(&shown);
    assert!(shown["current"].is_null());
    assert!(!shown["current_reason"].as_str().unwrap().is_empty());
}

const ALL_PASS: &str = "types:\n\t@true\nlint:\n\t@true\ntest:\n\t@true\n";

fn outcome_of(makefile: &str, config: &str, args: &[&str]) -> (i32, Value) {
    let dir = fixture(makefile);
    if !config.is_empty() {
        fs::write(dir.path().join(".verify.yaml"), config).unwrap();
    }
    let argv = [&["--repo", path(&dir), "--no-desktop"], args].concat();
    let (code, stdout, stderr) = harness().run(&argv);
    assert!(!stdout.is_empty(), "{stderr}");
    (code, json(&stdout))
}

#[test]
fn a_run_passes_only_when_each_required_check_ran() {
    let required = "required: [lint, test]\n";
    let security = "required: [test, security]\n";
    for (config, args, outcome, missing) in [
        (required, &[][..], "passed", &[][..]),
        (required, &["--scope", "test"], "incomplete", &["lint"]),
        (required, &["--skip", "lint"], "incomplete", &["lint"]),
        (security, &[], "incomplete", &["security"]),
        ("", &[], "incomplete", &[]),
        ("", &["--scope", "test"], "passed", &[]),
        (
            "",
            &["--scope", "test", "--skip", "test"],
            "incomplete",
            &[],
        ),
        ("required: []\n", &[], "passed", &[]),
        (
            "required: []\n",
            &["--scope", "security"],
            "incomplete",
            &[],
        ),
    ] {
        let (code, r) = outcome_of(ALL_PASS, config, args);

        let found: Vec<&str> = r["missing_required"]
            .as_array()
            .map(|names| names.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        assert_eq!(
            (code, r["outcome"].as_str(), &found[..]),
            (0, Some(outcome), missing),
            "{config:?} {args:?}: {r}"
        );
        assert_eq!(r["complete"], outcome == "passed", "{r}");
    }
}

#[test]
fn a_failure_an_error_and_a_missing_check_are_different_outcomes() {
    let broken = "checks:\n  lint:\n    run: [folio-no-such-tool]\n";
    let failing = "test:\n\t@false\n";
    for (makefile, config, scope, outcome) in [
        (failing, "", "test", "failed"),
        (failing, "required: [lint]\n", "test", "failed"),
        ("test:\n\t@true\n", broken, "test,lint", "error"),
        (failing, broken, "test,lint", "failed"),
    ] {
        let (code, r) = outcome_of(makefile, config, &["--scope", scope]);

        assert_eq!((code, r["outcome"].as_str()), (1, Some(outcome)), "{r}");
        assert_eq!(r["failed"], true);
    }
}

#[test]
fn a_package_uses_the_required_checks_of_the_root_until_it_names_its_own() {
    let dir = workspace_repo("@true", &["pkgs/a/src.txt"]);
    fs::write(dir.path().join(".verify.yaml"), "required: [lint]\n").unwrap();
    let args = ["--repo", path(&dir), "--no-desktop"];
    let missing = || json(&harness().run(&args).1)["missing_required"].clone();

    assert_eq!(missing(), serde_json::json!(["pkgs/a:lint", "pkgs/b:lint"]));
    for package in ["a", "b"] {
        let file = dir.path().join(format!("pkgs/{package}/.verify.yaml"));
        fs::write(file, "required: [test]\n").unwrap();
    }
    assert!(missing().is_null(), "{}", missing());
}

#[test]
fn one_test_file_does_not_replace_the_required_checks() {
    let dir = test_file_repo();
    fs::write(dir.path().join(".verify.yaml"), "required: [test]\n").unwrap();
    let file = dir.path().join("pkgs/a/src/x.test.ts");

    let (_, stdout, stderr) = harness().run(&[
        "--repo",
        path(&dir),
        "--no-desktop",
        "--test",
        file.to_str().unwrap(),
    ]);

    assert!(!stdout.is_empty(), "{stderr}");
    let r = json(&stdout);
    assert_ne!(r["outcome"], "passed");
    assert_eq!(r["missing_required"], serde_json::json!(["pkgs/a:test"]));
}

#[test]
fn a_wrong_required_list_exits_two() {
    for (config, want) in [
        ("required: [format]\n", "unknown check"),
        (
            "required: [lint]\nchecks:\n  lint:\n    skip: true\n",
            "lint: is required, so it cannot be skipped",
        ),
    ] {
        let dir = fixture(ALL_PASS);
        fs::write(dir.path().join(".verify.yaml"), config).unwrap();

        let (code, _, stderr) = harness().run(&["--repo", path(&dir), "--no-desktop"]);

        assert_eq!(code, 2);
        assert!(stderr.contains(want), "{stderr}");
    }
}

#[test]
fn the_text_report_and_the_run_log_give_the_outcome() {
    let dir = fixture(ALL_PASS);
    fs::write(
        dir.path().join(".verify.yaml"),
        "required: [test, security]\n",
    )
    .unwrap();
    let mut h = harness();
    let calls = h.folio(Ran {
        stdout: "log1\n".into(),
        ..Ran::default()
    });

    let (_, stdout, _) = h.run(&[
        "--repo",
        path(&dir),
        "--no-desktop",
        "--format",
        "text",
        "--ticket",
        "t1",
    ]);

    let calls = calls.lock().unwrap();
    for text in [&stdout, &calls[0].1] {
        for want in [
            "outcome: incomplete",
            "required checks that did not run: security",
        ] {
            assert!(text.contains(want), "missing {want:?}:\n{text}");
        }
    }
}

const DOWN: &str = "storage error: no workspace";

fn folio_with(h: &mut Harness, listed: &str, write: Ran) -> FolioCalls {
    let calls = FolioCalls::default();
    let record = Arc::clone(&calls);
    let listed = listed.to_string();
    h.env.folio = Box::new(move |argv: &[String], stdin: &str| {
        record
            .lock()
            .unwrap()
            .push((argv.to_vec(), stdin.to_string()));
        Ok(match argv[2].as_str() {
            "list" => Ran {
                stdout: listed.clone(),
                ..Ran::default()
            },
            _ => write.clone(),
        })
    });
    calls
}

fn lost_run(h: &mut Harness, dir: &TempDir) -> String {
    h.folio(Ran {
        stderr: DOWN.into(),
        code: 1,
        ..Ran::default()
    });
    let (_, r, _) = h.full(&[
        "--repo",
        path(dir),
        "--scope",
        "test",
        "--no-desktop",
        "--ticket",
        "t1",
        "--folio-project",
        "p1",
    ]);
    let id = r["run_id"].as_str().unwrap().to_string();
    let hint = format!("Send it later with folio-verify send {id}");
    assert!(r["notes"].to_string().contains(&hint), "{r}");
    id
}

fn written() -> Ran {
    Ran {
        stdout: "wl7\n".into(),
        ..Ran::default()
    }
}

#[test]
fn a_run_that_folio_did_not_get_is_sent_later_with_its_own_time() {
    let dir = fixture("test:\n\t@false\n");
    let mut h = harness();
    let id = lost_run(&mut h, &dir);
    let calls = folio_with(&mut h, "[]", written());

    let (code, stdout, stderr) = h.run(&["send", &id]);

    assert_eq!(code, 0, "{stderr}");
    assert!(
        stdout.contains("Wrote the run log to ticket t1 as work log wl7."),
        "{stdout}"
    );
    assert!(
        stdout.contains("complete output of failed checks is not saved"),
        "{stdout}"
    );
    let calls = calls.lock().unwrap();
    let writes: Vec<_> = calls
        .iter()
        .filter(|(argv, _)| argv[2] == "write")
        .collect();
    assert_eq!((calls.len(), writes.len()), (2, 1));
    let (argv, body) = writes[0];
    let value = |flag: &str| {
        let at = argv.iter().position(|arg| arg == flag).unwrap();
        argv[at + 1].as_str()
    };
    assert_eq!(value("--ticket"), "t1");
    assert_eq!(value("--project"), "p1");
    assert_eq!(value("--run-id"), id);
    assert_eq!(value("--failed"), "1");
    assert!(chrono::DateTime::parse_from_rfc3339(value("--ran-at")).is_ok());
    assert!(body.contains(&format!("- Run: `{id}`")), "{body}");
    assert!(body.contains("sent to folio later"), "{body}");
}

#[test]
fn a_run_that_folio_already_has_is_not_sent_again() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let id = lost_run(&mut h, &dir);
    let listed = format!(
        r#"[{{"id":"wl1","meta":{{"run_id":"other"}}}},{{"id":"wl2","meta":{{"run_id":"{id}"}}}}]"#
    );
    let calls = folio_with(&mut h, &listed, written());

    let (code, stdout, _) = h.run(&["send", "--repo", path(&dir)]);

    assert_eq!(code, 0);
    assert!(
        stdout.contains("already has") && stdout.contains("wl2"),
        "{stdout}"
    );
    assert!(
        calls
            .lock()
            .unwrap()
            .iter()
            .all(|(argv, _)| argv[2] == "list")
    );
}

#[test]
fn a_run_is_sent_to_another_ticket_or_plan_when_one_is_given() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    h.run(&["--repo", path(&dir), "--scope", "test", "--no-desktop"]);
    let calls = folio_with(&mut h, "[]", written());
    let repo = path(&dir);

    let (code, _, stderr) = h.run(&["send", "--repo", repo]);
    assert_eq!(code, 2);
    assert!(stderr.contains("Give --ticket or --plan"), "{stderr}");
    assert!(calls.lock().unwrap().is_empty());

    let (code, stdout, _) = h.run(&["send", "--repo", repo, "--plan", "big"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("to plan big"), "{stdout}");
    let (code, _, _) = h.run(&["send", "--repo", repo, "--plan", "big", "--ticket", "t"]);
    assert_eq!(code, 2);
}

#[test]
fn a_run_is_not_sent_when_folio_cannot_list_its_logs_or_store_its_time() {
    let dir = fixture("test:\n\t@true\n");
    let mut h = harness();
    let id = lost_run(&mut h, &dir);
    let failed = |code, stderr: &str| Ran {
        stderr: stderr.into(),
        code,
        ..Ran::default()
    };

    let calls = h.folio(failed(1, DOWN));
    let (code, _, stderr) = h.run(&["send", &id]);
    assert_eq!(code, 2);
    assert!(stderr.contains(DOWN), "{stderr}");
    assert_eq!(calls.lock().unwrap().len(), 1);

    let old = failed(2, "error: unexpected argument '--ran-at' found");
    let calls = folio_with(&mut h, "[]", old);
    let (code, _, stderr) = h.run(&["send", &id]);
    assert_eq!(code, 2);
    assert!(stderr.contains("Install the current folio"), "{stderr}");
    assert_eq!(calls.lock().unwrap().len(), 2);
}
