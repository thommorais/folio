use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;

pub fn get(root: &Path, checkout: &Path) -> anyhow::Result<Option<String>> {
    Ok(load(root)?.remove(&canonical(checkout)?))
}

pub fn set(root: &Path, checkout: &Path, ticket: &str) -> anyhow::Result<()> {
    let mut markers = load(root)?;
    markers.insert(canonical(checkout)?, ticket.to_string());
    save(root, &markers)
}

pub fn take(root: &Path, checkout: &Path) -> anyhow::Result<Option<String>> {
    let mut markers = load(root)?;
    let ticket = markers.remove(&canonical(checkout)?);
    if ticket.is_some() {
        save(root, &markers)?;
    }
    Ok(ticket)
}

fn canonical(directory: &Path) -> anyhow::Result<PathBuf> {
    fs::canonicalize(directory).with_context(|| format!("cannot read {}", directory.display()))
}

fn markers_path(root: &Path) -> PathBuf {
    root.join(".folio").join("sessions.json")
}

fn load(root: &Path) -> anyhow::Result<BTreeMap<PathBuf, String>> {
    let path = markers_path(root);
    match fs::read_to_string(&path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn save(root: &Path, markers: &BTreeMap<PathBuf, String>) -> anyhow::Result<()> {
    let path = markers_path(root);
    fs::create_dir_all(root.join(".folio"))?;
    let text = serde_json::to_string_pretty(markers)?;
    fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
}
