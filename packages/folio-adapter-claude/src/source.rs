use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use folio_application::capture::{
    CaptureSource, ParseOptions, ParsedBlob, ParsedSession, SessionRef,
    command_mentions_secret_path, first_line, hash_line, new_blob, truncate, truncate_json,
};
use folio_domain::{
    DomainError, DomainResult, SessionActor, SessionEvent, SessionEventKind, SessionStatus,
};
use serde_json::Value;
use walkdir::WalkDir;

#[derive(Clone, Copy, Debug, Default)]
pub struct ClaudeSource;

impl CaptureSource for ClaudeSource {
    fn name(&self) -> &'static str {
        AGENT
    }

    fn default_roots(&self) -> DomainResult<Vec<PathBuf>> {
        let home = std::env::var("HOME")
            .map_err(|_| DomainError::Storage("HOME is not set".to_string()))?;
        Ok(vec![PathBuf::from(home).join(".claude").join("projects")])
    }

    fn discover(&self, roots: &[PathBuf]) -> DomainResult<Vec<SessionRef>> {
        let mut sessions = Vec::new();
        for root in roots.iter().filter(|root| root.exists()) {
            if root.is_file() {
                let stem = root
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .ok_or_else(|| DomainError::Storage("invalid transcript path".to_string()))?;
                sessions.push(SessionRef {
                    path: root.clone(),
                    source_session_id: stem.to_string(),
                });
                continue;
            }
            for entry in WalkDir::new(root)
                .max_depth(3)
                .into_iter()
                .filter_map(Result::ok)
            {
                let transcript =
                    entry.path().extension().and_then(|value| value.to_str()) == Some("jsonl");
                if !entry.file_type().is_file() || !transcript {
                    continue;
                }
                let Some(stem) = entry.path().file_stem().and_then(|value| value.to_str()) else {
                    continue;
                };
                sessions.push(SessionRef {
                    path: entry.path().to_path_buf(),
                    source_session_id: stem.to_string(),
                });
            }
        }
        sessions.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(sessions)
    }

    fn parse(&self, session: &SessionRef, options: ParseOptions) -> DomainResult<ParsedSession> {
        parse_file(&session.path, &session.source_session_id, options)
    }
}

const AGENT: &str = "claude-code";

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
    finished: bool,
    start_emitted: bool,
    secret_calls: HashSet<String>,
    secret_tasks: HashSet<String>,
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
            finished: false,
            start_emitted: false,
            secret_calls: HashSet::new(),
            secret_tasks: HashSet::new(),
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

    fn redacts(&self, block: &Value) -> bool {
        block
            .get("tool_use_id")
            .and_then(Value::as_str)
            .is_some_and(|id| self.secret_calls.contains(id))
    }

    fn reads_secret_task(&self, input: &Value) -> bool {
        let input = input.to_string();
        self.secret_tasks.iter().any(|id| input.contains(id))
    }

    fn close_turn(
        &mut self,
        at: DateTime<Utc>,
        source_key: String,
        raw_hash: &str,
        status: &str,
    ) -> DomainResult<()> {
        if self.turn_open {
            self.event(
                SessionEventKind::TurnEnd,
                SessionActor::Agent,
                at,
                serde_json::json!({"status": status}),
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
        if !sidechain && matches!(line_type, "user" | "assistant") {
            builder.finished = message
                .and_then(|message| message.get("stop_reason"))
                .and_then(Value::as_str)
                == Some("end_turn");
        }
        let content = message.and_then(|message| message.get("content")).cloned();
        let mut block_index = 0u32;
        if let Some(Value::Array(blocks)) = content.clone() {
            let has_tool_result = value.get("toolUseResult").is_some();
            for block in blocks {
                if builder.redacts(&block) {
                    let task = block.get("content").and_then(background_task);
                    builder.secret_tasks.extend(task);
                }
                let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
                let block_key = format!("{uuid}#{block_index}");
                match kind {
                    "text" => {
                        let text = block.get("text").and_then(Value::as_str).unwrap_or("");
                        if line_type == "user" && !text.trim().is_empty() {
                            builder.close_turn(
                                at,
                                format!("{uuid}#turn-end"),
                                &raw_hash,
                                "ended",
                            )?;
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
                        let secret = ["file_path", "notebook_path", "path", "glob"]
                            .iter()
                            .filter_map(|key| input.get(key).and_then(Value::as_str))
                            .find(|path| options.is_private(&builder.cwd, path));
                        let command = input
                            .get("command")
                            .and_then(Value::as_str)
                            .is_some_and(command_mentions_secret_path)
                            || builder.reads_secret_task(&input);
                        if (secret.is_some() || command)
                            && let Some(id) = block.get("id").and_then(Value::as_str)
                        {
                            builder.secret_calls.insert(id.to_string());
                        }
                        let stored = match secret {
                            Some(path) => {
                                serde_json::json!({"file_path": path, "redacted": true})
                            }
                            None if command => serde_json::json!({"redacted": true}),
                            None => input.clone(),
                        };
                        builder.event(
                            SessionEventKind::ToolCall,
                            SessionActor::Tool,
                            at,
                            serde_json::json!({
                                "name": name,
                                "input": truncate_json(&stored),
                                "input_chars": input.to_string().chars().count(),
                            }),
                            block_key.clone(),
                            block_index,
                            parent_uuid.clone(),
                            sidechain,
                            line_type,
                            &raw_hash,
                        )?;
                        if let Some((change, blob)) = file_change(name, &input, secret.is_some()) {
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
                    "tool_result" if !has_tool_result && !builder.redacts(&block) => {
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
                builder.close_turn(at, format!("{uuid}#turn-end"), &raw_hash, "ended")?;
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
        let redacted = content
            .as_ref()
            .and_then(Value::as_array)
            .is_some_and(|blocks| blocks.iter().any(|block| builder.redacts(block)));
        if let Some(result) = value.get("toolUseResult") {
            let result = if redacted {
                builder.secret_tasks.extend(background_task(result));
                serde_json::json!({"redacted": true})
            } else {
                result.clone()
            };
            builder.event(
                SessionEventKind::ToolResult,
                SessionActor::Tool,
                at,
                serde_json::json!({
                    "ok": true,
                    "output": truncate_json(&result),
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
    let status = if builder.finished { "ended" } else { "open" };
    builder.close_turn(at, "derived#turn-end".to_string(), "derived", status)?;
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
        agent: AGENT,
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

fn file_change(name: &str, input: &Value, private: bool) -> Option<(Value, Option<ParsedBlob>)> {
    let path = input.get("file_path").and_then(Value::as_str)?;
    if private {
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
                let blob = new_blob(content.as_bytes(), "text/plain");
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

fn background_task(result: &Value) -> Option<String> {
    let id = match result.get("backgroundTaskId").and_then(Value::as_str) {
        Some(id) => id.to_string(),
        None => result
            .to_string()
            .split_once("running in background with ID: ")?
            .1
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || "-_".contains(*character))
            .collect(),
    };
    (!id.is_empty()).then_some(id)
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

fn io_error(error: std::io::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}
