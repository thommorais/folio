use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Write;

use serde::{Deserialize, Serialize};
use verify_events::{Check, Diagnostic, Judgment, Outcome, Status};

use crate::check::FILE_SCOPE;
use crate::fallow::Commentary;
use crate::plan::SKIP_REASON;
use crate::profile::Check as Kind;
use crate::workspace::Pick;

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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Worktree,
    Base,
    All,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Selection {
    pub mode: Mode,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub base: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub base_commit: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub head_commit: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub packages: Vec<Pick>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unknown_changes: bool,
}

impl Selection {
    pub fn lines(&self) -> Vec<String> {
        let short = |commit: &str| commit.chars().take(7).collect::<String>();
        let what = match self.mode {
            Mode::All => "every package".to_string(),
            Mode::Base => format!(
                "changes since {} ({}), with uncommitted files",
                self.base,
                short(&self.base_commit)
            ),
            Mode::Worktree if self.unknown_changes => "changed files are not known".into(),
            Mode::Worktree => "uncommitted changes".into(),
        };
        let mut first = format!("selection: {what}");
        if !self.head_commit.is_empty() {
            let _ = write!(first, ", at {}", short(&self.head_commit));
        }
        let total = self.packages.len() + self.excluded.len();
        if total > 0 {
            let _ = write!(first, ", {} of {total} packages", self.packages.len());
        }
        let mut lines = vec![first];
        if !self.packages.is_empty() && self.mode != Mode::All {
            let picks: Vec<String> = self
                .packages
                .iter()
                .map(|pick| format!("{} ({})", pick.package, pick.reason))
                .collect();
            lines.push(format!("selected: {}", picks.join(", ")));
        }
        if !self.excluded.is_empty() {
            lines.push(format!("not selected: {}", self.excluded.join(", ")));
        }
        lines
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub run_id: String,
    pub repo: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub path: String,
    pub goal: String,
    pub stacks: Vec<String>,
    pub changed_files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<Selection>,
    pub outcome: Outcome,
    pub complete: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub missing_required: Vec<String>,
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
    outcome: Outcome,
    failed: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    passed: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    failures: Vec<Cow<'a, Check>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    not_configured: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    skipped: Vec<Skip<'a>>,
    complete: bool,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    missing_required: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    selection: Option<&'a Selection>,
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
        serde_json::to_string(&self.compacted(brief)).expect("a report always serializes")
    }

    pub fn compact_with_diagnostics(&self) -> serde_json::Value {
        serde_json::to_value(self.compacted(Cow::Borrowed)).expect("a report always serializes")
    }

