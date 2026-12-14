use std::fmt::Write as _;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::thread;

use verify_events::Status;

use crate::report::{Report, duration};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Target {
    pub ticket: String,
    pub plan: String,
    pub project: String,
}

impl Target {
    pub fn is_set(&self) -> bool {
        !self.ticket.is_empty() || !self.plan.is_empty()
    }

    fn name(&self) -> String {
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

pub fn log(
    target: &Target,
    body: &str,
    run: &dyn Fn(&[String], &str) -> io::Result<Ran>,
) -> String {
    let mut argv: Vec<String> = ["folio", "worklog", "write", "-"]
        .map(String::from)
        .to_vec();
    if target.ticket.is_empty() {
        argv.extend(["--plan".into(), target.plan.clone()]);
    } else {
        argv.extend(["--ticket".into(), target.ticket.clone()]);
    }
    if !target.project.is_empty() {
        argv.extend(["--project".into(), target.project.clone()]);
    }
    let ran = match run(&argv, body) {
        Ok(ran) => ran,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return "folio is not installed, so the run log was not written.".into();
        }
        Err(err) => {
            return format!("folio is not available, so the run log was not written: {err}");
        }
    };
    let stderr = ran.stderr.trim();
    match ran.code {
        0 => {
            let id = ran.stdout.trim().lines().next().unwrap_or_default();
            format!("Wrote the run log to {} as work log {id}.", target.name())
        }
        2 => "folio needs a login, so the run log was not written. Run folio login.".into(),
        3 => format!(
            "folio did not find {}, so the run log was not written.",
            target.name()
        ),
        4 => format!("folio refused the run log as invalid. This is a folio-verify bug: {stderr}"),
        _ => format!("folio is not available, so the run log was not written: {stderr}"),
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
    b
}
