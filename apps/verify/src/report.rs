use std::fmt::Write;

use serde::{Deserialize, Serialize};
use verify_events::{Check, Judgment, Status};

use crate::check::FILE_SCOPE;
use crate::fallow::Commentary;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measured {
    #[serde(default)]
    pub checks: Vec<Check>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Desktop {
    pub connected: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub run_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    pub repo: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub path: String,
    pub goal: String,
    pub stacks: Vec<String>,
    pub changed_files: Vec<String>,
    pub measured: Measured,
    pub judgment: Vec<Judgment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commentary: Option<Commentary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desktop: Option<Desktop>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Serialize)]
struct Skip<'a> {
    check: String,
    #[serde(skip_serializing_if = "str::is_empty")]
    reason: &'a str,
}

#[derive(Serialize)]
struct Compact<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    run_id: Option<&'a str>,
    failed: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    passed: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    failures: Vec<&'a Check>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    not_configured: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    skipped: Vec<Skip<'a>>,
    #[serde(skip_serializing_if = "<[Judgment]>::is_empty")]
    judgment: &'a [Judgment],
    #[serde(skip_serializing_if = "Option::is_none")]
    commentary: Option<&'a Commentary>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    notes: &'a [String],
}

impl Report {
    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a report always serializes")
    }

    pub fn compact(&self) -> String {
        let mut compact = Compact {
            run_id: self
                .desktop
                .as_ref()
                .filter(|desktop| desktop.connected)
                .map(|desktop| desktop.run_id.as_str()),
            failed: self.failed(),
            passed: Vec::new(),
            failures: Vec::new(),
            not_configured: Vec::new(),
            skipped: Vec::new(),
            judgment: &self.judgment,
            commentary: self.commentary.as_ref(),
            notes: &self.notes,
        };
        for check in &self.measured.checks {
            let label = if check.package.is_empty() {
                check.name.clone()
            } else {
                format!("{}:{}", check.package, check.name)
            };
            match check.status {
                Status::Pass => compact.passed.push(label),
                Status::Fail => compact.failures.push(check),
                Status::NotConfigured => compact.not_configured.push(label),
                _ => compact.skipped.push(Skip {
                    check: label,
                    reason: &check.reason,
                }),
            }
        }
        serde_json::to_string(&compact).expect("a report always serializes")
    }

    pub fn failed(&self) -> bool {
        self.measured
            .checks
            .iter()
            .any(|check| check.status == Status::Fail)
    }

    pub fn text(&self) -> String {
        let mut b = String::new();
        if !self.goal.is_empty() {
            let _ = writeln!(b, "Verify: {}", self.goal);
        }
        if self.path.is_empty() {
            let _ = writeln!(b, "{}\n", self.repo);
        } else {
            let _ = writeln!(b, "{}  {}\n", self.repo, self.path);
        }
        let checks = &self.measured.checks;
        let width = checks.iter().map(|c| c.name.len()).max().unwrap_or(0);
        let packaged = checks.iter().any(|c| !c.package.is_empty());
        let mut group: Option<&str> = None;
        for c in checks {
            if packaged && group != Some(c.package.as_str()) {
                group = Some(&c.package);
                if c.package.is_empty() {
                    b.push_str(".\n");
                } else {
                    let _ = writeln!(b, "\n{}", c.package);
                }
            }
            let label = match c.status {
                Status::Pass | Status::Fail => c.status.as_str(),
                _ => "--",
            };
            let _ = write!(b, "{label:<4}  {:<width$}  ", c.name);
            match c.status {
                Status::NotConfigured => b.push_str("not configured"),
                Status::Skipped => {
                    let _ = write!(b, "skipped: {}", c.reason);
                }
                _ => {
                    let _ = write!(
                        b,
                        "{}  ({})  {}",
                        c.command,
                        c.source,
                        duration(c.duration_ms)
                    );
                    match c.scope.as_str() {
                        "changed" => b.push_str("  changed files only"),
                        FILE_SCOPE => b.push_str("  one test file"),
                        _ => {}
                    }
                }
            }
            b.push('\n');
            if c.status == Status::Fail && !c.output.is_empty() {
                for line in c.output.split('\n') {
                    let _ = writeln!(b, "      {line}");
                }
            }
        }
        for j in &self.judgment {
            let mut label = j.kind.clone();
            if !j.check.is_empty() {
                label.push_str(", ");
                label.push_str(format!("{} {}", j.package, j.check).trim());
            }
            let _ = writeln!(b, "\njudgment ({label}): {}", j.verdict);
            for line in &j.lines {
                let _ = writeln!(b, "      {line}");
            }
            if !j.evidence.is_empty() {
                let _ = writeln!(b, "      evidence: {}", j.evidence);
            }
        }
        if let Some(commentary) = &self.commentary {
            let end = if commentary.findings.is_empty() {
                ""
            } else {
                ":"
            };
            let _ = writeln!(
                b,
                "\ncommentary ({}, {}){end}",
                commentary.tool, commentary.verdict
            );
            for finding in &commentary.findings {
                let _ = writeln!(b, "      {finding}");
            }
            if commentary.omitted > 0 {
                let _ = writeln!(b, "      {} more findings", commentary.omitted);
            }
        }
        for note in &self.notes {
            let _ = writeln!(b, "\nnote: {note}");
        }
        match &self.desktop {
            Some(desktop) if desktop.connected => {
                b.push_str("\ndesktop: streamed to the folio desktop app\n");
            }
            Some(desktop) => {
                let _ = writeln!(b, "\ndesktop: not connected, {}", desktop.reason);
            }
            None => {}
        }
        b
    }
}

pub fn duration(ms: i64) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        format!("{:.1}s", ms as f64 / 1000.0)
    }
}
