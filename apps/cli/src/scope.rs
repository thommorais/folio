use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use folio_application::Folio;
use folio_domain::{DomainError, Project};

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
    Ok(reference.map(|reference| match full_name(&reference) {
        Some(_) => short_name(&runtime::build(root.to_path_buf()), &reference),
        None => reference,
    }))
}

fn full_name(reference: &str) -> Option<(&str, &str)> {
    let parts: Vec<&str> = reference.trim().split('/').collect();
    let [_, domain, project] = parts[..] else {
        return None;
    };
    Some((domain, project))
}

pub fn short_name(folio: &Folio, reference: &str) -> String {
    let Some((domain, project)) = full_name(reference) else {
        return reference.to_string();
    };
    folio
        .project_ref(&format!("{project}-{domain}"))
        .map_or_else(|_| project.to_string(), |found| found.slug.to_string())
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

pub fn workspace_root(root: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    if let Some(root) = root {
        return Ok(root);
    }
    let mut directory = env::current_dir().context("cannot read current directory")?;
    loop {
        if directory.join("folio.toml").exists() {
            return Ok(directory);
        }
        if !directory.pop() {
            break;
        }
    }
    bail!("no folio.toml found; run `folio init` or pass --root")
}

pub fn resolve_project(folio: &Folio, reference: &str) -> anyhow::Result<Project> {
    let reference = short_name(folio, reference);
    match folio.project_ref(&reference) {
        Err(DomainError::NotFound(_) | DomainError::Invalid { .. }) => {
            Err(Failure::not_found(format!("project {reference} not found")).into())
        }
        found => Ok(found?),
    }
}

pub fn hook_project(
    root: &Path,
    folio: &Folio,
    directory: &Path,
) -> anyhow::Result<Option<Project>> {
    let Some(selection) = select(root, directory)? else {
        let mut projects = folio.list_projects()?;
        return Ok((projects.len() == 1).then(|| projects.remove(0)));
    };
    resolve_project(folio, &selection.project).map(Some)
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
