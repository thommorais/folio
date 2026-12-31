use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;

use folio_domain::{DomainError, DomainResult};
use verify_events::Outcome;

use crate::shell_path;

#[derive(Clone, Debug)]
pub struct VerifyCheck {
    pub name: String,
    pub command: String,
    pub source: String,
    pub status: String,
    pub output: String,
    pub duration_ms: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct VerifyRun {
    pub id: String,
    pub goal: String,
    pub repo: String,
    pub status: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub checks: Vec<VerifyCheck>,
    pub judgments: Vec<String>,
    pub not_configured: Vec<String>,
    pub skipped: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct VerifyCheckJson {
    #[serde(default)]
    name: String,
    #[serde(default)]
    package: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    output: String,
    #[serde(default, alias = "duration_ms", alias = "durationMs")]
    duration: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
struct VerifyReportJson {
    #[serde(default)]
    run_id: Option<String>,
    #[serde(default)]
    outcome: Option<Outcome>,
    #[serde(default)]
    failed: bool,
    #[serde(default)]
    passed: Vec<Value>,
    #[serde(default)]
    checks: Vec<VerifyCheckJson>,
    #[serde(default)]
    failures: Vec<VerifyCheckJson>,
    #[serde(default)]
    not_configured: Vec<String>,
    #[serde(default)]
    skipped: Vec<SkipJson>,
    #[serde(default)]
    judgment: Vec<JudgmentJson>,
    #[serde(default)]
    goal: Option<String>,
    #[serde(default)]
    repo: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct SkipJson {
    #[serde(default)]
    check: String,
    #[serde(default)]
    reason: String,
}

#[derive(Debug, Default, Deserialize)]
struct JudgmentJson {
    #[serde(default)]
    check: String,
    #[serde(default)]
    package: String,
    #[serde(default)]
    verdict: String,
}

pub fn label(package: &str, name: &str) -> String {
    if package.is_empty() {
        name.to_string()
    } else {
        format!("{package}:{name}")
    }
}

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

const BINARY: &str = "folio-verify";
const SHELL_TIMEOUT: Duration = Duration::from_secs(10);

pub fn search_path() -> &'static OsStr {
    static PATH: OnceLock<OsString> = OnceLock::new();
    PATH.get_or_init(|| {
        let shell = std::env::var_os("SHELL").unwrap_or_else(|| "/bin/zsh".into());
        shell_path::choose(
            std::env::var_os("PATH").unwrap_or_default(),
            BINARY,
            Path::new(&shell),
            SHELL_TIMEOUT,
        )
    })
}

pub fn find_binary() -> Option<PathBuf> {
    shell_path::find(search_path(), BINARY)
}

fn check_of(json: &VerifyCheckJson, fallback_status: &str) -> VerifyCheck {
    VerifyCheck {
        name: if json.name.is_empty() {
            json.command.clone()
        } else {
            label(&json.package, &json.name)
        },
        command: json.command.clone(),
        source: json.source.clone(),
        status: if json.status.is_empty() {
            fallback_status.to_string()
        } else {
            json.status.clone()
        },
        output: json.output.clone(),
        duration_ms: json.duration,
    }
}

fn passed_check(value: &Value) -> VerifyCheck {
    match value {
        Value::String(name) => VerifyCheck {
            name: name.clone(),
            command: String::new(),
            source: String::new(),
            status: "pass".to_string(),
            output: String::new(),
            duration_ms: None,
        },
        other => VerifyCheck {
            name: other
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            command: other
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            source: other
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            status: "pass".to_string(),
            output: other
                .get("output")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            duration_ms: other.get("duration_ms").and_then(Value::as_u64),
        },
    }
}

pub fn parse_report(body: &str, root: &Path, id: &str) -> DomainResult<VerifyRun> {
    let report: VerifyReportJson = serde_json::from_str(body)
        .map_err(|error| DomainError::Sync(format!("verify returned invalid JSON: {error}")))?;

    let mut checks: Vec<VerifyCheck> = report
        .checks
        .iter()
        .map(|check| check_of(check, "pass"))
        .collect();
    if checks.is_empty() {
        checks.extend(report.passed.iter().map(passed_check));
        checks.extend(report.failures.iter().map(|check| check_of(check, "fail")));
    }
    if report.failed && !checks.iter().any(|check| check.status == "fail") {
        for name in &report.not_configured {
            checks.push(VerifyCheck {
                name: name.clone(),
                command: String::new(),
                source: String::new(),
                status: "not_configured".to_string(),
                output: String::new(),
                duration_ms: None,
            });
        }
    }

    let goal = report.goal.clone().unwrap_or_else(|| {
        root.file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "workspace".to_string())
    });
    let repo = report
        .repo
        .clone()
        .or_else(|| {
            root.file_name()
                .map(|name| name.to_string_lossy().to_string())
        })
        .unwrap_or_default();

    Ok(VerifyRun {
        id: report.run_id.clone().unwrap_or_else(|| id.to_string()),
        goal,
        repo,
        status: match report.outcome {
            Some(outcome) => outcome.as_str(),
            None if report.failed => "failed",
            None => "passed",
        }
        .to_string(),
        started_at: Utc::now(),
        finished_at: Some(Utc::now()),
        checks,
        judgments: report
            .judgment
            .iter()
            .map(|judgment| {
                if judgment.check.is_empty() {
                    judgment.verdict.clone()
                } else {
                    format!(
                        "{}: {}",
                        label(&judgment.package, &judgment.check),
                        judgment.verdict
                    )
                }
            })
            .collect(),
        not_configured: report.not_configured,
        skipped: report
            .skipped
            .iter()
            .map(|skip| {
                if skip.reason.is_empty() {
                    skip.check.clone()
                } else {
                    format!("{} ({})", skip.check, skip.reason)
                }
            })
            .collect(),
    })
}

fn collect(
    program: &Path,
    arguments: &[&str],
    root: &Path,
    timeout: Duration,
) -> DomainResult<(String, String)> {
    let mut child = Command::new(program)
        .args(arguments)
        .env("PATH", search_path())
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| DomainError::Sync(format!("cannot run {}: {error}", program.display())))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| DomainError::Sync("verify stdout is not captured".to_string()))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| DomainError::Sync("verify stderr is not captured".to_string()))?;
    let stdout_reader = thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stdout.read_to_end(&mut buffer);
        buffer
    });
    let stderr_reader = thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stderr.read_to_end(&mut buffer);
        buffer
    });

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(DomainError::Sync(format!(
                    "folio-verify did not finish within {}s",
                    timeout.as_secs()
                )));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(DomainError::Sync(format!(
                    "cannot wait for folio-verify: {error}"
                )));
            }
        }
    }

    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
    Ok((
        String::from_utf8_lossy(&stdout).to_string(),
        String::from_utf8_lossy(&stderr).to_string(),
    ))
}

