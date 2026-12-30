use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use folio_domain::{
    DomainError, DomainResult, SessionActor, SessionEvent, SessionEventKind, SessionStatus,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

#[derive(Clone, Debug)]
pub struct ClaudeSessionRef {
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

#[derive(Clone, Debug)]
pub struct ClaudeSource {
    root: PathBuf,
}

impl ClaudeSource {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn default_root() -> DomainResult<PathBuf> {
        let home = std::env::var("HOME")
            .map_err(|_| DomainError::Storage("HOME is not set".to_string()))?;
        Ok(PathBuf::from(home).join(".claude").join("projects"))
    }

    pub fn discover(&self) -> DomainResult<Vec<ClaudeSessionRef>> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let mut sessions = Vec::new();
        for entry in WalkDir::new(&self.root)
            .min_depth(1)
            .max_depth(3)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.file_type().is_file() {
                continue;
            }
            if entry.path().extension().and_then(|value| value.to_str()) != Some("jsonl") {
                continue;
            }
            let Some(stem) = entry.path().file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            sessions.push(ClaudeSessionRef {
                path: entry.path().to_path_buf(),
                source_session_id: stem.to_string(),
            });
        }
        sessions.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(sessions)
    }

    pub fn parse(
        &self,
        session: &ClaudeSessionRef,
        options: ParseOptions,
    ) -> DomainResult<ParsedSession> {
        parse_file(&session.path, &session.source_session_id, options)
    }
}

struct Builder {
    events: Vec<SessionEvent>,
    seq: u32,
    started_at: Option<DateTime<Utc>>,
    ended_at: Option<DateTime<Utc>>,
    cwd: String,
    branch: String,
    model: String,
    version: String,
    title: String,
    tools: HashSet<String>,
    turn_open: bool,
    start_emitted: bool,
    current_at: Option<DateTime<Utc>>,
    blobs: Vec<ParsedBlob>,
}

