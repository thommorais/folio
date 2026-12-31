use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use folio_application::capture::{
    CaptureSource, MAX_TEXT, ParseOptions, ParsedBlob, ParsedSession, SessionRef,
    command_mentions_secret_path, first_line, hash_line, mentions_secret_path, new_blob, truncate,
    truncate_json,
};
use folio_domain::{
    DomainError, DomainResult, SessionActor, SessionEvent, SessionEventKind, SessionStatus,
};
use serde_json::{Value, json};
use walkdir::WalkDir;

const AGENT: &str = "codex";
const MAX_BLOB: usize = 2 * 1024 * 1024;
const MAX_PATCH: usize = 16_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct CodexSource;

impl CaptureSource for CodexSource {
    fn name(&self) -> &'static str {
        AGENT
    }

    fn default_roots(&self) -> DomainResult<Vec<PathBuf>> {
        let home = std::env::var("HOME")
            .map_err(|_| DomainError::Storage("HOME is not set".to_string()))?;
        Ok(vec![PathBuf::from(home).join(".codex").join("sessions")])
    }

    fn discover(&self, roots: &[PathBuf]) -> DomainResult<Vec<SessionRef>> {
        let mut sessions = Vec::new();
        for root in roots.iter().filter(|root| root.exists()) {
            if root.is_file() {
                sessions.extend(session_of(root)?);
                continue;
            }
            for entry in WalkDir::new(root)
                .max_depth(4)
                .into_iter()
                .filter_map(Result::ok)
            {
                let transcript =
                    entry.path().extension().and_then(|value| value.to_str()) == Some("jsonl");
                if entry.file_type().is_file() && transcript {
                    sessions.extend(session_of(entry.path())?);
                }
            }
        }
        sessions.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(sessions)
    }

    fn parse(&self, session: &SessionRef, options: ParseOptions) -> DomainResult<ParsedSession> {
        let raw = fs::read(&session.path).map_err(io_error)?;
        let mut builder = Builder::default();
        for (index, line) in String::from_utf8_lossy(&raw).lines().enumerate() {
            let Ok(value) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            builder.read(index, line, &value, options)?;
        }
        builder.finish(session, raw)
    }
}

fn session_of(path: &Path) -> DomainResult<Option<SessionRef>> {
    let mut first = String::new();
    BufReader::new(fs::File::open(path).map_err(io_error)?)
        .read_line(&mut first)
        .map_err(io_error)?;
    let value: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
    if value["type"] != "session_meta" || value["payload"]["thread_source"] == "guardian_review" {
        return Ok(None);
    }
    Ok(value["payload"]["id"].as_str().map(|id| SessionRef {
        path: path.to_path_buf(),
        source_session_id: id.to_string(),
    }))
}

#[derive(Default)]
struct Builder {
    events: Vec<SessionEvent>,
    blobs: Vec<ParsedBlob>,
    started_at: Option<DateTime<Utc>>,
    ended_at: Option<DateTime<Utc>>,
    cwd: String,
    branch: String,
    base: String,
    model: String,
    version: String,
    title: String,
    tools: HashSet<String>,
    secret_calls: HashSet<String>,
    secret_cells: HashSet<String>,
    secret_processes: HashSet<String>,
    in_task: bool,
    sidechain: bool,
    turn_open: bool,
    key: String,
    hash: String,
}

impl Builder {
    fn event(
        &mut self,
        kind: SessionEventKind,
        actor: SessionActor,
        payload: Value,
    ) -> DomainResult<()> {
        let seq = self.events.len() as u32 + 1;
        self.events.push(SessionEvent::create(
            seq,
            kind,
            actor,
            self.ended_at.unwrap_or_else(Utc::now),
            payload.to_string(),
            format!("{}#{seq}", self.key),
            0,
            None,
            self.sidechain,
            AGENT,
            self.hash.clone(),
        )?);
        Ok(())
    }

    fn close_turn(&mut self, status: &str) -> DomainResult<()> {
        if self.turn_open {
            self.turn_open = false;
            self.event(
                SessionEventKind::TurnEnd,
                SessionActor::Agent,
                json!({"status": status}),
            )?;
        }
        Ok(())
    }

    fn read(
        &mut self,
        index: usize,
        line: &str,
        value: &Value,
        options: ParseOptions,
    ) -> DomainResult<()> {
        if let Some(at) = value["timestamp"]
            .as_str()
            .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
        {
            let at = at.with_timezone(&Utc);
            self.started_at.get_or_insert(at);
            self.ended_at = Some(at);
        }
        self.key = format!("line-{index}");
        self.hash = hash_line(line);
        let payload = &value["payload"];
        match value["type"].as_str().unwrap_or_default() {
            "session_meta" => self.meta(payload),
            "turn_context" => {
                if let Some(model) = payload["model"].as_str() {
                    self.model = model.to_string();
                }
                Ok(())
            }
            "response_item" => self.item(payload, options),
            "event_msg" => self.notice(payload, options),
            _ => Ok(()),
        }
    }

