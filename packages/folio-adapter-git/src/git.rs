use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use folio_application::ports::{SyncPort, SyncReport, SyncStatus};
use folio_domain::audit::pick_actor;
use folio_domain::{DomainError, DomainResult};

#[derive(Clone, Debug)]
pub struct GitSync {
    root: PathBuf,
}

fn run_git(directory: &Path, args: &[&str]) -> DomainResult<Output> {
    Command::new("git")
        .arg("-C")
        .arg(directory)
        .args(args)
        .output()
        .map_err(|error| DomainError::Sync(format!("cannot run git: {error}")))
}

const UNTRUSTED: [&str; 4] = [
    "-c",
    "safe.bareRepository=explicit",
    "-c",
    "core.fsmonitor=false",
];

pub fn git_output(directory: impl AsRef<Path>, args: &[&str]) -> DomainResult<String> {
    GitSync::new(directory.as_ref()).output(&[&UNTRUSTED[..], args].concat(), "git failed")
}

impl GitSync {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn user(&self) -> String {
        let env = |name: &str| std::env::var(name).ok();
        pick_actor([
            env("FOLIO_USER"),
            self.output(&["config", "user.email"], "read the Git email")
                .ok(),
            env("USER"),
            env("USERNAME"),
            env("LOGNAME"),
        ])
    }

    fn run(&self, args: &[&str]) -> DomainResult<Output> {
        run_git(&self.root, args)
    }

    fn output(&self, args: &[&str], action: &str) -> DomainResult<String> {
        let output = self.run(args)?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(DomainError::Sync(format!(
                "{action}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }

    fn conflicts(&self) -> DomainResult<Vec<String>> {
        let output = self.run(&["diff", "--name-only", "--diff-filter=U"])?;
        if !output.status.success() {
            return Ok(Vec::new());
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect())
    }

    fn is_repo(&self) -> DomainResult<bool> {
        let output = self.run(&["rev-parse", "--is-inside-work-tree"])?;
        Ok(output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "true")
    }

    fn has_upstream(&self) -> DomainResult<bool> {
        let output = self.run(&[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ])?;
        Ok(output.status.success())
    }

    pub fn auto(&self, message: &str) -> DomainResult<SyncReport> {
        if !self.is_repo()? {
            return Err(DomainError::Sync(
                "not a git repository; run folio sync init".to_string(),
            ));
        }
        let mut parts = Vec::new();
        let commit = self.commit(message)?;
        parts.push(commit.message);
        if !self.has_upstream()? {
            parts.push("no upstream; committed locally".to_string());
            return Ok(SyncReport {
                message: parts.join("; "),
                conflicts: Vec::new(),
            });
        }
        let pull = match self.pull() {
            Ok(report) => report,
            Err(error) => {
                let _ = self.run(&["rebase", "--abort"]);
                return Err(error);
            }
        };
        parts.push(pull.message);
        let push = self.push()?;
        parts.push(push.message);
        Ok(SyncReport {
            message: parts.join("; "),
            conflicts: Vec::new(),
        })
    }
}

impl SyncPort for GitSync {
    fn status(&self) -> DomainResult<SyncStatus> {
        if !self.is_repo()? {
            return Ok(SyncStatus::default());
        }
        let branch = match self.run(&["rev-parse", "--abbrev-ref", "HEAD"]) {
            Ok(output) if output.status.success() => {
                let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if value == "HEAD" { None } else { Some(value) }
            }
            _ => None,
        };
        let porcelain = self.output(&["status", "--porcelain"], "git status")?;
        let dirty = !porcelain.is_empty();
        let (ahead, behind) =
            match self.run(&["rev-list", "--left-right", "--count", "HEAD...@{upstream}"]) {
                Ok(output) if output.status.success() => {
                    let text = String::from_utf8_lossy(&output.stdout);
                    let mut parts = text.split_whitespace();
                    let ahead = parts
                        .next()
                        .and_then(|value| value.parse().ok())
                        .unwrap_or(0);
                    let behind = parts
                        .next()
                        .and_then(|value| value.parse().ok())
                        .unwrap_or(0);
                    (ahead, behind)
                }
                _ => (0, 0),
            };
        let conflicts = self.conflicts()?;
        Ok(SyncStatus {
            is_repo: true,
            branch,
            dirty,
            ahead,
            behind,
            conflicts,
        })
    }

    fn init(&self) -> DomainResult<SyncReport> {
        if self.is_repo()? {
            return Ok(SyncReport {
                message: "already a git repository".to_string(),
                conflicts: Vec::new(),
            });
        }
        self.output(&["init"], "git init")?;
        let ignore = self.root.join(".gitignore");
        let contents = fs::read_to_string(&ignore).unwrap_or_default();
        if !contents.lines().any(|line| line.trim() == ".folio/") {
            let mut next = contents;
            if !next.is_empty() && !next.ends_with('\n') {
                next.push('\n');
            }
            next.push_str(".folio/\n");
            fs::write(&ignore, next)
                .map_err(|error| DomainError::Sync(format!("cannot write .gitignore: {error}")))?;
        }
        Ok(SyncReport {
            message: "initialized git repository".to_string(),
            conflicts: Vec::new(),
        })
    }

    fn pull(&self) -> DomainResult<SyncReport> {
        let output = self.run(&["pull", "--rebase"])?;
        if !output.status.success() {
            let conflicts = self.conflicts()?;
            let suffix = if conflicts.is_empty() {
                String::new()
            } else {
                format!("; conflicts: {}", conflicts.join(", "))
            };
            return Err(DomainError::Sync(format!(
                "git pull failed: {}{suffix}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(SyncReport {
            message: "pulled".to_string(),
            conflicts: self.conflicts()?,
        })
    }

    fn commit(&self, message: &str) -> DomainResult<SyncReport> {
        self.output(&["add", "-A"], "git add")?;
        let staged = self.run(&["diff", "--cached", "--quiet"])?;
        if staged.status.success() {
            return Ok(SyncReport {
                message: "nothing to commit".to_string(),
                conflicts: Vec::new(),
            });
        }
        self.output(&["commit", "-m", message], "git commit")?;
        Ok(SyncReport {
            message: format!("committed: {message}"),
            conflicts: Vec::new(),
        })
    }

    fn push(&self) -> DomainResult<SyncReport> {
        let output = self.run(&["push"])?;
        if !output.status.success() {
            return Err(DomainError::Sync(format!(
                "git push failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(SyncReport {
            message: "pushed".to_string(),
            conflicts: Vec::new(),
        })
    }
}