impl Builder {
    fn new() -> Self {
        Self {
            events: Vec::new(),
            seq: 0,
            started_at: None,
            ended_at: None,
            cwd: String::new(),
            branch: String::new(),
            model: String::new(),
            version: String::new(),
            title: String::new(),
            tools: HashSet::new(),
            turn_open: false,
            start_emitted: false,
            current_at: None,
            blobs: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn event(
        &mut self,
        kind: SessionEventKind,
        actor: SessionActor,
        at: DateTime<Utc>,
        payload: Value,
        source_key: String,
        block_index: u32,
        parent_uuid: Option<String>,
        sidechain: bool,
        source_type: &str,
        raw_hash: &str,
    ) -> DomainResult<()> {
        self.seq += 1;
        self.events.push(SessionEvent::create(
            self.seq,
            kind,
            actor,
            at,
            payload.to_string(),
            source_key,
            block_index,
            parent_uuid,
            sidechain,
            source_type,
            raw_hash,
        )?);
        Ok(())
    }

    fn close_turn(
        &mut self,
        at: DateTime<Utc>,
        source_key: String,
        raw_hash: &str,
    ) -> DomainResult<()> {
        if self.turn_open {
            self.event(
                SessionEventKind::TurnEnd,
                SessionActor::Agent,
                at,
                serde_json::json!({"status": "ended"}),
                source_key,
                0,
                None,
                false,
                "derived",
                raw_hash,
            )?;
            self.turn_open = false;
        }
        Ok(())
    }

    fn ensure_start(
        &mut self,
        at: DateTime<Utc>,
        source_key: String,
        raw_hash: &str,
    ) -> DomainResult<()> {
        if self.start_emitted {
            return Ok(());
        }
        self.start_emitted = true;
        self.event(
            SessionEventKind::SessionStart,
            SessionActor::System,
            at,
            serde_json::json!({
                "agent": "claude-code",
                "cwd": self.cwd,
                "branch": self.branch,
                "head": "",
                "version": self.version,
            }),
            source_key,
            0,
            None,
            false,
            "derived",
            raw_hash,
        )
    }
}

fn parse_file(
    path: &Path,
    source_session_id: &str,
    options: ParseOptions,
) -> DomainResult<ParsedSession> {
    let raw = fs::read(path).map_err(io_error)?;
    let text = String::from_utf8_lossy(&raw);
    let mut builder = Builder::new();
    for (line_index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let raw_hash = hash_line(line);
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let line_type = value.get("type").and_then(Value::as_str).unwrap_or("");
        if is_ignored_type(line_type) {
            continue;
        }
        if value
            .get("isMeta")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let at = parse_time(value.get("timestamp").and_then(Value::as_str))
            .or(builder.current_at)
            .unwrap_or_else(Utc::now);
        builder.current_at = Some(at);
        builder.started_at = Some(builder.started_at.map_or(at, |start| start.min(at)));
        builder.ended_at = Some(builder.ended_at.map_or(at, |end| end.max(at)));
        if builder.cwd.is_empty()
            && let Some(cwd) = value.get("cwd").and_then(Value::as_str)
        {
            builder.cwd = cwd.to_string();
        }
        if builder.branch.is_empty()
            && let Some(branch) = value.get("gitBranch").and_then(Value::as_str)
        {
            builder.branch = branch.to_string();
        }
        if builder.version.is_empty()
            && let Some(version) = value.get("version").and_then(Value::as_str)
        {
            builder.version = version.to_string();
        }
        if line_type == "ai-title" {
            if let Some(title) = value.get("aiTitle").and_then(Value::as_str) {
                builder.title = title.to_string();
            }
            continue;
        }
        if line_type == "attachment" || line_type == "session-owner" {
            continue;
        }
        let uuid = value
            .get("uuid")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("line-{line_index}"));
        let parent_uuid = value
            .get("parentUuid")
            .and_then(Value::as_str)
            .map(str::to_string);
        let sidechain = value
            .get("isSidechain")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let source_key = format!("{uuid}#line");
        builder.ensure_start(at, source_key.clone(), &raw_hash)?;

        let message = value.get("message");
        let role = message
            .and_then(|message| message.get("role"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if role == "assistant"
            && let Some(model) = message
                .and_then(|message| message.get("model"))
                .and_then(Value::as_str)
            && model != "<synthetic>"
        {
            builder.model = model.to_string();
        }
        let content = message.and_then(|message| message.get("content")).cloned();
        let mut block_index = 0u32;
        if let Some(Value::Array(blocks)) = content.clone() {
            let has_tool_result = value.get("toolUseResult").is_some();
            for block in blocks {
                let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
                let block_key = format!("{uuid}#{block_index}");
                match kind {
                    "text" => {
                        let text = block.get("text").and_then(Value::as_str).unwrap_or("");
                        if line_type == "user" && !text.trim().is_empty() {
                            builder.close_turn(at, format!("{uuid}#turn-end"), &raw_hash)?;
                            builder.event(
                                SessionEventKind::TurnStart,
                                SessionActor::User,
                                at,
                                serde_json::json!({
                                    "prompt": truncate(text, 20_000),
                                    "prompt_chars": text.chars().count(),
                                }),
                                format!("{uuid}#turn-start"),
                                0,
                                parent_uuid.clone(),
                                sidechain,
                                line_type,
                                &raw_hash,
                            )?;
                            builder.turn_open = true;
                            if builder.title.is_empty() {
                                builder.title = first_line(text);
                            }
                        }
                        let actor = if line_type == "user" {
                            SessionActor::User
                        } else {
                            SessionActor::Agent
                        };
                        builder.event(
                            SessionEventKind::Message,
                            actor,
                            at,
                            serde_json::json!({
                                "role": if line_type == "user" { "user" } else { "assistant" },
                                "text": truncate(text, 20_000),
                            }),
                            block_key,
                            block_index,
                            parent_uuid.clone(),
                            sidechain,
                            line_type,
                            &raw_hash,
                        )?;
                    }
                    "thinking" if options.with_thinking => {
                        let text = block.get("thinking").and_then(Value::as_str).unwrap_or("");
                        builder.event(
                            SessionEventKind::Thinking,
                            SessionActor::Agent,
                            at,
                            serde_json::json!({"text": truncate(text, 20_000)}),
                            block_key,
                            block_index,
                            parent_uuid.clone(),
                            sidechain,
                            line_type,
                            &raw_hash,
                        )?;
                    }
                    "tool_use" => {
                        let name = block.get("name").and_then(Value::as_str).unwrap_or("");
                        let input = block.get("input").cloned().unwrap_or(Value::Null);
                        builder.tools.insert(name.to_string());
                        builder.event(
                            SessionEventKind::ToolCall,
                            SessionActor::Tool,
                            at,
                            serde_json::json!({
                                "name": name,
                                "input": truncate_json(&input),
                                "input_chars": input.to_string().chars().count(),
                            }),
                            block_key.clone(),
                            block_index,
                            parent_uuid.clone(),
                            sidechain,
                            line_type,
                            &raw_hash,
                        )?;
                        if let Some((change, blob)) = file_change(name, &input) {
                            if let Some(blob) = blob {
                                builder.blobs.push(blob);
                            }
                            builder.event(
                                SessionEventKind::FileChange,
                                SessionActor::Tool,
                                at,
                                change,
                                format!("{block_key}#file"),
                                block_index,
                                parent_uuid.clone(),
                                sidechain,
                                line_type,
                                &raw_hash,
                            )?;
                        }
                    }
                    "tool_result" if !has_tool_result => {
                        let output = block.get("content").cloned().unwrap_or(Value::Null);
                        builder.event(
                            SessionEventKind::ToolResult,
                            SessionActor::Tool,
                            at,
                            serde_json::json!({
                                "ok": !block.get("is_error").and_then(Value::as_bool).unwrap_or(false),
                                "output": truncate_json(&output),
                                "output_chars": output.to_string().chars().count(),
                            }),
                            block_key,
                            block_index,
                            parent_uuid.clone(),
                            sidechain,
                            line_type,
                            &raw_hash,
                        )?;
                    }
                    "image" => {
                        builder.event(
                            SessionEventKind::Message,
                            SessionActor::User,
                            at,
                            serde_json::json!({"role": "user", "image": true}),
                            block_key,
                            block_index,
                            parent_uuid.clone(),
                            sidechain,
                            line_type,
                            &raw_hash,
                        )?;
                    }
                    _ => {}
                }
                block_index += 1;
            }
        }
        if let Some(Value::String(text)) = content.clone()
            && !text.trim().is_empty()
        {
            if line_type == "user" {
                builder.close_turn(at, format!("{uuid}#turn-end"), &raw_hash)?;
                builder.event(
                    SessionEventKind::TurnStart,
                    SessionActor::User,
                    at,
                    serde_json::json!({
                        "prompt": truncate(&text, 20_000),
                        "prompt_chars": text.chars().count(),
                    }),
                    format!("{uuid}#turn-start"),
                    0,
                    parent_uuid.clone(),
                    sidechain,
                    line_type,
                    &raw_hash,
                )?;
                builder.turn_open = true;
                if builder.title.is_empty() {
                    builder.title = first_line(&text);
                }
            }
            builder.event(
                SessionEventKind::Message,
                if line_type == "user" {
                    SessionActor::User
                } else {
                    SessionActor::Agent
                },
                at,
                serde_json::json!({
                    "role": if line_type == "user" { "user" } else { "assistant" },
                    "text": truncate(&text, 20_000),
                }),
                format!("{uuid}#0"),
                0,
                parent_uuid.clone(),
                sidechain,
                line_type,
                &raw_hash,
            )?;
        }
        if let Some(result) = value.get("toolUseResult") {
            builder.event(
                SessionEventKind::ToolResult,
                SessionActor::Tool,
                at,
                serde_json::json!({
                    "ok": true,
                    "output": truncate_json(result),
                    "output_chars": result.to_string().chars().count(),
                }),
                source_key.clone(),
                0,
                parent_uuid.clone(),
                sidechain,
                line_type,
                &raw_hash,
            )?;
        }
        if line_type == "system" {
            let text = content
                .as_ref()
                .and_then(|content| content.as_str())
                .unwrap_or("");
            if !text.is_empty() {
                builder.event(
                    SessionEventKind::System,
                    SessionActor::System,
                    at,
                    serde_json::json!({"text": truncate(text, 2048)}),
                    source_key,
                    0,
                    parent_uuid.clone(),
                    sidechain,
                    line_type,
                    &raw_hash,
                )?;
            }
        }
    }
    let ended_at = builder.ended_at;
    let at = ended_at.unwrap_or_else(Utc::now);
    builder.close_turn(at, "derived#turn-end".to_string(), "derived")?;
    builder.ensure_start(at, "derived#start".to_string(), "derived")?;
    if builder.title.is_empty() {
        builder.title = source_session_id.to_string();
    }
    let mut meta = BTreeMap::new();
    if !builder.version.is_empty() {
        meta.insert("claude_version".to_string(), builder.version);
    }
    meta.insert("imported".to_string(), "true".to_string());
    if !builder.tools.is_empty() {
        let mut tools = builder.tools.into_iter().collect::<Vec<_>>();
        tools.sort();
        meta.insert("tools".to_string(), tools.join(","));
    }
    let started_at = builder.started_at.unwrap_or_else(Utc::now);
    Ok(ParsedSession {
        source_session_id: source_session_id.to_string(),
        agent: "claude-code",
        title: builder.title,
        cwd: builder.cwd,
        git_branch: builder.branch,
        git_base: String::new(),
        model: builder.model,
        started_at,
        ended_at,
        status: SessionStatus::Ended,
        events: builder.events,
        blobs: builder.blobs,
        meta,
        raw,
    })
}

fn file_change(name: &str, input: &Value) -> Option<(Value, Option<ParsedBlob>)> {
    let path = input.get("file_path").and_then(Value::as_str)?;
    if is_secret_path(path) {
        return Some((
            serde_json::json!({
                "path": path,
                "op": "write",
                "redacted": true,
            }),
            None,
        ));
    }
    match name {
        "Write" => {
            let content = input.get("content").and_then(Value::as_str).unwrap_or("");
            if content.len() > 2 * 1024 * 1024 {
                Some((
                    serde_json::json!({
                        "path": path,
                        "op": "write",
                        "truncated": true,
                        "size": content.len(),
                    }),
                    None,
                ))
            } else {
                let blob = ParsedBlob::new(content.as_bytes(), "text/plain");
                Some((
                    serde_json::json!({
                        "path": path,
                        "op": "write",
                        "after_blob": blob.id,
                        "size": content.len(),
                    }),
                    Some(blob),
                ))
            }
        }
        "Edit" | "NotebookEdit" => Some((
            serde_json::json!({
                "path": path,
                "op": "edit",
                "patch": truncate(
                    &format!(
                        "{}\n---\n{}",
                        input.get("old_string").and_then(Value::as_str).unwrap_or(""),
                        input.get("new_string").and_then(Value::as_str).unwrap_or("")
                    ),
                    16_000,
                ),
            }),
            None,
        )),
        _ => None,
    }
}

impl ParsedBlob {
    fn new(bytes: &[u8], content_type: &str) -> Self {
        Self {
            id: format!("sha256:{}", hex::encode(Sha256::digest(bytes))),
            bytes: bytes.to_vec(),
            content_type: content_type.to_string(),
        }
    }
}

fn is_secret_path(path: &str) -> bool {
    let name = Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".pem")
        || name.ends_with(".key")
        || name.starts_with("id_rsa")
        || name == ".npmrc"
        || name == ".netrc"
}

fn is_ignored_type(kind: &str) -> bool {
    matches!(
        kind,
        "session-owner"
            | "queue-operation"
            | "attachment"
            | "atis-latch"
            | "cost-state"
            | "api-request"
            | "api-request-shape"
            | "api-request-blob"
            | "last-prompt"
            | "tools-used"
    )
}

fn parse_time(value: Option<&str>) -> Option<DateTime<Utc>> {
    value.and_then(|value| {
        DateTime::parse_from_rfc3339(value)
            .ok()
            .map(|date| date.with_timezone(&Utc))
    })
}

fn first_line(text: &str) -> String {
    truncate(text.lines().next().unwrap_or_default().trim(), 200)
}

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

fn truncate_json(value: &Value) -> String {
    let text = value.to_string();
    if text.chars().count() > 16_000 {
        serde_json::json!({
            "truncated": true,
            "chars": text.chars().count(),
        })
        .to_string()
    } else {
        text
    }
}

fn hash_line(line: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(line.as_bytes());
    format!("sha256:{}", hex::encode(hasher.finalize()))
}

fn io_error(error: std::io::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}
