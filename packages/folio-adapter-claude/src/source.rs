use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use folio_application::capture::{CaptureSource, ParseOptions, ParsedSession, SessionRef};
use folio_application::secrets::{Secrets, command_mentions_secret_path};
use folio_application::transcript::{DERIVED, Origin, Source, Transcript, hash_line, patch};
use folio_domain::{CLAUDE_CODE, DomainError, DomainResult, SessionActor, SessionEventKind};
use serde_json::{Value, json};
use walkdir::WalkDir;

#[derive(Clone, Copy, Debug, Default)]
pub struct ClaudeSource;

impl CaptureSource for ClaudeSource {
    fn name(&self) -> &'static str {
        CLAUDE_CODE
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
                    modified_at: modified_at(root),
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
                    modified_at: modified_at(entry.path()),
                });
            }
        }
        sessions.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(sessions)
    }

    fn parse(&self, session: &SessionRef, options: ParseOptions) -> DomainResult<ParsedSession> {
        let raw = fs::read(&session.path).map_err(io_error)?;
        let mut reader = Reader::new(&session.source_session_id);
        let text = String::from_utf8_lossy(&raw);
        reader.current_at = first_time(&text);
        for (index, line) in text.lines().enumerate() {
            if let Ok(value) = serde_json::from_str::<Value>(line) {
                reader.read(index, line, &value, options)?;
            }
        }
        reader.finish(raw)
    }
}

const PATH_KEYS: [&str; 4] = ["file_path", "notebook_path", "path", "glob"];

fn modified_at(path: &Path) -> Option<DateTime<Utc>> {
    Some(fs::metadata(path).ok()?.modified().ok()?.into())
}

struct Reader {
    source: Source,
    transcript: Transcript,
    secrets: Secrets,
    finished: bool,
    current_at: Option<DateTime<Utc>>,
}

impl Reader {
    fn new(session_id: &str) -> Self {
        Self {
            source: Source {
                agent: CLAUDE_CODE,
                session_id: session_id.to_string(),
                version_key: "claude_version",
                ..Source::default()
            },
            transcript: Transcript::default(),
            secrets: Secrets::default(),
            finished: false,
            current_at: None,
        }
    }

    fn read(
        &mut self,
        index: usize,
        line: &str,
        value: &Value,
        options: ParseOptions,
    ) -> DomainResult<()> {
        let kind = value["type"].as_str().unwrap_or_default();
        if is_ignored_type(kind) || value["isMeta"] == true {
            return Ok(());
        }
        let at = self.note_time(value);
        self.note_place(value);
        if kind == "ai-title" {
            if let Some(title) = value["aiTitle"].as_str() {
                self.transcript.name(title);
            }
            return Ok(());
        }
        let uuid = match value["uuid"].as_str() {
            Some(uuid) => uuid.to_string(),
            None => format!("line-{index}"),
        };
        let origin = Origin {
            at,
            key: format!("{uuid}#line"),
            block_index: 0,
            parent_uuid: value["parentUuid"].as_str().map(str::to_string),
            sidechain: value["isSidechain"] == true,
            source_type: kind.to_string(),
            raw_hash: hash_line(line),
        };
        self.transcript
            .start(derived(&origin, origin.key.clone()), &self.source)?;

        let message = &value["message"];
        if message["role"] == "assistant"
            && let Some(model) = message["model"].as_str()
            && model != "<synthetic>"
        {
            self.source.model = model.to_string();
        }
        if !origin.sidechain && matches!(kind, "user" | "assistant") {
            self.finished = message["stop_reason"] == "end_turn";
        }

        let result = value.get("toolUseResult");
        let mut redacted = false;
        for (index, block) in blocks_of(&message["content"]).iter().enumerate() {
            let secret = block["tool_use_id"]
                .as_str()
                .is_some_and(|id| self.secrets.holds(id));
            if secret {
                redacted = true;
                self.secrets.follow(background_task(&block["content"]));
            }
            let origin = Origin {
                key: format!("{uuid}#{index}"),
                block_index: index as u32,
                ..origin.clone()
            };
            self.block(&uuid, origin, block, options, result.is_some() || secret)?;
        }
        if let Some(result) = result {
            let stored = if redacted {
                self.secrets.follow(background_task(result));
                json!({"redacted": true})
            } else {
                result.clone()
            };
            self.transcript
                .result(origin.clone(), Some(true), &stored, &stored)?;
        }
        if kind == "system"
            && let Some(text) = message["content"].as_str().filter(|text| !text.is_empty())
        {
            self.transcript.system(origin, text)?;
        }
        Ok(())
    }

    fn note_time(&mut self, value: &Value) -> DateTime<Utc> {
        let at = parse_time(value["timestamp"].as_str())
            .or(self.current_at)
            .unwrap_or_else(Utc::now);
        self.current_at = Some(at);
        let source = &mut self.source;
        source.started_at = Some(source.started_at.map_or(at, |start| start.min(at)));
        source.ended_at = Some(source.ended_at.map_or(at, |end| end.max(at)));
        at
    }

