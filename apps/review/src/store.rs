use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    #[serde(default)]
    pub seq: u64,
    #[serde(rename = "idempotency_key", default)]
    pub key: String,
    #[serde(default)]
    pub actor: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub expected_revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<Box<RawValue>>,
    #[serde(default = "verify_events::zero_time")]
    pub at: DateTime<Utc>,
}

impl Default for Event {
    fn default() -> Self {
        Event {
            seq: 0,
            key: String::new(),
            actor: String::new(),
            action: String::new(),
            expected_revision: 0,
            payload: None,
            at: verify_events::zero_time(),
        }
    }
}

impl Event {
    pub fn payload_str(&self) -> &str {
        self.payload.as_deref().map_or("null", RawValue::get)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Log {
    pub events: Vec<Event>,
    pub truncated: bool,
}

impl Log {
    pub fn revision(&self) -> u64 {
        self.events.last().map_or(0, |event| event.seq)
    }

    pub fn find(&self, key: &str) -> Option<&Event> {
        self.events.iter().find(|event| event.key == key)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("the review is at revision {current}, not {expected}. Read it again and resubmit")]
    Stale { expected: u64, current: u64 },
    #[error("event {index} of the review file is not valid: {source}")]
    Corrupt {
        index: usize,
        source: serde_json::Error,
    },
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

pub struct Store {
    path: PathBuf,
    now: fn() -> DateTime<Utc>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Self {
        Store::with_clock(path, Utc::now)
    }

    pub fn with_clock(path: impl AsRef<Path>, now: fn() -> DateTime<Utc>) -> Self {
        Store {
            path: path.as_ref().to_path_buf(),
            now,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn read(&self) -> Result<Log, StoreError> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Log::default()),
            Err(err) => return Err(err.into()),
        };
        file.lock_shared()?;
        let mut data = Vec::new();
        let read = file.read_to_end(&mut data);
        file.unlock()?;
        read?;
        Ok(parse(&data)?.0)
    }

    pub fn append(&self, mut event: Event) -> Result<Event, StoreError> {
        if let Some(dir) = self.path.parent() {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)?;
        }
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&self.path)?;
        file.lock()?;
        let result = self.append_locked(&mut file, &mut event);
        file.unlock()?;
        result.map(|()| event)
    }

    fn append_locked(&self, file: &mut File, event: &mut Event) -> Result<(), StoreError> {
        let mut data = Vec::new();
        file.read_to_end(&mut data)?;
        let (log, complete) = parse(&data)?;
        if let Some(original) = log.find(&event.key) {
            *event = original.clone();
            return Ok(());
        }
        if event.expected_revision != log.revision() {
            return Err(StoreError::Stale {
                expected: event.expected_revision,
                current: log.revision(),
            });
        }
        if log.truncated {
            file.set_len(complete as u64)?;
        }
        event.seq = log.revision() + 1;
        event.at = (self.now)();
        let mut line = serde_json::to_vec(event)?;
        line.push(b'\n');
        file.seek(SeekFrom::Start(complete as u64))?;
        file.write_all(&line)?;
        file.sync_all()?;
        Ok(())
    }
}

fn parse(data: &[u8]) -> Result<(Log, usize), StoreError> {
    let mut log = Log::default();
    let mut complete = 0;
    while complete < data.len() {
        let Some(end) = data[complete..].iter().position(|&b| b == b'\n') else {
            log.truncated = true;
            break;
        };
        let line = &data[complete..complete + end];
        let event = serde_json::from_slice(line).map_err(|source| StoreError::Corrupt {
            index: log.events.len() + 1,
            source,
        })?;
        log.events.push(event);
        complete += end + 1;
    }
    Ok((log, complete))
}
