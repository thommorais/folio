use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stack {
    Go,
    Node,
    TypeScript,
    React,
    Ruby,
    Rails,
}

pub fn stacks(dir: &Path) -> Vec<Stack> {
    let mut out = Vec::new();
    if dir.join("go.mod").exists() {
        out.push(Stack::Go);
    }
    if dir.join("package.json").exists() {
        out.push(Stack::Node);
        if dir.join("tsconfig.json").exists() {
            out.push(Stack::TypeScript);
        }
        if depends_on(dir, "react") {
            out.push(Stack::React);
        }
    }
    if dir.join("Gemfile").exists() {
        out.push(Stack::Ruby);
        if dir.join("bin/rails").exists() {
            out.push(Stack::Rails);
        }
    }
    out
}

#[derive(Debug, thiserror::Error)]
pub enum DetectError {
    #[error("{0} is not in a git repository")]
    NotGit(String),
    #[error("git {command}: {message}")]
    Git { command: String, message: String },
    #[error(
        "{0:?}: give one reference, not a range. The checks run on the checked-out files, so the range always ends there"
    )]
    Range(String),
    #[error("{0:?} is not a commit in this repository{1}")]
    NoCommit(String, &'static str),
    #[error("{0:?} and HEAD have no common commit{1}")]
    NoMergeBase(String, &'static str),
}

const SHALLOW: &str = ". This clone is shallow: run git fetch --unshallow and fetch the base";

pub fn changed_files(dir: &Path) -> Result<Vec<String>, DetectError> {
    in_git(dir)?;
    changed_since(dir, "HEAD").or_else(|_| {
        let tracked = git(dir, &["ls-files", "-z", "--cached"])?;
        with_untracked(dir, &tracked)
    })
}

pub fn changed_since(dir: &Path, commit: &str) -> Result<Vec<String>, DetectError> {
    let tracked = git(
        dir,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            "--relative",
            "-z",
            commit,
            "--",
        ],
    )?;
    with_untracked(dir, &tracked)
}

fn with_untracked(dir: &Path, tracked: &str) -> Result<Vec<String>, DetectError> {
    let untracked = git(dir, &["ls-files", "-z", "--others", "--exclude-standard"])?;
    Ok(paths(tracked).chain(paths(&untracked)).collect())
}

pub fn head(dir: &Path) -> Option<String> {
    commit(dir, "HEAD")
}

pub fn merge_base(dir: &Path, reference: &str) -> Result<String, DetectError> {
    in_git(dir)?;
    if reference.contains("..") {
        return Err(DetectError::Range(reference.into()));
    }
    let hint = || match git(dir, &["rev-parse", "--is-shallow-repository"]) {
        Ok(answer) if answer.trim() == "true" => SHALLOW,
        _ => "",
    };
    let base =
        commit(dir, reference).ok_or_else(|| DetectError::NoCommit(reference.into(), hint()))?;
    git(dir, &["merge-base", &base, "HEAD"])
        .map(|found| found.trim().to_string())
        .map_err(|_| DetectError::NoMergeBase(reference.into(), hint()))
}

fn commit(dir: &Path, reference: &str) -> Option<String> {
    if reference.is_empty() || reference.starts_with('-') {
        return None;
    }
    let peeled = format!("{reference}^{{commit}}");
    git(dir, &["rev-parse", "--verify", "--quiet", &peeled])
        .ok()
        .map(|found| found.trim().to_string())
}

fn in_git(dir: &Path) -> Result<(), DetectError> {
    git(dir, &["rev-parse", "--is-inside-work-tree"])
        .map(|_| ())
        .map_err(|_| DetectError::NotGit(dir.display().to_string()))
}

pub fn repo_key(dir: &Path) -> String {
    if let Ok(url) = git(dir, &["config", "--get", "remote.origin.url"])
        && !url.trim().is_empty()
    {
        return url.trim().to_string();
    }
    std::path::absolute(dir)
        .unwrap_or_else(|_| dir.to_path_buf())
        .display()
        .to_string()
}

pub fn repo_path(dir: &Path) -> String {
    git(dir, &["rev-parse", "--show-prefix"])
        .map(|prefix| prefix.trim().trim_end_matches('/').to_string())
        .unwrap_or_default()
}

pub(crate) fn depends_on(dir: &Path, name: &str) -> bool {
    #[derive(Deserialize, Default)]
    #[serde(default, rename_all = "camelCase")]
    struct Package {
        dependencies: HashMap<String, String>,
        dev_dependencies: HashMap<String, String>,
    }
    fs::read(dir.join("package.json"))
        .ok()
        .and_then(|raw| serde_json::from_slice::<Package>(&raw).ok())
        .is_some_and(|pkg| {
            pkg.dependencies.contains_key(name) || pkg.dev_dependencies.contains_key(name)
        })
}

fn git(dir: &Path, args: &[&str]) -> Result<String, DetectError> {
    let fail = |message: String| DetectError::Git {
        command: args.first().copied().unwrap_or_default().to_string(),
        message,
    };
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|err: io::Error| fail(err.to_string()))?;
    if !out.status.success() {
        return Err(fail(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn paths(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split('\0')
        .filter(|path| !path.is_empty())
        .map(String::from)
}
