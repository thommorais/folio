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

fn files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    files
}

pub fn queued(root: &Path) -> usize {
    files(&spool(root)).len()
}

pub fn given_up(root: &Path) -> usize {
    files(&failed(root)).len()
}

pub enum Attempt {
    Done,
    Refused(String),
}

pub fn drain(
    root: &Path,
    mut import: impl FnMut(&Observation) -> anyhow::Result<Attempt>,
) -> anyhow::Result<()> {
    let mut tried = HashSet::new();
    let next = |tried: &HashSet<PathBuf>| {
        files(&spool(root))
            .into_iter()
            .find(|path| !tried.contains(path))
    };
    while next(&tried).is_some() {
        let lock = fs::File::create(spool(root).join("drain.lock"))?;
        if lock.try_lock().is_err() {
            return Ok(());
        }
        while let Some(path) = next(&tried) {
            settle(root, &path, &mut import)?;
            tried.insert(path);
        }
    }
    Ok(())
}

fn settle(
    root: &Path,
    path: &Path,
    import: &mut impl FnMut(&Observation) -> anyhow::Result<Attempt>,
) -> anyhow::Result<()> {
    let mut observation: Observation = match serde_json::from_slice(&fs::read(path)?) {
        Ok(observation) => observation,
        Err(error) => return give_up(root, path, &error.to_string()),
    };
    match import(&observation) {
        Ok(Attempt::Done) => fs::remove_file(path)?,
        Ok(Attempt::Refused(reason)) => give_up(root, path, &reason)?,
        Err(error) => {
            report(&error.to_string());
            observation.attempts += 1;
            write(path, &observation)?;
            if observation.is_hopeless() {
                give_up(root, path, "retried too often")?;
            }
        }
    }
    Ok(())
}

fn give_up(root: &Path, path: &Path, reason: &str) -> anyhow::Result<()> {
    report(reason);
    let folder = failed(root);
    fs::create_dir_all(&folder)?;
    if let Some(name) = path.file_name() {
        fs::rename(path, folder.join(name))?;
    }
    Ok(())
}

fn report(reason: &str) {
    if std::env::var("FOLIO_DEBUG").is_ok() {
        eprintln!("folio capture: {reason}");
    }
}
