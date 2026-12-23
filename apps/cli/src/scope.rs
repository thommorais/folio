use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::failure::Failure;
use crate::runtime;

pub const PROJECT_VARIABLE: &str = "FOLIO_PROJECT";

pub struct Selection {
    pub project: String,
    pub source: String,
}

pub fn select(root: &Path, directory: &Path) -> anyhow::Result<Option<Selection>> {
    if let Ok(project) = env::var(PROJECT_VARIABLE)
        && !project.is_empty()
    {
        return Ok(Some(Selection {
            project,
            source: PROJECT_VARIABLE.to_string(),
        }));
    }
    let bindings = load(root)?;
    if bindings.is_empty() {
        return Ok(None);
    }
    let directory = canonical(directory)?;
    Ok(directory.ancestors().find_map(|folder| {
        bindings.get(folder).map(|project| Selection {
            project: project.clone(),
            source: format!("folder {}", folder.display()),
        })
    }))
}

pub fn optional(root: &Path, flag: Option<String>) -> anyhow::Result<Option<String>> {
    let reference = match flag {
        Some(flag) => Some(flag),
        None => {
            let directory = env::current_dir().context("cannot read current directory")?;
            select(root, &directory)?.map(|selection| selection.project)
        }
    };
    reference
        .map(|reference| short_name(root, reference))
        .transpose()
}

pub fn short_name(root: &Path, reference: String) -> anyhow::Result<String> {
    let parts: Vec<&str> = reference.trim().split('/').collect();
    let [_, domain, project] = parts[..] else {
        return Ok(reference);
    };
    let folio = runtime::build(root.to_path_buf());
    let with_domain = format!("{project}-{domain}");
    Ok(match folio.project_ref(&with_domain) {
        Ok(found) => found.slug.to_string(),
        Err(_) => project.to_string(),
    })
}

pub fn needed(project: Option<String>) -> anyhow::Result<String> {
    project.ok_or_else(|| {
        Failure::usage(
            "no project: pass --project, run `folio use PROJECT --here`, or set FOLIO_PROJECT",
        )
        .into()
    })
}

pub fn require(root: &Path, flag: Option<String>) -> anyhow::Result<String> {
    needed(optional(root, flag)?)
}

pub fn bind(root: &Path, directory: &Path, project: &str) -> anyhow::Result<PathBuf> {
    let directory = canonical(directory)?;
    let mut bindings = load(root)?;
    bindings.insert(directory.clone(), project.to_string());
    save(root, &bindings)?;
    Ok(directory)
}

pub fn unbind(root: &Path, directory: &Path) -> anyhow::Result<(PathBuf, bool)> {
    let directory = canonical(directory)?;
    let mut bindings = load(root)?;
    let removed = bindings.remove(&directory).is_some();
    if removed {
        save(root, &bindings)?;
    }
    Ok((directory, removed))
}

fn canonical(directory: &Path) -> anyhow::Result<PathBuf> {
    fs::canonicalize(directory).with_context(|| format!("cannot read {}", directory.display()))
}

fn bindings_path(root: &Path) -> PathBuf {
    root.join(".folio").join("bindings.json")
}

fn load(root: &Path) -> anyhow::Result<BTreeMap<PathBuf, String>> {
    let path = bindings_path(root);
    match fs::read_to_string(&path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn save(root: &Path, bindings: &BTreeMap<PathBuf, String>) -> anyhow::Result<()> {
    let path = bindings_path(root);
    fs::create_dir_all(root.join(".folio"))?;
    let text = serde_json::to_string_pretty(bindings)?;
    fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
}
