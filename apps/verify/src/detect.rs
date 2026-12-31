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
}

pub fn changed_files(dir: &Path) -> Result<Vec<String>, DetectError> {
    if git(dir, &["rev-parse", "--is-inside-work-tree"]).is_err() {
        return Err(DetectError::NotGit(dir.display().to_string()));
    }
    let tracked = git(dir, &["diff", "--name-only", "--relative", "HEAD"])
        .or_else(|_| git(dir, &["ls-files", "--cached"]))?;
    let untracked = git(dir, &["ls-files", "--others", "--exclude-standard"])?;
    Ok(lines(&tracked).chain(lines(&untracked)).collect())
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

fn lines(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
}
