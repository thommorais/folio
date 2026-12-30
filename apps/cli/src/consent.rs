use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context;
use folio_domain::CapturePolicy;
use serde::{Deserialize, Serialize};

const FILE: &str = ".folio/capture.toml";

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    #[serde(default)]
    consents: Vec<Consent>,
}

#[derive(PartialEq, Serialize, Deserialize)]
struct Consent {
    directory: String,
    policy: String,
    thinking: bool,
}

pub struct Notice<'a> {
    pub root: &'a Path,
    pub source: &'a Path,
    pub policy: CapturePolicy,
    pub thinking: bool,
    pub dry_run: bool,
}

pub fn announce(notice: Notice) -> anyhow::Result<()> {
    let Notice {
        root,
        source,
        policy,
        thinking,
        dry_run,
    } = notice;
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
    if stored.consents.contains(&consent) {
        return Ok(());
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
    eprintln!(
        "folio capture reads: {}\n{committed}\nset FOLIO_CAPTURE=0 to turn capture off",
        consent.directory
    );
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
