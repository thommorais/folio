use std::env;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const SWITCH: &str = "FOLIO_USAGE";
const CHARS_PER_TOKEN: usize = 4;

#[derive(Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Resume {
        at: DateTime<Utc>,
        ticket: String,
        tokens: Option<usize>,
    },
    ClaimConflict {
        at: DateTime<Utc>,
        ticket: String,
    },
}

impl Event {
    pub fn at(&self) -> DateTime<Utc> {
        match self {
            Event::Resume { at, .. } | Event::ClaimConflict { at, .. } => *at,
        }
    }
}

pub fn resumed(root: &Path, ticket: &str, compact: Option<&str>) {
    record(
        root,
        &Event::Resume {
            at: Utc::now(),
            ticket: ticket.to_string(),
            tokens: compact.map(|text| text.chars().count().div_ceil(CHARS_PER_TOKEN)),
        },
    );
}

pub fn claim_conflict(root: &Path, ticket: &str) {
    record(
        root,
        &Event::ClaimConflict {
            at: Utc::now(),
            ticket: ticket.to_string(),
        },
    );
}

pub fn read(root: &Path) -> anyhow::Result<Option<Vec<Event>>> {
    let path = events_path(root);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(Some(
            text.lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect(),
        )),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn events_path(root: &Path) -> PathBuf {
    root.join(".folio").join("usage.ndjson")
}

fn record(root: &Path, event: &Event) {
    if env::var(SWITCH).ok().as_deref() != Some("1") {
        return;
    }
    let Ok(line) = serde_json::to_string(event) else {
        return;
    };
    let _ = fs::create_dir_all(root.join(".folio"));
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(events_path(root))
    {
        let _ = writeln!(file, "{line}");
    }
}
