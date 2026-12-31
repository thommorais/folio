use std::fmt::Write as _;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::thread;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use verify_events::{Check, Status};

use crate::check::FILE_SCOPE;
use crate::plan::SKIP_REASON;
use crate::profile::Check as Kind;
use crate::report::{Report, duration};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Target {
    pub ticket: String,
    pub plan: String,
    pub project: String,
}

impl Target {
    pub fn is_set(&self) -> bool {
        !self.ticket.is_empty() || !self.plan.is_empty()
    }

    fn args(&self) -> Vec<String> {
        let mut args: Vec<String> = if self.ticket.is_empty() {
            vec!["--plan".into(), self.plan.clone()]
        } else {
            vec!["--ticket".into(), self.ticket.clone()]
        };
        if !self.project.is_empty() {
            args.extend(["--project".into(), self.project.clone()]);
        }
        args
    }

    pub fn name(&self) -> String {
        if self.ticket.is_empty() {
            format!("plan {}", self.plan)
        } else {
            format!("ticket {}", self.ticket)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ran {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

pub struct Evidence {
    pub run_id: String,
    pub passed: usize,
    pub failed: usize,
    pub checks: String,
    pub ran_at: Option<DateTime<Utc>>,
}

impl Evidence {
    pub fn of(report: &Report, run_id: &str) -> Self {
        let count = |status| {
            report
                .measured
                .checks
                .iter()
                .filter(|check| check.status == status)
                .count()
        };
        Self {
            run_id: run_id.to_string(),
            passed: count(Status::Pass),
            failed: count(Status::Fail),
            checks: covered(&report.measured.checks),
            ran_at: None,
        }
    }

    fn args(&self) -> [String; 6] {
        [
            "--run-id".into(),
            self.run_id.clone(),
            "--passed".into(),
            self.passed.to_string(),
            "--failed".into(),
            self.failed.to_string(),
        ]
    }
}

fn covered(checks: &[Check]) -> String {
    Kind::ALL
        .iter()
        .filter_map(|kind| {
            let same: Vec<&Check> = checks
                .iter()
                .filter(|check| check.name == kind.as_str())
                .collect();
            let has = |status| same.iter().any(|check| check.status == status);
            let partial = same
                .iter()
                .any(|check| check.scope == FILE_SCOPE || check.reason == SKIP_REASON);
            let status = if has(Status::Fail) {
                Status::Fail
            } else if partial {
                return None;
            } else {
                [Status::Pass, Status::Skipped, Status::NotConfigured]
                    .into_iter()
                    .find(|status| has(*status))?
            };
            Some(format!("{kind}={status}"))
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Logged {
    pub id: String,
    pub note: String,
}

impl Logged {
    fn none(note: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            note: note.into(),
        }
    }
}

pub fn log(
    target: &Target,
    evidence: &Evidence,
    body: &str,
    run: &dyn Fn(&[String], &str) -> io::Result<Ran>,
) -> Logged {
    let mut argv: Vec<String> = ["folio", "worklog", "write", "-"]
        .map(String::from)
        .to_vec();
    argv.extend(target.args());
    if let Some(at) = evidence.ran_at {
        argv.extend([
            "--ran-at".into(),
            at.to_rfc3339_opts(SecondsFormat::Millis, true),
        ]);
    }
    let counted = [&argv[..], &evidence.args()].concat();
    let checked = [&counted[..], &["--checks".into(), evidence.checks.clone()]].concat();
    let refused = |ran: &Ran, flag: &str| {
        ran.code == 2
            && ran
                .stderr
                .contains(&format!("unexpected argument '{flag}'"))
    };
    let ran = run(&checked, body)
        .and_then(|ran| match refused(&ran, "--checks") {
            true => run(&counted, body),
            false => Ok(ran),
        })
        .and_then(|ran| match refused(&ran, "--run-id") {
            true => run(&argv, body),
            false => Ok(ran),
        });
    let ran = match ran {
        Ok(ran) => ran,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Logged::none("folio is not installed, so the run log was not written.");
        }
        Err(err) => {
            return Logged::none(format!(
                "folio is not available, so the run log was not written: {err}"
            ));
        }
    };
    if refused(&ran, "--ran-at") {
        return Logged::none(
            "this folio cannot store when the run happened, so the run log was not written. Install the current folio.",
        );
    }
    let stderr = ran.stderr.trim();
    match ran.code {
        0 => {
            let id = ran.stdout.trim().lines().next().unwrap_or_default();
            Logged {
                id: id.into(),
                note: format!("Wrote the run log to {} as work log {id}.", target.name()),
            }
        }
        2 => Logged::none(format!(
            "folio refused the command, so the run log was not written: {stderr}"
        )),
        3 => Logged::none(format!(
            "folio did not find {}, so the run log was not written.",
            target.name()
        )),
        4 => Logged::none(format!(
            "folio refused the run log, so it was not written: {stderr}"
        )),
        _ => Logged::none(format!(
            "folio is not available, so the run log was not written: {stderr}"
        )),
    }
}

pub fn logged_before(
    target: &Target,
    run_id: &str,
    run: &dyn Fn(&[String], &str) -> io::Result<Ran>,
) -> Result<Option<String>, String> {
    let mut argv: Vec<String> = ["folio", "worklog", "list", "--all", "--json"]
        .map(String::from)
        .to_vec();
    argv.extend(target.args());
    let unknown =
        |reason: &str| format!("cannot read the work logs of {}: {reason}", target.name());
    let ran = run(&argv, "").map_err(|err| unknown(&err.to_string()))?;
    if ran.code != 0 {
        return Err(unknown(ran.stderr.trim()));
    }
    let logs: Vec<Value> =
        serde_json::from_str(&ran.stdout).map_err(|err| unknown(&err.to_string()))?;
    Ok(logs
        .iter()
        .find(|log| log["meta"]["run_id"] == run_id)
        .map(|log| log["id"].as_str().unwrap_or_default().to_string()))
}

#[derive(Deserialize)]
struct Kept {
    cut: bool,
    redacted: usize,
}

pub fn keep_outputs(
    target: &Target,
    log: &str,
    checks: &[Check],
    run: &dyn Fn(&[String], &str) -> io::Result<Ran>,
) -> Vec<String> {
    let failed: Vec<&Check> = checks
        .iter()
        .filter(|check| check.status == Status::Fail)
        .collect();
    let counted = |count: usize| match count {
        1 => "1 failed check".to_string(),
        n => format!("{n} failed checks"),
    };
    if failed.is_empty() {
        return Vec::new();
    }
    if log.is_empty() {
        return vec![format!(
            "The complete output of {} was not kept, because there is no work log.",
            counted(failed.len())
        )];
    }
    let (mut kept, mut redacted) = (0, 0);
    let mut shortened = Vec::new();
    let mut lost = Vec::new();
    for check in failed {
        let name = if check.package.is_empty() {
            check.name.clone()
        } else {
            format!("{}:{}", check.package, check.name)
        };
        let output = if check.log.is_empty() {
            &check.output
        } else {
            &check.log
        };
        match keep(target, log, &name, output, run) {
            Ok(result) => {
                kept += 1;
                redacted += result.redacted;
                if result.cut {
                    shortened.push(format!(
                        "The kept output of {name} was cut to 2 MB. Its middle is left out."
                    ));
                }
            }
            Err(reason) => lost.push(format!(
                "The complete output of {name} was not kept: {reason}"
            )),
        }
    }
    let mut notes = Vec::new();
    if kept > 0 {
        let complete = if shortened.is_empty() {
            "complete "
        } else {
            ""
        };
        notes.push(format!(
            "Kept the {complete}output of {} with the work log.",
            counted(kept)
        ));
    }
    notes.extend(shortened);
    if redacted > 0 {
        let secrets = if redacted == 1 { "secret" } else { "secrets" };
        notes.push(format!(
            "Replaced {redacted} possible {secrets} in the kept output. Other secrets can remain."
        ));
    }
    notes.extend(lost);
    notes
}

fn keep(
    target: &Target,
    log: &str,
    name: &str,
    output: &str,
    run: &dyn Fn(&[String], &str) -> io::Result<Ran>,
) -> Result<Kept, String> {
    let mut argv: Vec<String> = [
        "folio", "worklog", "attach", log, "-", "--check", name, "--json",
    ]
    .map(String::from)
    .to_vec();
    if !target.project.is_empty() {
        argv.extend(["--project".into(), target.project.clone()]);
    }
    let ran = run(&argv, output).map_err(|err| err.to_string())?;
    match ran.code {
        0 => serde_json::from_str(&ran.stdout)
            .map_err(|err| format!("folio gave an answer that is not readable: {err}")),
        2 if ran.stderr.contains("unrecognized subcommand") => {
            Err("this folio does not support it. Install the current folio.".into())
        }
        _ => Err(ran.stderr.trim().to_string()),
    }
}

pub fn exec(argv: &[String], stdin: &str) -> io::Result<Ran> {
    let (program, args) = argv
        .split_first()
        .ok_or_else(|| io::Error::other("no command to run"))?;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().expect("stdin is piped");
    let body = stdin.to_string();
    let writer = thread::spawn(move || input.write_all(body.as_bytes()));
    let out = child.wait_with_output()?;
    let _ = writer.join();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let Some(code) = out.status.code() else {
        return Err(io::Error::other(if stderr.trim().is_empty() {
            out.status.to_string()
        } else {
            stderr
        }));
    };
    Ok(Ran {
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr,
        code,
    })
}

pub fn body(report: &Report) -> String {
    let mut b = String::new();
    let failed = report
        .measured
        .checks
        .iter()
        .filter(|c| c.status == Status::Fail)
        .count();
    match failed {
        0 => b.push_str("## folio-verify: no check failed\n\n"),
        1 => b.push_str("## folio-verify: 1 check failed\n\n"),
        n => {
            let _ = write!(b, "## folio-verify: {n} checks failed\n\n");
        }
    }
    if !report.run_id.is_empty() {
        let _ = writeln!(b, "- Run: `{}`", report.run_id);
    }
    if !report.goal.is_empty() {
        let _ = writeln!(b, "- Goal: {}", report.goal);
    }
    if report.path.is_empty() {
        let _ = writeln!(b, "- Repo: `{}`", report.repo);
    } else {
        let _ = writeln!(b, "- Repo: `{}` `{}`", report.repo, report.path);
    }
    for c in &report.measured.checks {
        let mut name = format!("`{}`", c.name);
        if !c.package.is_empty() {
            let _ = write!(name, " in `{}`", c.package);
        }
        match c.status {
            Status::NotConfigured => {
                let _ = writeln!(b, "- not configured {name}");
            }
            Status::Skipped => {
                let _ = writeln!(b, "- skipped {name}: {}", c.reason);
            }
            status => {
                let mut facts = Vec::new();
                if let Some(code) = c.exit_code.filter(|code| *code != 0) {
                    facts.push(format!("exit {code}"));
                }
                facts.push(duration(c.duration_ms));
                let _ = writeln!(
                    b,
                    "- {status} {name}: `{}` ({}), {}",
                    c.command,
                    c.source,
                    facts.join(", ")
                );
            }
        }
    }
    for line in report.coverage() {
        let _ = writeln!(b, "- {line}");
    }
    if !report.judgment.is_empty() {
        b.push_str("\n## Judgment\n\n");
        for j in &report.judgment {
            let mut label = j.kind.clone();
            if !j.check.is_empty() {
                let _ = write!(label, ", {}", j.check);
            }
            if !j.package.is_empty() {
                let _ = write!(label, " in {}", j.package);
            }
            let _ = write!(b, "- {label}: {}", j.verdict);
            if !j.evidence.is_empty() {
                let _ = write!(b, " Evidence: `{}`", j.evidence);
            }
            b.push('\n');
        }
    }
    if let Some(commentary) = &report.commentary {
        let _ = write!(
            b,
            "\n## Commentary from {}: {}\n\n",
            commentary.tool, commentary.verdict
        );
        for finding in &commentary.findings {
            let _ = writeln!(b, "- {finding}");
        }
        if commentary.omitted > 0 {
            let _ = writeln!(b, "- {} more findings", commentary.omitted);
        }
    }
    b
}
