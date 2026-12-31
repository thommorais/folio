use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use folio_domain::{DomainResult, SessionEvent};

use crate::secrets::is_secret_path;

#[derive(Clone, Debug)]
pub struct SessionRef {
    pub path: PathBuf,
    pub source_session_id: String,
    pub modified_at: Option<DateTime<Utc>>,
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
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub events: Vec<SessionEvent>,
    pub blobs: Vec<ParsedBlob>,
    pub meta: BTreeMap<String, String>,
    pub raw: Vec<u8>,
}

impl ParsedSession {
    pub fn without_content(self) -> Self {
        Self {
            title: self.source_session_id.clone(),
            events: Vec::new(),
            blobs: Vec::new(),
            raw: Vec::new(),
            ..self
        }
    }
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
