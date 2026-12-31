use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use verify_events::{Check, Diagnostic, Status};

use crate::identity::{self, Files, Tools};
use crate::report::Report;

pub const VERSION: u32 = 1;
pub const MAX_RUNS: usize = 200;
pub const LATEST: &str = "latest";

const MAX_DETAILS: usize = 1 << 20;
const MIN_PREFIX: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedRun {
    pub version: u32,
    pub run_id: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub interrupted: bool,
    pub dir: PathBuf,
    pub report: Report,
    #[serde(default)]
    pub files: Option<Files>,
    #[serde(default)]
    pub tools: Tools,
    #[serde(default)]
    pub details: Vec<Detail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detail {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub package: String,
    pub check: String,
    pub diagnostic: Diagnostic,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Since {
    pub current: Option<bool>,
    pub files: Vec<String>,
    pub tools: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct Failure<'a> {
    #[serde(skip_serializing_if = "str::is_empty")]
    pub package: &'a str,
    pub check: &'a str,
    pub command: &'a str,
    pub diagnostic: &'a Diagnostic,
}

impl SavedRun {
    pub fn failures(&self, id: &str) -> Vec<Failure<'_>> {
        let mut found = Vec::new();
        for check in &self.report.measured.checks {
            for short in check.diagnostics.iter().filter(|d| d.id == id) {
                let detail = self.details.iter().find(|detail| {
                    detail.package == check.package
                        && detail.check == check.name
                        && detail.diagnostic.id == id
                });
                found.push(Failure {
                    package: &check.package,
                    check: &check.name,
                    command: &check.command,
                    diagnostic: detail.map_or(short, |detail| &detail.diagnostic),
                });
            }
        }
        found
    }

    pub fn is_current(&self, now: &Result<Files, String>, tools: &Tools) -> Option<bool> {
        let (then, now) = (self.files.as_ref()?, now.as_ref().ok()?);
        Some(then.tree == now.tree && self.changed_tools(tools).is_empty())
    }

    fn changed_tools(&self, now: &Tools) -> Vec<String> {
        self.tools
            .iter()
            .filter_map(|(tool, then)| {
                let now = now.get(tool)?;
                (now != then).then(|| format!("{tool}: {then} is now {now}"))
            })
            .collect()
    }

    pub fn since(&self, now: &Result<Files, String>, tools: &Tools) -> Since {
        let unknown = |reason: String| Since {
            reason,
            ..Since::default()
        };
        let Some(then) = &self.files else {
            return unknown("the run did not save the state of its files".into());
        };
        let now = match now {
            Ok(now) => now,
            Err(reason) => return unknown(reason.clone()),
        };
        let current = self.is_current(&Ok(now.clone()), tools);
        let (files, reason) = match identity::differences(&self.dir, then, now) {
            Ok(files) => (files, String::new()),
            Err(err) => (
                Vec::new(),
                format!("the changed files cannot be named: {err}"),
            ),
        };
        Since {
            current,
            files,
            tools: self.changed_tools(tools),
            reason,
        }
    }

    pub fn outcome(&self) -> &'static str {
        if self.interrupted {
            "interrupted"
        } else if self.report.failed() {
            "failed"
        } else if self.report.complete {
            "passed"
        } else {
            "incomplete"
        }
    }
}

pub fn details(checks: &[Check]) -> Vec<Detail> {
    let mut used = 0;
    checks
        .iter()
        .filter(|check| check.status == Status::Fail)
        .flat_map(|check| {
            check.details.iter().map(|diagnostic| Detail {
                package: check.package.clone(),
                check: check.name.clone(),
                diagnostic: diagnostic.clone(),
            })
        })
        .take_while(|detail| {
            used += detail.diagnostic.message.len();
            used <= MAX_DETAILS
        })
        .collect()
}

#[derive(Debug, thiserror::Error)]
pub enum RunsError {
    #[error("no saved run {0:?}")]
    Missing(String),
    #[error("no saved run of {0}")]
    NoneOf(String),
    #[error("{0:?} is the start of more than one run id. Give more characters")]
    Several(String),
    #[error("give at least {MIN_PREFIX} characters of the run id")]
    Short,
    #[error("a newer folio-verify saved run {0}. Install the current folio-verify")]
    Newer(String),
    #[error("the saved run {0} is not readable: {1}")]
    Unreadable(String, String),
    #[error("the saved runs are not readable: {0}")]
    Io(#[from] io::Error),
}

pub struct Runs {
    folder: PathBuf,
}

impl Runs {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    pub fn save(&self, run: &SavedRun) -> io::Result<()> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.folder)?;
        let name = format!(
            "{}-{}.json",
            run.started_at.format("%Y%m%dT%H%M%S%6f"),
            run.run_id
        );
        let temporary = self.folder.join(format!(".{name}.tmp"));
        let written = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&temporary)
            .and_then(|mut file| file.write_all(&serde_json::to_vec(run)?))
            .and_then(|()| fs::rename(&temporary, self.folder.join(name)));
        if written.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        written?;
        for old in self.files()?.into_iter().skip(MAX_RUNS) {
            match fs::remove_file(old) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
                _ => {}
            }
        }
        Ok(())
    }

    pub fn list(&self, dir: &Path) -> io::Result<Vec<SavedRun>> {
        Ok(self
            .files()?
            .iter()
            .filter_map(|file| read(file).ok())
            .filter(|run| run.dir == dir)
            .collect())
    }

    pub fn find(&self, dir: &Path, reference: &str) -> Result<SavedRun, RunsError> {
        if reference == LATEST {
            return self
                .list(dir)?
                .into_iter()
                .next()
                .ok_or_else(|| RunsError::NoneOf(dir.display().to_string()));
        }
        if reference.len() < MIN_PREFIX {
            return Err(RunsError::Short);
        }
        let files = self.files()?;
        let mut found = files
            .iter()
            .filter(|file| run_id(file).is_some_and(|id| id.starts_with(reference)));
        match (found.next(), found.next()) {
            (None, _) => Err(RunsError::Missing(reference.into())),
            (Some(file), None) => read(file),
            _ => Err(RunsError::Several(reference.into())),
        }
    }

    fn files(&self) -> io::Result<Vec<PathBuf>> {
        let entries = match fs::read_dir(&self.folder) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        let mut files = entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?;
        files.retain(|file| run_id(file).is_some());
        files.sort_by(|a, b| b.cmp(a));
        Ok(files)
    }
}

fn run_id(file: &Path) -> Option<&str> {
    let name = file.file_name()?.to_str()?;
    if name.starts_with('.') {
        return None;
    }
    let (_, id) = name.strip_suffix(".json")?.split_once('-')?;
    Some(id)
}

fn read(file: &Path) -> Result<SavedRun, RunsError> {
    #[derive(Deserialize)]
    struct Version {
        version: u32,
    }
    let id = || run_id(file).unwrap_or_default().to_string();
    let unreadable = |err: serde_json::Error| RunsError::Unreadable(id(), err.to_string());
    let bytes = fs::read(file)?;
    let Version { version } = serde_json::from_slice(&bytes).map_err(unreadable)?;
    if version > VERSION {
        return Err(RunsError::Newer(id()));
    }
    serde_json::from_slice(&bytes).map_err(unreadable)
}
