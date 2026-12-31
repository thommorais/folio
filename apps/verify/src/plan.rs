use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::profile::{Check, OVERRIDE_FILE, Profile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Pending,
    NotConfigured,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub check: Check,
    pub status: Status,
    pub argv: Vec<String>,
    pub source: String,
    pub reason: String,
    pub changed_only: bool,
    pub file: String,
    pub url: String,
}

impl Step {
    fn new(check: Check, status: Status) -> Step {
        Step {
            check,
            status,
            argv: Vec::new(),
            source: String::new(),
            reason: String::new(),
            changed_only: false,
            file: String::new(),
            url: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub scope: Vec<Check>,
    pub skip: Vec<Check>,
    pub changed_only: bool,
    pub changed: Vec<String>,
}

pub const SKIP_REASON: &str = "--skip";

const PATH_EXTENSIONS: [&str; 8] = ["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"];

pub fn build(profile: &Profile, options: &Options) -> Vec<Step> {
    let checks: &[Check] = if options.scope.is_empty() {
        &Check::ALL
    } else {
        &options.scope
    };
    checks
        .iter()
        .map(|&check| step_for(profile, options, check))
        .collect()
}

fn step_for(profile: &Profile, options: &Options, check: Check) -> Step {
    if options.skip.contains(&check) {
        return Step {
            reason: SKIP_REASON.into(),
            ..Step::new(check, Status::Skipped)
        };
    }
    if let (Check::Ui, Some(ui)) = (check, &profile.ui) {
        return Step {
            argv: ui.dev_server.clone(),
            source: ui.source.clone(),
            url: ui.url.clone(),
            ..Step::new(check, Status::Pending)
        };
    }
    let Some(entry) = profile.entry(check) else {
        return Step::new(check, Status::NotConfigured);
    };
    if entry.skip {
        return Step {
            source: entry.source.clone(),
            reason: entry.source.clone(),
            ..Step::new(check, Status::Skipped)
        };
    }
    let step = Step {
        argv: entry.argv.clone(),
        source: entry.source.clone(),
        ..Step::new(check, Status::Pending)
    };
    if !options.changed_only {
        return step;
    }
    if !entry.paths {
        return Step {
            reason: "the command does not take file paths, so it ran on the whole repo".into(),
            ..step
        };
    }
    let files: Vec<String> = options
        .changed
        .iter()
        .filter(|file| {
            Path::new(file)
                .extension()
                .is_some_and(|ext| PATH_EXTENSIONS.iter().any(|known| ext == *known))
        })
        .cloned()
        .collect();
    if files.is_empty() {
        return Step {
            source: entry.source.clone(),
            reason: "no changed files this check covers".into(),
            ..Step::new(check, Status::Skipped)
        };
    }
    let mut argv = entry.argv.clone();
    if argv.last().is_some_and(|last| last == ".") {
        argv.pop();
    }
    argv.extend(files);
    Step {
        argv,
        changed_only: true,
        ..step
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    #[error("the test check is not configured")]
    NotConfigured,
    #[error("the test check is set to skip in {0}")]
    Skipped(String),
    #[error(
        "the test command {0:?} cannot run one file. Set paths: true on the test check in {OVERRIDE_FILE}"
    )]
    NoFileArgv(String),
    #[error("no go.mod holds {0}")]
    NoGoModule(String),
    #[error("unknown check {0:?}; use types, lint, test, ui, security")]
    UnknownCheck(String),
}

pub fn test_file(profile: &Profile, dir: &Path, file: &str) -> Result<Step, PlanError> {
    if file.ends_with("_test.go") {
        return go_test_file(dir, file);
    }
    let entry = profile.entry(Check::Test).ok_or(PlanError::NotConfigured)?;
    if entry.skip {
        return Err(PlanError::Skipped(entry.source.clone()));
    }
    if entry.file_argv.is_empty() {
        return Err(PlanError::NoFileArgv(entry.argv.join(" ")));
    }
    let mut argv = entry.file_argv.clone();
    argv.push(file.into());
    Ok(Step {
        argv,
        source: entry.source.clone(),
        file: file.into(),
        ..Step::new(Check::Test, Status::Pending)
    })
}

fn go_test_file(dir: &Path, file: &str) -> Result<Step, PlanError> {
    let package = parent(Path::new(file));
    let mut module = package.clone();
    loop {
        if dir.join(&module).join("go.mod").exists() {
            let rel = package.strip_prefix(&module).unwrap_or(Path::new(""));
            let mut argv = vec!["go".to_string()];
            let top = module.as_os_str().is_empty();
            if !top {
                argv.extend(["-C".into(), slash(&module)]);
            }
            let target = if rel.as_os_str().is_empty() {
                ".".to_string()
            } else {
                format!("./{}", slash(rel))
            };
            argv.extend(["test".into(), target]);
            return Ok(Step {
                argv,
                source: slash(&module.join("go.mod")),
                file: file.into(),
                ..Step::new(Check::Test, Status::Pending)
            });
        }
        if module.as_os_str().is_empty() {
            return Err(PlanError::NoGoModule(file.into()));
        }
        module = parent(&module);
    }
}

fn parent(path: &Path) -> PathBuf {
    path.parent().map(Path::to_path_buf).unwrap_or_default()
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn parse_checks(list: &str) -> Result<Vec<Check>, PlanError> {
    list.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| Check::parse(name).ok_or_else(|| PlanError::UnknownCheck(name.into())))
        .collect()
}