    fn note_place(&mut self, value: &Value) {
        for (field, key) in [
            (&mut self.source.cwd, "cwd"),
            (&mut self.source.git_branch, "gitBranch"),
            (&mut self.source.version, "version"),
        ] {
            if field.is_empty()
                && let Some(found) = value[key].as_str()
            {
                *field = found.to_string();
            }
        }
    }

    fn block(
        &mut self,
        uuid: &str,
        origin: Origin,
        block: &Value,
        options: ParseOptions,
        result_stored_elsewhere: bool,
    ) -> DomainResult<()> {
        match block["type"].as_str().unwrap_or_default() {
            "text" => {
                let text = block["text"].as_str().unwrap_or_default();
                let actor = if origin.source_type == "user" {
                    SessionActor::User
                } else {
                    SessionActor::Agent
                };
                if actor == SessionActor::User && !text.trim().is_empty() {
                    self.transcript
                        .close_turn(derived(&origin, format!("{uuid}#turn-end")), "ended")?;
                    self.transcript.open_turn(
                        Origin {
                            key: format!("{uuid}#turn-start"),
                            block_index: 0,
                            ..origin.clone()
                        },
                        text,
                    )?;
                }
                self.transcript.message(origin, actor, text)
            }
            "thinking" if options.with_thinking => self
                .transcript
                .thinking(origin, block["thinking"].as_str().unwrap_or_default()),
            "tool_use" => self.call(origin, block, options),
            "tool_result" if !result_stored_elsewhere => {
                let output = &block["content"];
                let ok = block["is_error"] != true;
                self.transcript.result(origin, Some(ok), output, output)
            }
            "image" => self.transcript.push(
                origin,
                SessionEventKind::Message,
                SessionActor::User,
                json!({"role": "user", "image": true}),
            ),
            _ => Ok(()),
        }
    }

    fn call(&mut self, origin: Origin, block: &Value, options: ParseOptions) -> DomainResult<()> {
        let name = block["name"].as_str().unwrap_or_default();
        let input = &block["input"];
        let private = PATH_KEYS
            .iter()
            .filter_map(|key| input[key].as_str())
            .find(|path| options.is_private(&self.source.cwd, path));
        let names_secret = private.is_some()
            || input["command"]
                .as_str()
                .is_some_and(command_mentions_secret_path);
        let written = input.to_string();
        let secret = self
            .secrets
            .call(block["id"].as_str(), names_secret, |task| {
                written.contains(task)
            });
        let stored = match private {
            Some(path) => json!({"file_path": path, "redacted": true}),
            None if secret => json!({"redacted": true}),
            None => input.clone(),
        };
        let file = Origin {
            key: format!("{}#file", origin.key),
            ..origin.clone()
        };
        self.transcript.call(origin, name, &stored, input)?;
        match self.file_change(name, input, private.is_some()) {
            Some(change) => self.transcript.file(file, change),
            None => Ok(()),
        }
    }

    fn file_change(&mut self, name: &str, input: &Value, private: bool) -> Option<Value> {
        let path = input["file_path"].as_str()?;
        if private {
            return Some(json!({"path": path, "op": "write", "redacted": true}));
        }
        let text = |key: &str| input[key].as_str().unwrap_or_default();
        match name {
            "Write" => Some(self.transcript.written(path, text("content"))),
            "Edit" | "NotebookEdit" => {
                let change = format!("{}\n---\n{}", text("old_string"), text("new_string"));
                Some(json!({"path": path, "op": "edit", "patch": patch(&change)}))
            }
            _ => None,
        }
    }

    fn finish(mut self, raw: Vec<u8>) -> DomainResult<ParsedSession> {
        let last = Origin {
            at: self.source.ended_at.unwrap_or_else(Utc::now),
            key: "derived#turn-end".to_string(),
            block_index: 0,
            parent_uuid: None,
            sidechain: false,
            source_type: DERIVED.to_string(),
            raw_hash: DERIVED.to_string(),
        };
        let status = if self.finished { "ended" } else { "open" };
        self.transcript.close_turn(last.clone(), status)?;
        self.transcript
            .start(derived(&last, "derived#start".to_string()), &self.source)?;
        Ok(self.transcript.finish(self.source, raw))
    }
}

fn derived(origin: &Origin, key: String) -> Origin {
    Origin {
        at: origin.at,
        key,
        block_index: 0,
        parent_uuid: None,
        sidechain: false,
        source_type: DERIVED.to_string(),
        raw_hash: origin.raw_hash.clone(),
    }
}

fn blocks_of(content: &Value) -> Vec<Value> {
    match content {
        Value::Array(blocks) => blocks.clone(),
        Value::String(text) if !text.trim().is_empty() => {
            vec![json!({"type": "text", "text": text})]
        }
        _ => Vec::new(),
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

fn first_time(text: &str) -> Option<DateTime<Utc>> {
    text.lines().find_map(|line| {
        let value: Value = serde_json::from_str(line).ok()?;
        parse_time(value["timestamp"].as_str())
    })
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
