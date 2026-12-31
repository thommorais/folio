use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use folio_domain::{DomainResult, SessionActor, SessionEvent, SessionEventKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::capture::{ParsedBlob, ParsedSession};

pub const DERIVED: &str = "derived";
const MAX_TEXT: usize = 20_000;
const MAX_SYSTEM: usize = 2_048;
const MAX_JSON: usize = 16_000;
const MAX_PATCH: usize = 16_000;
const MAX_BLOB: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Origin {
    pub at: DateTime<Utc>,
    pub key: String,
    pub block_index: u32,
    pub parent_uuid: Option<String>,
    pub sidechain: bool,
    pub source_type: String,
    pub raw_hash: String,
}

#[derive(Default)]
pub struct Source {
    pub agent: &'static str,
    pub session_id: String,
    pub cwd: String,
    pub git_branch: String,
    pub git_base: String,
    pub model: String,
    pub version: String,
    pub version_key: &'static str,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
}

#[derive(Default)]
pub struct Transcript {
    events: Vec<SessionEvent>,
    blobs: Vec<ParsedBlob>,
    tools: BTreeSet<String>,
    title: String,
    turn_open: bool,
}

impl Transcript {
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn next_seq(&self) -> u32 {
        self.events.len() as u32 + 1
    }

    pub fn in_turn(&self) -> bool {
        self.turn_open
    }

    pub fn name(&mut self, title: &str) {
        self.title = title.to_string();
    }

    pub fn push(
        &mut self,
        origin: Origin,
        kind: SessionEventKind,
        actor: SessionActor,
        payload: Value,
    ) -> DomainResult<()> {
        self.events.push(SessionEvent::create(
            self.next_seq(),
            kind,
            actor,
            origin.at,
            payload.to_string(),
            origin.key,
            origin.block_index,
            origin.parent_uuid,
            origin.sidechain,
            origin.source_type,
            origin.raw_hash,
        )?);
        Ok(())
    }

    pub fn start(&mut self, origin: Origin, source: &Source) -> DomainResult<()> {
        if !self.is_empty() {
            return Ok(());
        }
        self.push(
            origin,
            SessionEventKind::SessionStart,
            SessionActor::System,
            json!({
                "agent": source.agent,
                "cwd": source.cwd,
                "branch": source.git_branch,
                "head": source.git_base,
                "version": source.version,
            }),
        )
    }

    pub fn open_turn(&mut self, origin: Origin, prompt: &str) -> DomainResult<()> {
        self.turn_open = true;
        if self.title.is_empty() {
            self.title = first_line(prompt);
        }
        self.push(
            origin,
            SessionEventKind::TurnStart,
            SessionActor::User,
            json!({
                "prompt": truncate(prompt, MAX_TEXT),
                "prompt_chars": prompt.chars().count(),
            }),
        )
    }

    pub fn close_turn(&mut self, origin: Origin, status: &str) -> DomainResult<()> {
        if !self.turn_open {
            return Ok(());
        }
        self.turn_open = false;
        self.push(
            origin,
            SessionEventKind::TurnEnd,
            SessionActor::Agent,
            json!({"status": status}),
        )
    }

    pub fn message(&mut self, origin: Origin, actor: SessionActor, text: &str) -> DomainResult<()> {
        let role = match actor {
            SessionActor::User => "user",
            _ => "assistant",
        };
        self.push(
            origin,
            SessionEventKind::Message,
            actor,
            json!({"role": role, "text": truncate(text, MAX_TEXT)}),
        )
    }

    pub fn thinking(&mut self, origin: Origin, text: &str) -> DomainResult<()> {
        self.push(
            origin,
            SessionEventKind::Thinking,
            SessionActor::Agent,
            json!({"text": truncate(text, MAX_TEXT)}),
        )
    }

    pub fn system(&mut self, origin: Origin, text: &str) -> DomainResult<()> {
        self.push(
            origin,
            SessionEventKind::System,
            SessionActor::System,
            json!({"text": truncate(text, MAX_SYSTEM)}),
        )
    }

    pub fn call(
        &mut self,
        origin: Origin,
        name: &str,
        stored: &Value,
        input: &Value,
    ) -> DomainResult<()> {
        self.tools.insert(name.to_string());
        self.push(
            origin,
            SessionEventKind::ToolCall,
            SessionActor::Tool,
            json!({
                "name": name,
                "input": truncate_json(stored),
                "input_chars": chars_of(input),
            }),
        )
    }

    pub fn result(
        &mut self,
        origin: Origin,
        ok: Option<bool>,
        stored: &Value,
        output: &Value,
    ) -> DomainResult<()> {
        let mut payload = json!({
            "output": truncate_json(stored),
            "output_chars": chars_of(output),
        });
        if let Some(ok) = ok {
            payload["ok"] = ok.into();
        }
        self.push(
            origin,
            SessionEventKind::ToolResult,
            SessionActor::Tool,
            payload,
        )
    }

    pub fn file(&mut self, origin: Origin, change: Value) -> DomainResult<()> {
        self.push(
            origin,
            SessionEventKind::FileChange,
            SessionActor::Tool,
            change,
        )
    }

    pub fn written(&mut self, path: &str, content: &str) -> Value {
        if content.len() > MAX_BLOB {
            return json!({"path": path, "op": "write", "truncated": true, "size": content.len()});
        }
        let id = digest(content.as_bytes());
        let change = json!({"path": path, "op": "write", "after_blob": id, "size": content.len()});
        self.blobs.push(ParsedBlob {
            id,
            bytes: content.as_bytes().to_vec(),
        });
        change
    }

    pub fn finish(self, source: Source, raw: Vec<u8>) -> ParsedSession {
        let mut meta = BTreeMap::from([("imported".to_string(), "true".to_string())]);
        if !source.version.is_empty() {
            meta.insert(source.version_key.to_string(), source.version);
        }
        if !self.tools.is_empty() {
            let tools: Vec<String> = self.tools.into_iter().collect();
            meta.insert("tools".to_string(), tools.join(","));
        }
        ParsedSession {
            title: if self.title.is_empty() {
                source.session_id.clone()
            } else {
                self.title
            },
            source_session_id: source.session_id,
            agent: source.agent,
            cwd: source.cwd,
            git_branch: source.git_branch,
            git_base: source.git_base,
            model: source.model,
            started_at: source.started_at.unwrap_or_else(Utc::now),
            ended_at: source.ended_at,
            events: self.events,
            blobs: self.blobs,
            meta,
            raw,
        }
    }
}

pub fn hash_line(line: &str) -> String {
    digest(line.as_bytes())
}

pub fn patch(text: &str) -> String {
    truncate(text, MAX_PATCH)
}

pub(crate) fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

fn truncate_json(value: &Value) -> String {
    let text = value.to_string();
    let chars = text.chars().count();
    if chars > MAX_JSON {
        json!({"truncated": true, "chars": chars}).to_string()
    } else {
        text
    }
}

fn chars_of(value: &Value) -> usize {
    value.to_string().chars().count()
}

fn first_line(text: &str) -> String {
    truncate(text.lines().next().unwrap_or_default().trim(), 200)
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}
