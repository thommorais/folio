use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const MAX_BYTES: usize = 16 * 1024;
const MAX_ATTEMPTS: u32 = 5;
const PROMPT_SECONDS: i64 = 60;
const GIVE_UP_SECONDS: i64 = 3_600;

const EVENTS: [&str; 7] = [
    "stop",
    "turn_end",
    "pre_compact",
    "session_end",
    "session_switch",
    "subagent_end",
    "interrupt",
];

#[derive(Serialize, Deserialize)]
pub struct Observation {
    pub version: u32,
    #[serde(default)]
    pub event: String,
    pub source_app: String,
    pub session_id: String,
    pub project: PathBuf,
    pub transcript_path: PathBuf,
    #[serde(default)]
    pub bound_project: String,
    #[serde(default)]
    pub queued_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub attempts: u32,
}

impl Observation {
    pub fn parse(body: &str, event: &str) -> Result<Self, String> {
        if body.len() > MAX_BYTES {
            return Err(format!("the observation is over {MAX_BYTES} bytes"));
        }
        let mut observation: Self = serde_json::from_str(body).map_err(|err| err.to_string())?;
        if observation.version != 1 {
            return Err(format!("unknown version {}", observation.version));
        }
        if !EVENTS.contains(&event) {
            return Err(format!("unknown event {event}"));
        }
        if !observation.event.is_empty() && observation.event != event {
            return Err("the event differs from --event".to_string());
        }
        observation.event = event.to_string();
        observation.bound_project = String::new();
        observation.queued_at = None;
        observation.attempts = 0;
        if !["claude-code", "codex"].contains(&observation.source_app.as_str()) {
            return Err(format!("unknown source_app {}", observation.source_app));
        }
        if observation.session_id.trim().is_empty() {
            return Err("session_id is empty".to_string());
        }
        if !observation.project.is_absolute() || !observation.transcript_path.is_absolute() {
            return Err("project and transcript_path must be absolute".to_string());
        }
        Ok(observation)
    }

    pub fn is_prompt(&self) -> bool {
        self.queued_at
            .is_none_or(|at| (Utc::now() - at).num_seconds() < PROMPT_SECONDS)
    }

    fn is_hopeless(&self) -> bool {
        self.attempts >= MAX_ATTEMPTS
            && self
                .queued_at
                .is_some_and(|at| (Utc::now() - at).num_seconds() >= GIVE_UP_SECONDS)
    }

    pub fn ends_session(&self) -> bool {
        matches!(self.event.as_str(), "stop" | "session_end")
    }
}

fn spool(root: &Path) -> PathBuf {
    root.join(".folio/spool")
}

fn failed(root: &Path) -> PathBuf {
    spool(root).join("failed")
}

fn write(path: &Path, observation: &Observation) -> anyhow::Result<()> {
    let partial = path.with_extension("partial");
    fs::write(&partial, serde_json::to_vec(observation)?)?;
    fs::rename(&partial, path)?;
    Ok(())
}

pub fn enqueue(root: &Path, observation: &Observation) -> anyhow::Result<()> {
    let folder = spool(root);
    fs::create_dir_all(&folder)?;
    write(
        &folder.join(format!("{}.json", ulid::Ulid::new())),
        observation,
    )
}

fn records(folder: &Path) -> Vec<(PathBuf, Observation)> {
    let mut records: Vec<(PathBuf, Observation)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .filter_map(|path| {
            let observation = serde_json::from_slice(&fs::read(&path).ok()?).ok()?;
            Some((path, observation))
        })
        .collect();
    records.sort_by(|left, right| left.0.cmp(&right.0));
    records
}

pub fn queued(root: &Path) -> Vec<(PathBuf, Observation)> {
    records(&spool(root))
}

pub fn given_up(root: &Path) -> usize {
    records(&failed(root)).len()
}

pub fn drain(
    root: &Path,
    mut import: impl FnMut(&Observation) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let mut tried = HashSet::new();
    loop {
        let lock = fs::File::create(spool(root).join("drain.lock"))?;
        if lock.try_lock().is_err() {
            return Ok(());
        }
        loop {
            let waiting: Vec<(PathBuf, Observation)> = queued(root)
                .into_iter()
                .filter(|(path, _)| !tried.contains(path))
                .collect();
            if waiting.is_empty() {
                break;
            }
        for (path, mut observation) in waiting {
            tried.insert(path.clone());
            let Err(error) = import(&observation) else {
                fs::remove_file(path)?;
                continue;
            };
            if std::env::var("FOLIO_DEBUG").is_ok() {
                eprintln!("folio capture: {error}");
            }
            observation.attempts += 1;
            write(&path, &observation)?;
            if observation.is_hopeless()
                && let Some(name) = path.file_name()
            {
                fs::create_dir_all(failed(root))?;
                fs::rename(&path, failed(root).join(name))?;
            }
        }
        }
        drop(lock);
        if queued(root).iter().all(|(path, _)| tried.contains(path)) {
            return Ok(());
        }
    }
}
