use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use folio_application::capture_service::{ConsentNotice, ConsentPort};
use folio_domain::{CapturePolicy, DomainError, DomainResult};
use serde::{Deserialize, Serialize};

const FILE: &str = ".folio/capture.toml";

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    #[serde(default)]
    consents: Vec<Consent>,
}

#[derive(Serialize, Deserialize)]
struct Consent {
    directory: String,
    policy: String,
    thinking: bool,
}

impl Consent {
    fn covers(&self, asked: &Consent) -> bool {
        Path::new(&asked.directory).starts_with(&self.directory)
            && self.policy == asked.policy
            && self.thinking == asked.thinking
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Channel {
    Terminal,
    HookMessage,
    Unseen,
}

pub struct Notices<'a> {
    pub root: &'a Path,
    pub channel: Channel,
}

impl ConsentPort for Notices<'_> {
    fn announce(&self, notice: &ConsentNotice) -> DomainResult<()> {
        announce(self.root, self.channel, notice)
            .map_err(|error| DomainError::Storage(format!("{error:#}")))
    }
}

fn announce(root: &Path, channel: Channel, notice: &ConsentNotice) -> anyhow::Result<()> {
    let ConsentNotice {
        source,
        policy,
        thinking,
        dry_run,
    } = *notice;
    let consent = Consent {
        directory: directory_of(source)?,
        policy: policy.as_str().to_string(),
        thinking,
    };
    let file = root.join(FILE);
    let mut stored: Stored = match fs::read_to_string(&file) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("read {}", file.display()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Stored::default(),
        Err(error) => return Err(error).with_context(|| format!("read {}", file.display())),
    };
    if stored.consents.iter().any(|given| given.covers(&consent)) {
        return Ok(());
    }
    if channel == Channel::Unseen {
        bail!(
            "the capture notice for {} was not shown yet",
            consent.directory
        );
    }
    let sessions = root.join("projects/<project>/sessions");
    let committed = match policy {
        CapturePolicy::Metadata => format!(
            "committed to Git with the workspace: session ids, working directory, branch, model, tool names, times and counts in {}",
            sessions.display()
        ),
        _ => format!(
            "stays on this machine: a gzip copy of each transcript in {}\n\
             committed to Git with the workspace: session titles, prompts, replies,{} tool calls and results, written and edited file contents, working directory, branch, model and git status file lists in {}",
            root.join(".folio/capture/raw").display(),
            if thinking { " thinking," } else { "" },
            sessions.display()
        ),
    };
    let text = format!(
        "folio capture reads: {}\n{committed}\nset FOLIO_CAPTURE=0 to turn capture off",
        consent.directory
    );
    if channel == Channel::HookMessage {
        println!("{}", serde_json::json!({"systemMessage": text}));
    } else {
        eprintln!("{text}");
    }
    if dry_run {
        return Ok(());
    }
    stored.consents.push(consent);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&file, toml::to_string(&stored)?).with_context(|| format!("write {}", file.display()))
}

fn directory_of(source: &Path) -> anyhow::Result<String> {
    let full = fs::canonicalize(source).with_context(|| format!("resolve {}", source.display()))?;
    let folder: PathBuf = match full.parent() {
        Some(parent) if full.is_file() => parent.to_path_buf(),
        _ => full,
    };
    Ok(folder.display().to_string())
}
