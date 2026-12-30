use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use folio_domain::{DomainResult, SessionEvent, SessionStatus};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug)]
pub struct SessionRef {
    pub path: PathBuf,
    pub source_session_id: String,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ParseOptions {
    pub with_thinking: bool,
}

#[derive(Clone, Debug)]
pub struct ParsedBlob {
    pub id: String,
    pub bytes: Vec<u8>,
    pub content_type: String,
}

#[derive(Clone, Debug)]
pub struct ParsedSession {
    pub source_session_id: String,
    pub agent: &'static str,
    pub title: String,
    pub cwd: String,
    pub git_branch: String,
    pub git_base: String,
    pub model: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: SessionStatus,
    pub events: Vec<SessionEvent>,
    pub blobs: Vec<ParsedBlob>,
    pub meta: BTreeMap<String, String>,
    pub raw: Vec<u8>,
}

pub trait CaptureSource: Send + Sync {
    fn name(&self) -> &'static str;
    fn default_roots(&self) -> DomainResult<Vec<PathBuf>>;
    fn discover(&self, roots: &[PathBuf]) -> DomainResult<Vec<SessionRef>>;
    fn parse(&self, session: &SessionRef, options: ParseOptions) -> DomainResult<ParsedSession>;

    fn tail(
        &self,
        session: &SessionRef,
        after: u32,
        options: ParseOptions,
    ) -> DomainResult<Vec<SessionEvent>> {
        let mut events = self.parse(session, options)?.events;
        events.retain(|event| event.seq > after);
        Ok(events)
    }
}

pub const MAX_TEXT: usize = 20_000;
const MAX_JSON: usize = 16_000;

pub fn is_secret_path(path: &str) -> bool {
    let name = Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .trim_end_matches('*')
        .to_ascii_lowercase();
    name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".pem")
        || name.ends_with(".key")
        || name.starts_with("id_rsa")
        || name == ".npmrc"
        || name == ".netrc"
}

const READERS: [&str; 5] = ["cat", "head", "tail", "less", "-in"];

pub fn mentions_secret_path(text: &str) -> bool {
    let unescaped = text
        .replace("\\n", " ")
        .replace("\\t", " ")
        .replace("\\r", " ");
    let mut previous = "";
    for word in unescaped.split(|character: char| {
        character.is_whitespace() || "\"'`(){}[]<>=:,;|&\\".contains(character)
    }) {
        if word.is_empty() {
            continue;
        }
        let key_property =
            word.ends_with(".key") && !word.contains('/') && !READERS.contains(&previous);
        if !key_property && is_secret_path(word) {
            return true;
        }
        previous = word;
    }
    false
}

pub fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

pub fn truncate_json(value: &Value) -> String {
    let text = value.to_string();
    let chars = text.chars().count();
    if chars > MAX_JSON {
        serde_json::json!({"truncated": true, "chars": chars}).to_string()
    } else {
        text
    }
}

pub fn first_line(text: &str) -> String {
    truncate(text.lines().next().unwrap_or_default().trim(), 200)
}

pub fn hash_line(line: &str) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(line.as_bytes())))
}

pub fn new_blob(bytes: &[u8], content_type: &str) -> ParsedBlob {
    ParsedBlob {
        id: format!("sha256:{}", hex::encode(Sha256::digest(bytes))),
        bytes: bytes.to_vec(),
        content_type: content_type.to_string(),
    }
}