    fn meta(&mut self, payload: &Value) -> DomainResult<()> {
        if !self.events.is_empty() {
            return Ok(());
        }
        self.cwd = text(&payload["cwd"]);
        self.branch = text(&payload["git"]["branch"]);
        self.base = text(&payload["git"]["commit_hash"]);
        self.version = text(&payload["cli_version"]);
        self.sidechain = payload["thread_source"] == "subagent";
        self.event(
            SessionEventKind::SessionStart,
            SessionActor::System,
            json!({
                "agent": AGENT,
                "cwd": self.cwd,
                "branch": self.branch,
                "head": self.base,
                "version": self.version,
            }),
        )
    }

    fn item(&mut self, payload: &Value, options: ParseOptions) -> DomainResult<()> {
        match payload["type"].as_str().unwrap_or_default() {
            "message" => self.message(payload),
            "reasoning" if options.with_thinking => {
                let summary = joined(&payload["summary"]);
                if summary.is_empty() {
                    return Ok(());
                }
                self.event(
                    SessionEventKind::Thinking,
                    SessionActor::Agent,
                    json!({"text": truncate(&summary, MAX_TEXT)}),
                )
            }
            "custom_tool_call" => self.call(payload, &payload["input"], options),
            "function_call" => self.call(payload, &payload["arguments"], options),
            "custom_tool_call_output" | "function_call_output" => {
                let output = &payload["output"];
                let stored = if self.secret_calls.contains(&text(&payload["call_id"])) {
                    self.secret_cells.extend(yielded_cells(output));
                    self.secret_processes.extend(process_ids(output));
                    json!({"redacted": true})
                } else {
                    output.clone()
                };
                self.event(
                    SessionEventKind::ToolResult,
                    SessionActor::Tool,
                    json!({
                        "output": truncate_json(&stored),
                        "output_chars": output.to_string().chars().count(),
                    }),
                )
            }
            _ => Ok(()),
        }
    }

    fn message(&mut self, payload: &Value) -> DomainResult<()> {
        let body = joined(&payload["content"]);
        let body = body.trim();
        let (role, actor) = match payload["role"].as_str() {
            Some("assistant") => ("assistant", SessionActor::Agent),
            Some("user") if typed_by_user(payload, body) => ("user", SessionActor::User),
            _ => return Ok(()),
        };
        if body.is_empty() {
            return Ok(());
        }
        if role == "user" && !(self.in_task && self.turn_open) {
            self.close_turn("ended")?;
            self.event(
                SessionEventKind::TurnStart,
                SessionActor::User,
                json!({"prompt": truncate(body, MAX_TEXT), "prompt_chars": body.chars().count()}),
            )?;
            self.turn_open = true;
            if self.title.is_empty() {
                self.title = first_line(body);
            }
        }
        self.event(
            SessionEventKind::Message,
            actor,
            json!({"role": role, "text": truncate(body, MAX_TEXT)}),
        )
    }

    fn call(&mut self, payload: &Value, input: &Value, options: ParseOptions) -> DomainResult<()> {
        let name = text(&payload["name"]);
        let arguments = serde_json::from_str::<Value>(&text(input)).unwrap_or(Value::Null);
        let waited = self.secret_cells.contains(&text(&arguments["cell_id"]));
        let secret = waited
            || self.continues_secret_process(&arguments, &text(input))
            || runs_on_secret_file(&arguments)
            || mentions_secret_path(&text(input))
            || patched_paths(&text(input))
                .iter()
                .any(|path| options.is_private(&self.cwd, path));
        if secret {
            self.secret_calls.insert(text(&payload["call_id"]));
        }
        let stored = if secret {
            json!({"redacted": true})
        } else {
            input.clone()
        };
        self.tools.insert(name.clone());
        self.event(
            SessionEventKind::ToolCall,
            SessionActor::Tool,
            json!({
                "name": name,
                "input": truncate_json(&stored),
                "input_chars": input.to_string().chars().count(),
            }),
        )
    }

    fn continues_secret_process(&self, arguments: &Value, input: &str) -> bool {
        let continues = !arguments["session_id"].is_null() || input.contains("write_stdin");
        continues
            && input
                .split(|character: char| !character.is_ascii_alphanumeric())
                .any(|word| self.secret_processes.contains(word))
    }

