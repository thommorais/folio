use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use verify_events::{Check, Diagnostic, Status};

use crate::check::FILE_SCOPE;
use crate::folio::Target;
use crate::identity::{self, Files, Tools};
use crate::profile::digest;
use crate::report::Report;

pub const VERSION: u32 = 1;
pub const MAX_RUNS: usize = 200;
pub const MAX_FILE_RUNS: usize = 50;
pub const MAX_ALL: usize = 1000;
pub const LATEST: &str = "latest";

const MAX_DETAILS: usize = 1 << 20;
const MIN_PREFIX: usize = 4;
const FILE_RUN: &str = ".file.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedRun {
    pub version: u32,
    pub run_id: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub dir: PathBuf,
    pub report: Report,
    #[serde(default)]
    pub target: Target,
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
    fn is_passed_file(&self) -> bool {
        let checks = &self.report.measured.checks;
        !self.target.is_set()
            && checks.iter().any(|check| check.scope == FILE_SCOPE)
            && checks.iter().all(|check| check.status == Status::Pass)
    }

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
        let own = self.own(&run.dir);
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&own)?;
        let name = format!(
            "{}-{}{}",
            run.started_at.format("%Y%m%dT%H%M%S%6f"),
            run.run_id,
            if run.is_passed_file() {
                FILE_RUN
            } else {
                ".json"
            }
        );
        let temporary = own.join(format!(".{name}.tmp"));
        let written = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&temporary)
            .and_then(|mut file| file.write_all(&serde_json::to_vec(run)?))
            .and_then(|()| fs::rename(&temporary, own.join(name)));
        if written.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        written?;
        let (files, others): (Vec<_>, Vec<_>) = newest(saved_in(&own)?)
            .into_iter()
            .partition(|file| is_file_run(file));
        remove(files.into_iter().skip(MAX_FILE_RUNS))?;
        remove(others.into_iter().skip(MAX_RUNS))?;
        remove(self.files()?.into_iter().skip(MAX_ALL))
    }

    pub fn list(&self, dir: &Path) -> io::Result<Vec<SavedRun>> {
        let mut files = saved_in(&self.folder)?;
        files.extend(saved_in(&self.own(dir))?);
        Ok(newest(files)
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

    fn own(&self, dir: &Path) -> PathBuf {
        let hash = digest(dir.as_os_str().as_encoded_bytes());
        self.folder.join(&hash[..16])
    }

    fn files(&self) -> io::Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        for path in entries(&self.folder)? {
            if path.is_dir() {
                files.extend(saved_in(&path)?);
            } else if run_id(&path).is_some() {
                files.push(path);
            }
        }
        Ok(newest(files))
    }
}

fn entries(folder: &Path) -> io::Result<Vec<PathBuf>> {
    match fs::read_dir(folder) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        entries => entries?.map(|entry| Ok(entry?.path())).collect(),
    }
}

fn saved_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = entries(folder)?;
    files.retain(|file| run_id(file).is_some());
    Ok(files)
}

fn newest(mut files: Vec<PathBuf>) -> Vec<PathBuf> {
    files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    files
}

fn remove(files: impl Iterator<Item = PathBuf>) -> io::Result<()> {
    for file in files {
        match fs::remove_file(&file) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
            _ => {}
        }
        if let Some(folder) = file.parent() {
            let _ = fs::remove_dir(folder);
        }
    }
    Ok(())
}

fn is_file_run(file: &Path) -> bool {
    file.to_str().is_some_and(|name| name.ends_with(FILE_RUN))
}

fn run_id(file: &Path) -> Option<&str> {
    let name = file.file_name()?.to_str()?;
    if name.starts_with('.') {
        return None;
    }
    let name = name
        .strip_suffix(FILE_RUN)
        .or_else(|| name.strip_suffix(".json"))?;
    let (_, id) = name.split_once('-')?;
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
