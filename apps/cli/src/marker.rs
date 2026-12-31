use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "Stored")]
pub struct Binding {
    pub ticket: String,
    at: Option<DateTime<Utc>>,
    session: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Ticket(String),
    Binding {
        ticket: String,
        at: Option<DateTime<Utc>>,
        session: Option<String>,
    },
}

impl From<Stored> for Binding {
    fn from(stored: Stored) -> Self {
        match stored {
            Stored::Ticket(ticket) => Self {
                ticket,
                at: None,
                session: None,
            },
            Stored::Binding {
                ticket,
                at,
                session,
            } => Self {
                ticket,
                at,
                session,
            },
        }
    }
}

impl Binding {
    pub fn made_now(ticket: &str, session: Option<&str>) -> Self {
        Self {
            ticket: ticket.to_string(),
            at: Some(Utc::now()),
            session: session.map(str::to_string),
        }
    }

    pub fn replaces_choice_of(&self, session: &str, chosen_at: DateTime<Utc>) -> bool {
        self.at.is_some_and(|at| at > chosen_at)
            && self.session.as_deref().is_none_or(|by| by == session)
    }
}

pub fn get(root: &Path, checkout: &Path) -> anyhow::Result<Option<Binding>> {
    Ok(load(root)?.remove(&canonical(checkout)?))
}

pub fn set(root: &Path, checkout: &Path, binding: Binding) -> anyhow::Result<()> {
    let mut markers = load(root)?;
    markers.insert(canonical(checkout)?, binding);
    save(root, &markers)
}

pub fn take(root: &Path, checkout: &Path) -> anyhow::Result<Option<Binding>> {
    let mut markers = load(root)?;
    let binding = markers.remove(&canonical(checkout)?);
    if binding.is_some() {
        save(root, &markers)?;
    }
    Ok(binding)
}

fn canonical(directory: &Path) -> anyhow::Result<PathBuf> {
    fs::canonicalize(directory).with_context(|| format!("cannot read {}", directory.display()))
}

fn markers_path(root: &Path) -> PathBuf {
    root.join(".folio").join("sessions.json")
}

fn load(root: &Path) -> anyhow::Result<BTreeMap<PathBuf, Binding>> {
    let path = markers_path(root);
    match fs::read_to_string(&path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn save(root: &Path, markers: &BTreeMap<PathBuf, Binding>) -> anyhow::Result<()> {
    let path = markers_path(root);
    fs::create_dir_all(root.join(".folio"))?;
    let text = serde_json::to_string_pretty(markers)?;
    fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
}