    fn notice(&mut self, payload: &Value, options: ParseOptions) -> DomainResult<()> {
        match payload["type"].as_str().unwrap_or_default() {
            "task_started" => {
                self.in_task = true;
                Ok(())
            }
            "task_complete" | "turn_aborted" => {
                self.in_task = false;
                self.close_turn("ended")
            }
            "item_completed" if payload["item"]["type"] == "FileChange" => {
                let Some(changes) = payload["item"]["changes"].as_object() else {
                    return Ok(());
                };
                for (path, change) in changes {
                    let stored = self.file_change(path, change, options);
                    self.event(SessionEventKind::FileChange, SessionActor::Tool, stored)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn file_change(&mut self, path: &str, change: &Value, options: ParseOptions) -> Value {
        let op = match change["type"].as_str() {
            Some("add") => "write",
            Some("delete") => "delete",
            _ => "edit",
        };
        let moved = change["move_path"].as_str();
        if options.is_private(&self.cwd, path)
            || moved.is_some_and(|path| options.is_private(&self.cwd, path))
        {
            return json!({"path": path, "to": moved, "op": op, "redacted": true});
        }
        if let Some(diff) = change["unified_diff"].as_str() {
            return json!({"path": path, "to": moved, "op": op, "patch": truncate(diff, MAX_PATCH)});
        }
        let Some(content) = change["content"].as_str().filter(|_| op == "write") else {
            return json!({"path": path, "op": op});
        };
        if content.len() > MAX_BLOB {
            return json!({"path": path, "op": op, "truncated": true, "size": content.len()});
        }
        let blob = new_blob(content.as_bytes(), "text/plain");
        let stored = json!({"path": path, "op": op, "after_blob": blob.id, "size": content.len()});
        self.blobs.push(blob);
        stored
    }

    fn finish(mut self, session: &SessionRef, raw: Vec<u8>) -> DomainResult<ParsedSession> {
        self.close_turn("open")?;
        let mut meta = BTreeMap::new();
        meta.insert("imported".to_string(), "true".to_string());
        if !self.version.is_empty() {
            meta.insert("codex_version".to_string(), self.version);
        }
        if !self.tools.is_empty() {
            let mut tools = self.tools.into_iter().collect::<Vec<_>>();
            tools.sort();
            meta.insert("tools".to_string(), tools.join(","));
        }
        Ok(ParsedSession {
            source_session_id: session.source_session_id.clone(),
            agent: AGENT,
            title: if self.title.is_empty() {
                session.source_session_id.clone()
            } else {
                self.title
            },
            cwd: self.cwd,
            git_branch: self.branch,
            git_base: self.base,
            model: self.model,
            started_at: self.started_at.unwrap_or_else(Utc::now),
            ended_at: self.ended_at,
            status: SessionStatus::Ended,
            events: self.events,
            blobs: self.blobs,
            meta,
            raw,
        })
    }
}

fn typed_by_user(payload: &Value, body: &str) -> bool {
    match payload["internal_chat_message_metadata_passthrough"]["content_item_metadata"][0]
        ["provenance"]["type"]
        .as_str()
    {
        Some(provenance) => provenance == "user",
        None => !body.starts_with('<') && !body.starts_with("# AGENTS.md"),
    }
}

fn runs_on_secret_file(arguments: &Value) -> bool {
    ["cmd", "command"].iter().any(|key| match &arguments[key] {
        Value::String(command) => command_mentions_secret_path(command),
        Value::Array(words) => words
            .iter()
            .filter_map(Value::as_str)
            .any(command_mentions_secret_path),
        _ => false,
    })
}

fn yielded_cells(output: &Value) -> Vec<String> {
    output
        .to_string()
        .split("Script running with cell ID ")
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|character| character.is_ascii_alphanumeric() || *character == ':')
                .collect()
        })
        .collect()
}

fn process_ids(output: &Value) -> Vec<String> {
    output
        .to_string()
        .split("session")
        .skip(1)
        .filter_map(|rest| {
            let rest =
                rest.trim_start_matches(|character: char| "_ iIdD\"'\\:".contains(character));
            let id: String = rest.chars().take_while(char::is_ascii_digit).collect();
            (!id.is_empty()).then_some(id)
        })
        .collect()
}

fn patched_paths(input: &str) -> Vec<String> {
    let input = input.replace("\\n", "\n");
    input
        .lines()
        .filter_map(|line| {
            let header = &line[line.find("*** ")?..];
            ["Add File: ", "Update File: ", "Delete File: ", "Move to: "]
                .iter()
                .find_map(|kind| header.strip_prefix("*** ")?.strip_prefix(kind))
        })
        .map(|path| {
            path.trim_end_matches(|character: char| {
                character.is_whitespace() || "\"'`\\);".contains(character)
            })
            .to_string()
        })
        .collect()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn joined(parts: &Value) -> String {
    parts
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|part| part["text"].as_str())
        .filter(|text| !text.starts_with("<image") && !text.starts_with("</image>"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn io_error(error: std::io::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}
