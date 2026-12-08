use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;

use folio_domain::{DomainError, DomainResult};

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
    failed: bool,
    #[serde(default)]
    passed: Vec<Value>,
    #[serde(default)]
    checks: Vec<VerifyCheckJson>,
    #[serde(default)]
    failed_checks: Vec<VerifyCheckJson>,
    #[serde(default)]
    not_configured: Vec<String>,
    #[serde(default)]
    skipped: Vec<String>,
    #[serde(default)]
    judgments: Vec<Value>,
    #[serde(default)]
    goal: Option<String>,
    #[serde(default)]
    repo: Option<String>,
}

pub fn find_binary() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join("folio-verify");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn check_of(json: &VerifyCheckJson, fallback_status: &str) -> VerifyCheck {
    VerifyCheck {
        name: if json.name.is_empty() {
            json.command.clone()
        } else {
            json.name.clone()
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
        checks.extend(
            report
                .failed_checks
                .iter()
                .map(|check| check_of(check, "fail")),
        );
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
        id: id.to_string(),
        goal,
        repo,
        status: if report.failed {
            "failed".to_string()
        } else {
            "passed".to_string()
        },
        started_at: Utc::now(),
        finished_at: Some(Utc::now()),
        checks,
        judgments: report
            .judgments
            .iter()
            .map(|judgment| match judgment {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .collect(),
        not_configured: report.not_configured,
        skipped: report.skipped,
    })
}

pub fn run(root: &Path) -> DomainResult<VerifyRun> {
    let binary = find_binary()
        .ok_or_else(|| DomainError::Sync("folio-verify is not on PATH".to_string()))?;
    let started = SystemTime::now();
    let output = Command::new(&binary)
        .arg("--format")
        .arg("json")
        .arg("--no-model")
        .arg("--no-desktop")
        .current_dir(root)
        .output()
        .map_err(|error| DomainError::Sync(format!("cannot run folio-verify: {error}")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if stdout.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr);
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

    use super::parse_report;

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
    fn parses_failed_checks_and_judgments() {
        let run = parse_report(
            r#"{"failed":true,"passed":["lint"],"failed_checks":[{"name":"test","command":"make test","source":"make","status":"fail","output":"boom","duration_ms":1200}],"judgments":["looks risky"],"skipped":["slow"],"goal":"Ship it"}"#,
            Path::new("/tmp/folio"),
            "vr_2",
        )
        .unwrap();

        assert_eq!(run.status, "failed");
        assert_eq!(run.goal, "Ship it");
        assert_eq!(run.checks[1].name, "test");
        assert_eq!(run.checks[1].status, "fail");
        assert_eq!(run.checks[1].duration_ms, Some(1200));
        assert_eq!(run.judgments, vec!["looks risky".to_string()]);
        assert_eq!(run.skipped, vec!["slow".to_string()]);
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
    fn rejects_output_that_is_not_json() {
        assert!(parse_report("make: nothing to be done", Path::new("/tmp"), "vr_4").is_err());
    }
}