pub fn with_reported(mut runs: Vec<VerifyRun>, reported: Option<VerifyRun>) -> Vec<VerifyRun> {
    if let Some(reported) = reported
        && !runs.iter().any(|run| run.id == reported.id)
    {
        runs.push(reported);
    }
    runs.sort_by_key(|run| std::cmp::Reverse(run.started_at));
    runs
}

pub fn run(root: &Path) -> DomainResult<VerifyRun> {
    run_with_timeout(root, DEFAULT_TIMEOUT)
}

pub fn run_with_timeout(root: &Path, timeout: Duration) -> DomainResult<VerifyRun> {
    let binary = find_binary()
        .ok_or_else(|| DomainError::Sync("folio-verify is not on PATH".to_string()))?;
    let started = SystemTime::now();
    let (stdout, stderr) = collect(&binary, &["--format", "json", "--no-model"], root, timeout)?;
    let stdout = stdout.trim().to_string();
    if stdout.is_empty() {
        return Err(DomainError::Sync(format!(
            "folio-verify produced no JSON: {}",
            stderr.trim()
        )));
    }
    let mut run = parse_report(
        &stdout,
        root,
        &format!(
            "verify-{}",
            started
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_millis())
                .unwrap_or_default()
        ),
    )?;
    run.started_at = DateTime::<Utc>::from(started);
    run.finished_at = Some(Utc::now());
    Ok(run)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{parse_report, with_reported};

    #[test]
    fn parses_the_compact_passed_report() {
        let run = parse_report(
            r#"{"failed":false,"passed":["test","lint"]}"#,
            Path::new("/tmp/folio"),
            "vr_1",
        )
        .unwrap();

        assert_eq!(run.status, "passed");
        assert_eq!(run.checks.len(), 2);
        assert_eq!(run.checks[0].name, "test");
        assert_eq!(run.checks[0].status, "pass");
        assert_eq!(run.repo, "folio");
    }

    #[test]
    fn reads_the_outcome_of_a_report() {
        let run = parse_report(
            r#"{"outcome":"incomplete","failed":false,"passed":["test"],"complete":false}"#,
            Path::new("/tmp/folio"),
            "vr_1",
        )
        .unwrap();

        assert_eq!(run.status, "incomplete");
    }

    #[test]
    fn parses_the_compact_failed_report() {
        let run = parse_report(
            r#"{"failed":true,"passed":["lint","apps/web:types"],"failures":[{"name":"test","package":"apps/web","status":"fail","command":"make test","source":"Makefile","exit_code":2,"duration_ms":1200,"output":"boom","scope":"all"}],"not_configured":["security"],"skipped":[{"check":"ui","reason":"node is not installed"}],"judgment":[{"kind":"failure","check":"test","package":"apps/web","verdict":"The test check failed.","lines":["boom"]},{"kind":"ui","verdict":"The page shows the form."}],"notes":["1 check is not configured: security."]}"#,
            Path::new("/tmp/folio"),
            "vr_2",
        )
        .unwrap();

        assert_eq!(run.status, "failed");
        assert_eq!(run.checks.len(), 3);
        assert_eq!(run.checks[1].name, "apps/web:types");
        assert_eq!(run.checks[2].name, "apps/web:test");
        assert_eq!(run.checks[2].status, "fail");
        assert_eq!(run.checks[2].command, "make test");
        assert_eq!(run.checks[2].output, "boom");
        assert_eq!(run.checks[2].duration_ms, Some(1200));
        assert_eq!(run.not_configured, vec!["security".to_string()]);
        assert_eq!(run.skipped, vec!["ui (node is not installed)".to_string()]);
        assert_eq!(
            run.judgments,
            vec![
                "apps/web:test: The test check failed.".to_string(),
                "The page shows the form.".to_string()
            ]
        );
    }

    #[test]
    fn reports_a_missing_not_configured_check_as_failed_evidence() {
        let run = parse_report(
            r#"{"failed":true,"passed":[],"not_configured":["test"]}"#,
            Path::new("/tmp/folio"),
            "vr_3",
        )
        .unwrap();

        assert_eq!(run.checks.len(), 1);
        assert_eq!(run.checks[0].status, "not_configured");
    }

    #[test]
    fn lists_a_streamed_run_once_and_a_run_that_did_not_stream() {
        let parse = |body: &str| parse_report(body, Path::new("/tmp/folio"), "vr_5").unwrap();
        let streamed = parse(r#"{"run_id":"r1","failed":true}"#);
        let quiet = parse(r#"{"failed":false}"#);
        let ids =
            |runs: Vec<super::VerifyRun>| runs.into_iter().map(|run| run.id).collect::<Vec<_>>();

        assert_eq!(streamed.id, "r1");
        assert_eq!(quiet.id, "vr_5");
        assert_eq!(
            ids(with_reported(
                vec![streamed.clone()],
                Some(streamed.clone())
            )),
            ["r1"]
        );
        assert_eq!(
            ids(with_reported(vec![streamed.clone()], Some(quiet))),
            ["vr_5", "r1"]
        );
        assert_eq!(ids(with_reported(vec![streamed], None)), ["r1"]);
    }

    #[test]
    fn rejects_output_that_is_not_json() {
        assert!(parse_report("make: nothing to be done", Path::new("/tmp"), "vr_4").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn kills_a_child_that_outlives_the_timeout() {
        let folder = tempfile::tempdir().unwrap();
        let started = std::time::Instant::now();

        let result = super::collect(
            Path::new("/bin/sh"),
            &["-c", "sleep 5"],
            folder.path(),
            std::time::Duration::from_millis(200),
        );

        assert!(result.is_err());
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        assert!(result.unwrap_err().to_string().contains("did not finish"));
    }
}