    fn compacted<'a>(&'a self, shown: impl Fn(&'a Check) -> Cow<'a, Check>) -> Compact<'a> {
        let mut compact = Compact {
            run_id: Some(self.run_id.as_str())
                .filter(|id| !id.is_empty())
                .or_else(|| {
                    self.desktop
                        .as_ref()
                        .filter(|desktop| desktop.connected)
                        .map(|desktop| desktop.run_id.as_str())
                }),
            outcome: self.outcome,
            failed: self.failed(),
            passed: Vec::new(),
            failures: Vec::new(),
            not_configured: Vec::new(),
            skipped: Vec::new(),
            complete: self.complete,
            missing_required: &self.missing_required,
            selection: self.selection.as_ref(),
            judgment: &self.judgment,
            commentary: self.commentary.as_ref(),
            notes: &self.notes,
        };
        for check in &self.measured.checks {
            let label = labelled(&check.package, &check.name);
            match check.status {
                Status::Pass => compact.passed.push(label),
                Status::Fail => compact.failures.push(shown(check)),
                Status::NotConfigured => compact.not_configured.push(label),
                _ => compact.skipped.push(Skip {
                    check: label,
                    reason: &check.reason,
                }),
            }
        }
        compact
    }

    pub fn failed(&self) -> bool {
        self.measured
            .checks
            .iter()
            .any(|check| check.status == Status::Fail)
    }

    pub fn settle(&mut self, required: &BTreeMap<String, Vec<Kind>>, cancelled: bool) {
        let checks = &self.measured.checks;
        self.missing_required = required
            .iter()
            .flat_map(|(package, kinds)| kinds.iter().map(move |kind| (package, kind.as_str())))
            .filter(|(package, name)| {
                !checks.iter().any(|check| {
                    check.package == **package
                        && check.name == *name
                        && ran(check)
                        && check.scope != FILE_SCOPE
                })
            })
            .map(|(package, name)| labelled(package, name))
            .collect();
        let known = self
            .selection
            .as_ref()
            .is_none_or(|selection| !selection.unknown_changes);
        let covered = checks.iter().all(|check| {
            ran(check)
                || !check.not_started
                    && (required.contains_key(&check.package) || check.reason == SKIP_REASON)
        });
        self.complete = known
            && covered
            && !cancelled
            && self.missing_required.is_empty()
            && checks.iter().any(ran);
        let failed = |not_started| {
            checks
                .iter()
                .any(|check| check.status == Status::Fail && check.not_started == not_started)
        };
        self.outcome = if cancelled {
            Outcome::Cancelled
        } else if failed(false) {
            Outcome::Failed
        } else if failed(true) {
            Outcome::Error
        } else if self.complete {
            Outcome::Passed
        } else {
            Outcome::Incomplete
        };
    }

    pub fn coverage(&self) -> Vec<String> {
        let mut lines = self
            .selection
            .as_ref()
            .map(Selection::lines)
            .unwrap_or_default();
        lines.push(
            if self.complete {
                "coverage: complete, every check that must run ran on the selection"
            } else {
                "coverage: incomplete, a check that must run did not run on part of the selection"
            }
            .into(),
        );
        if !self.missing_required.is_empty() {
            lines.push(format!(
                "required checks that did not run: {}",
                self.missing_required.join(", ")
            ));
        }
        lines.push(format!("outcome: {}", self.outcome));
        lines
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
            if c.status == Status::Fail && c.output_cut {
                for d in &c.diagnostics {
                    for line in described(d).lines() {
                        let _ = writeln!(b, "      {line}");
                    }
                }
                if !c.diagnostics_note.is_empty() {
                    let _ = writeln!(b, "      diagnostics: {}", c.diagnostics_note);
                }
            }
            if c.status == Status::Fail && !c.output.is_empty() {
                for line in c.output.split('\n') {
                    let _ = writeln!(b, "      {line}");
                }
            }
        }
        b.push('\n');
        for line in self.coverage() {
            let _ = writeln!(b, "{line}");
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

fn labelled(package: &str, check: &str) -> String {
    if package.is_empty() {
        check.to_string()
    } else {
        format!("{package}:{check}")
    }
}

fn ran(check: &Check) -> bool {
    matches!(check.status, Status::Pass | Status::Fail) && !check.not_started
}

fn brief(check: &Check) -> Cow<'_, Check> {
    if check.output_cut || check.diagnostics.is_empty() && check.diagnostics_note.is_empty() {
        return Cow::Borrowed(check);
    }
    Cow::Owned(Check {
        diagnostics: Vec::new(),
        diagnostics_note: String::new(),
        ..check.clone()
    })
}

pub(crate) fn described(d: &Diagnostic) -> String {
    let mut place = d.file.clone();
    for part in [d.line, d.column] {
        if part > 0 {
            let _ = write!(place, ":{part}");
        }
    }
    let title = [place.as_str(), d.name.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let times = if d.count > 1 {
        format!(" ({} times)", d.count)
    } else {
        String::new()
    };
    if title.is_empty() {
        return format!("{}{times}", d.message);
    }
    format!("{title}{times}: {}", d.message)
}

pub fn duration(ms: i64) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        format!("{:.1}s", ms as f64 / 1000.0)
    }
}
