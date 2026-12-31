use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use folio_application::capture::{CaptureSource, ParseOptions, ParsedSession, SessionRef};
use folio_application::secrets::{Secrets, command_mentions_secret_path, mentions_secret_path};
use folio_application::transcript::{Origin, Source, Transcript, hash_line, patch};
use folio_domain::{DomainError, DomainResult, SessionActor};
use serde_json::{Value, json};
use walkdir::WalkDir;

const AGENT: &str = "codex";
const CELL: &str = "cell ";
const PROCESS: &str = "process ";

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
        let mut reader = Reader::new(&session.source_session_id);
        for (index, line) in String::from_utf8_lossy(&raw).lines().enumerate() {
            let Ok(value) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            reader.read(index, line, &value, options)?;
        }
        reader.finish(raw)
    }
}

fn modified_at(path: &Path) -> Option<DateTime<Utc>> {
    Some(fs::metadata(path).ok()?.modified().ok()?.into())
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
        modified_at: modified_at(path),
    }))
}

struct Reader {
    source: Source,
    transcript: Transcript,
    secrets: Secrets,
    in_task: bool,
    sidechain: bool,
    key: String,
    hash: String,
}

impl Reader {
    fn new(session_id: &str) -> Self {
        Self {
            source: Source {
                agent: AGENT,
                session_id: session_id.to_string(),
                version_key: "codex_version",
                ..Source::default()
            },
            transcript: Transcript::default(),
            secrets: Secrets::default(),
            in_task: false,
            sidechain: false,
            key: String::new(),
            hash: String::new(),
        }
    }

    fn origin(&self) -> Origin {
        Origin {
            at: self.source.ended_at.unwrap_or_else(Utc::now),
            key: format!("{}#{}", self.key, self.transcript.next_seq()),
            block_index: 0,
            parent_uuid: None,
            sidechain: self.sidechain,
            source_type: AGENT.to_string(),
            raw_hash: self.hash.clone(),
        }
    }

    fn close_turn(&mut self, status: &str) -> DomainResult<()> {
        self.transcript.close_turn(self.origin(), status)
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
            self.source.started_at.get_or_insert(at);
            self.source.ended_at = Some(at);
        }
        self.key = format!("line-{index}");
        self.hash = hash_line(line);
        let payload = &value["payload"];
        match value["type"].as_str().unwrap_or_default() {
            "session_meta" => self.meta(payload),
            "turn_context" => {
                if let Some(model) = payload["model"].as_str() {
                    self.source.model = model.to_string();
                }
                Ok(())
            }
            "response_item" => self.item(payload, options),
            "event_msg" => self.notice(payload, options),
            _ => Ok(()),
        }
    }

    fn meta(&mut self, payload: &Value) -> DomainResult<()> {
        if !self.transcript.is_empty() {
            return Ok(());
        }
        self.source.cwd = text(&payload["cwd"]);
        self.source.git_branch = text(&payload["git"]["branch"]);
        self.source.git_base = text(&payload["git"]["commit_hash"]);
        self.source.version = text(&payload["cli_version"]);
        self.sidechain = payload["thread_source"] == "subagent";
        self.transcript.start(self.origin(), &self.source)
    }

    fn item(&mut self, payload: &Value, options: ParseOptions) -> DomainResult<()> {
        match payload["type"].as_str().unwrap_or_default() {
            "message" => self.message(payload),
            "reasoning" if options.with_thinking => {
                let summary = joined(&payload["summary"]);
                if summary.is_empty() {
                    return Ok(());
                }
                self.transcript.thinking(self.origin(), &summary)
            }
            "custom_tool_call" => self.call(payload, &payload["input"], options),
            "function_call" => self.call(payload, &payload["arguments"], options),
            "custom_tool_call_output" | "function_call_output" => {
                let output = &payload["output"];
                let stored = if self.secrets.holds(&text(&payload["call_id"])) {
                    self.secrets.follow(yielded_cells(output));
                    self.secrets.follow(process_ids(output));
                    json!({"redacted": true})
                } else {
                    output.clone()
                };
                self.transcript.result(self.origin(), None, &stored, output)
            }
            _ => Ok(()),
        }
    }

    fn message(&mut self, payload: &Value) -> DomainResult<()> {
        let body = joined(&payload["content"]);
        let body = body.trim();
        let actor = match payload["role"].as_str() {
            Some("assistant") => SessionActor::Agent,
            Some("user") if typed_by_user(payload, body) => SessionActor::User,
            _ => return Ok(()),
        };
        if body.is_empty() {
            return Ok(());
        }
        if actor == SessionActor::User && !(self.in_task && self.transcript.in_turn()) {
            self.close_turn("ended")?;
            self.transcript.open_turn(self.origin(), body)?;
        }
        self.transcript.message(self.origin(), actor, body)
    }

    fn call(&mut self, payload: &Value, input: &Value, options: ParseOptions) -> DomainResult<()> {
        let written = text(input);
        let arguments = serde_json::from_str::<Value>(&written).unwrap_or(Value::Null);
        let names_secret = runs_on_secret_file(&arguments)
            || mentions_secret_path(&written)
            || patched_paths(&written)
                .iter()
                .any(|path| options.is_private(&self.source.cwd, path));
        let secret = self
            .secrets
            .call(payload["call_id"].as_str(), names_secret, |handle| {
                continues(handle, &arguments, &written)
            });
        let stored = if secret {
            json!({"redacted": true})
        } else {
            input.clone()
        };
        self.transcript
            .call(self.origin(), &text(&payload["name"]), &stored, input)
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
                    self.transcript.file(self.origin(), stored)?;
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
        if options.is_private(&self.source.cwd, path)
            || moved.is_some_and(|path| options.is_private(&self.source.cwd, path))
        {
            return json!({"path": path, "to": moved, "op": op, "redacted": true});
        }
        if let Some(diff) = change["unified_diff"].as_str() {
            return json!({"path": path, "to": moved, "op": op, "patch": patch(diff)});
        }
        match change["content"].as_str() {
            Some(content) if op == "write" => self.transcript.written(path, content),
            _ => json!({"path": path, "op": op}),
        }
    }

    fn finish(mut self, raw: Vec<u8>) -> DomainResult<ParsedSession> {
        self.close_turn("open")?;
        Ok(self.transcript.finish(self.source, raw))
    }
}

fn continues(handle: &str, arguments: &Value, written: &str) -> bool {
    if let Some(cell) = handle.strip_prefix(CELL) {
        return arguments["cell_id"] == cell;
    }
    let resumes = !arguments["session_id"].is_null() || written.contains("write_stdin");
    resumes
        && handle.strip_prefix(PROCESS).is_some_and(|process| {
            written
                .split(|character: char| !character.is_ascii_alphanumeric())
                .any(|word| word == process)
        })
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
            let id: String = rest
                .chars()
                .take_while(|character| character.is_ascii_alphanumeric() || *character == ':')
                .collect();
            format!("{CELL}{id}")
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
            (!id.is_empty()).then(|| format!("{PROCESS}{id}"))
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
