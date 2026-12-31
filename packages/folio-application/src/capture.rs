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

pub trait IgnoredFiles {
    fn is_ignored(&self, directory: &str, path: &str) -> bool;
}

#[derive(Clone, Copy, Default)]
pub struct ParseOptions<'a> {
    pub with_thinking: bool,
    pub ignored: Option<&'a dyn IgnoredFiles>,
}

impl ParseOptions<'_> {
    pub fn is_private(&self, directory: &str, path: &str) -> bool {
        is_secret_path(path)
            || self
                .ignored
                .is_some_and(|ignored| ignored.is_ignored(directory, path))
    }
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

const SEPARATORS: &str = "\"'`(){}[]<>=:,;|&\\";
const CODE_KEYWORDS: [&str; 14] = [
    "return", "typeof", "in", "of", "const", "let", "await", "new", "case", "delete", "void",
    "yield", "else", "throw",
];

#[derive(Clone, Copy, PartialEq)]
enum Text {
    Command,
    Code,
}

pub fn command_mentions_secret_path(command: &str) -> bool {
    names_secret_file(command, Text::Command)
}

pub fn mentions_secret_path(code: &str) -> bool {
    names_secret_file(code, Text::Code)
}

fn names_secret_file(text: &str, kind: Text) -> bool {
    let text = text
        .replace("\\\\\\n", " ")
        .replace("\\\n", " ")
        .replace("\\n", "\n")
        .replace("\\t", " ")
        .replace("\\r", " ");
    let mut start = 0;
    text.split(|character: char| character.is_whitespace() || SEPARATORS.contains(character))
        .any(|word| {
            let before = &text[..start];
            let after = text[start + word.len()..].chars().next();
            start += word.len() + after.map_or(0, char::len_utf8);
            if word.is_empty() || !is_secret_path(word) {
                return false;
            }
            if !word.to_ascii_lowercase().ends_with(".key") || word.contains('/') {
                return true;
            }
            let expanded = word.eq_ignore_ascii_case(".key") && before.ends_with('}');
            kind == Text::Command || expanded || !reads_property(before)
        })
}

fn reads_property(before: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or_default();
    let trimmed = line.trim_end();
    let Some(last) = trimmed.chars().next_back() else {
        return true;
    };
    let attached = trimmed.len() == line.len();
    let patch_header = trimmed.ends_with(" File:") || trimmed.ends_with("Move to:");
    let redirect = last == '<' || (last == '>' && !trimmed.ends_with("=>"));
    let assignment = attached
        && last == '='
        && trimmed[..trimmed.len() - 1]
            .chars()
            .next_back()
            .is_some_and(|character| character.is_ascii_alphanumeric());
    if patch_header || redirect || assignment || "\"'`".contains(last) {
        return false;
    }
    if attached || SEPARATORS.contains(last) {
        return true;
    }
    let word = trimmed
        .rsplit(|character: char| character.is_whitespace() || SEPARATORS.contains(character))
        .next()
        .unwrap_or_default();
    let operator = word != "--" && !word.chars().any(char::is_alphanumeric);
    operator || CODE_KEYWORDS.contains(&word)
}

pub fn touches_files(tool: &str) -> bool {
    matches!(
        tool,
        "Write"
            | "Edit"
            | "NotebookEdit"
            | "Bash"
            | "Agent"
            | "Task"
            | "exec"
            | "exec_command"
            | "apply_patch"
            | "shell"
    ) || tool.starts_with("mcp__")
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
