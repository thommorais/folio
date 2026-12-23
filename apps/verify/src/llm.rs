use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

pub const MAX_LINES: usize = 20;
pub const DEFAULT_MODEL: &str = "claude-sonnet-5-5";

const EXCERPT_BUDGET: &str = "0.25";
const PROPOSE_BUDGET: &str = "0.50";
const JUDGE_BUDGET: &str = "0.25";
const READ_ONLY_TOOLS: &str = "Read,Glob,Grep";

const EXCERPT_TIMEOUT: Duration = Duration::from_secs(120);
const PROPOSE_TIMEOUT: Duration = Duration::from_secs(300);
const JUDGE_TIMEOUT: Duration = Duration::from_secs(120);

const EXCERPT_PROMPT: &str = include_str!("prompts/excerpt-prompt.txt");
const PROPOSE_PROMPT: &str = include_str!("prompts/propose-prompt.txt");
const JUDGE_PROMPT: &str = include_str!("prompts/judge-prompt.txt");

const JUDGE_SCHEMA: &str = r#"{"type":"object","properties":{"verdict":{"type":"string"}},"required":["verdict"],"additionalProperties":false}"#;

const PROPOSE_SCHEMA: &str = r#"{"type":"object","properties":{"proposals":{"type":"array","items":{"type":"object","properties":{"check":{"type":"string"},"run":{"type":"array","items":{"type":"string"}},"paths":{"type":"boolean"},"reason":{"type":"string"},"evidence":{"type":"array","items":{"type":"object","properties":{"file":{"type":"string"},"line":{"type":"integer"},"text":{"type":"string"}},"required":["file","line","text"],"additionalProperties":false}}},"required":["check","run","paths","reason","evidence"],"additionalProperties":false}}},"required":["proposals"],"additionalProperties":false}"#;

const EXCERPT_SCHEMA: &str = r#"{"type":"object","properties":{"summary":{"type":"string"},"lines":{"type":"array","items":{"type":"string"}}},"required":["summary","lines"],"additionalProperties":false}"#;

#[derive(Debug, Clone, Default)]
pub struct ExcerptRequest {
    pub check: String,
    pub command: String,
    pub output: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Excerpt {
    pub summary: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ProposeRequest {
    pub checks: Vec<String>,
    pub stacks: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub file: String,
    pub line: i64,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub check: String,
    pub run: Vec<String>,
    pub paths: bool,
    pub reason: String,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, Default)]
pub struct JudgeRequest {
    pub goal: String,
    pub url: String,
    pub screenshot: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("claude: {0}")]
    Run(String),
    #[error("claude: {0}")]
    Json(#[from] serde_json::Error),
    #[error("claude returned an error: {0}")]
    Claude(String),
    #[error("claude returned no structured output")]
    NoOutput,
    #[error("claude returned an empty {0}")]
    Empty(&'static str),
}

pub trait Backend: Sync {
    fn excerpt(&self, req: &ExcerptRequest) -> Result<Excerpt, LlmError>;
    fn propose(&self, req: &ProposeRequest) -> Result<Vec<Proposal>, LlmError>;
    fn judge(&self, req: &JudgeRequest) -> Result<String, LlmError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub argv: Vec<String>,
    pub dir: PathBuf,
    pub env: Vec<(String, String)>,
    pub stdin: String,
    pub timeout: Duration,
}

pub type Runner = Box<dyn Fn(&Call) -> Result<Vec<u8>, String> + Send + Sync>;

pub struct Claude {
    pub bin: String,
    pub model: String,
    pub dir: PathBuf,
    run: Runner,
}

impl Claude {
    pub fn new(dir: impl Into<PathBuf>) -> Claude {
        Claude::with_runner(dir, Box::new(execute))
    }

    pub fn with_runner(dir: impl Into<PathBuf>, run: Runner) -> Claude {
        Claude {
            bin: "claude".into(),
            model: DEFAULT_MODEL.into(),
            dir: dir.into(),
            run,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn ask<T: DeserializeOwned>(
        &self,
        system: &str,
        schema: &str,
        tools: &str,
        budget: &str,
        timeout: Duration,
        prompt: String,
        extra: &[String],
    ) -> Result<T, LlmError> {
        let mut argv: Vec<String> = [
            self.bin.as_str(),
            "-p",
            "--model",
            &self.model,
            "--output-format",
            "json",
            "--json-schema",
            schema,
            "--tools",
            tools,
            "--permission-mode",
            "dontAsk",
            "--no-session-persistence",
            "--max-budget-usd",
            budget,
            "--system-prompt",
            system,
        ]
        .map(String::from)
        .to_vec();
        argv.extend_from_slice(extra);
        let call = Call {
            argv,
            dir: self.dir.clone(),
            env: vec![("FOLIO_VERIFY_INNER".into(), "1".into())],
            stdin: prompt,
            timeout,
        };
        let raw = (self.run)(&call).map_err(LlmError::Run)?;
        #[derive(Deserialize)]
        struct Reply {
            #[serde(default)]
            is_error: bool,
            #[serde(default)]
            subtype: String,
            #[serde(default)]
            structured_output: Option<Box<RawValue>>,
        }
        let reply: Reply = serde_json::from_slice(&raw)?;
        if reply.is_error {
            return Err(LlmError::Claude(reply.subtype));
        }
        let structured = reply
            .structured_output
            .filter(|raw| raw.get() != "null")
            .ok_or(LlmError::NoOutput)?;
        Ok(serde_json::from_str(structured.get())?)
    }
}

impl Backend for Claude {
    fn excerpt(&self, req: &ExcerptRequest) -> Result<Excerpt, LlmError> {
        #[derive(Deserialize)]
        struct Out {
            summary: String,
            #[serde(default)]
            lines: Vec<String>,
        }
        let prompt = format!(
            "Check: {}\nCommand: {}\nOutput:\n{}\n",
            req.check, req.command, req.output
        );
        let out: Out = self.ask(
            EXCERPT_PROMPT,
            EXCERPT_SCHEMA,
            "",
            EXCERPT_BUDGET,
            EXCERPT_TIMEOUT,
            prompt,
            &[],
        )?;
        let summary = out.summary.trim();
        if summary.is_empty() {
            return Err(LlmError::Empty("summary"));
        }
        Ok(Excerpt {
            summary: summary.to_string(),
            lines: verbatim(&out.lines, &req.output),
        })
    }

    fn propose(&self, req: &ProposeRequest) -> Result<Vec<Proposal>, LlmError> {
        #[derive(Deserialize)]
        struct Out {
            #[serde(default)]
            proposals: Vec<Proposal>,
        }
        let prompt = format!(
            "Checks: {}\nStacks: {}\n",
            req.checks.join(", "),
            req.stacks.join(", ")
        );
        let out: Out = self.ask(
            PROPOSE_PROMPT,
            PROPOSE_SCHEMA,
            READ_ONLY_TOOLS,
            PROPOSE_BUDGET,
            PROPOSE_TIMEOUT,
            prompt,
            &[],
        )?;
        Ok(out.proposals)
    }

    fn judge(&self, req: &JudgeRequest) -> Result<String, LlmError> {
        #[derive(Deserialize)]
        struct Out {
            verdict: String,
        }
        let prompt = format!(
            "Goal: {}\nURL: {}\nScreenshot: {}\n",
            req.goal,
            req.url,
            req.screenshot.display()
        );
        let folder = req
            .screenshot
            .parent()
            .unwrap_or(Path::new("."))
            .display()
            .to_string();
        let out: Out = self.ask(
            JUDGE_PROMPT,
            JUDGE_SCHEMA,
            "Read",
            JUDGE_BUDGET,
            JUDGE_TIMEOUT,
            prompt,
            &["--add-dir".into(), folder],
        )?;
        let verdict = out.verdict.trim();
        if verdict.is_empty() {
            return Err(LlmError::Empty("verdict"));
        }
        Ok(verdict.to_string())
    }
}

fn verbatim(lines: &[String], output: &str) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && output.contains(line))
        .take(MAX_LINES)
        .map(String::from)
        .collect()
}

fn execute(call: &Call) -> Result<Vec<u8>, String> {
    let (bin, args) = call.argv.split_first().ok_or("no command to run")?;
    let mut child = Command::new(bin)
        .args(args)
        .current_dir(&call.dir)
        .envs(call.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| err.to_string())?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let prompt = call.stdin.clone();
    let writer = thread::spawn(move || stdin.write_all(prompt.as_bytes()));
    let drain = |mut pipe: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = pipe.read_to_end(&mut buf);
            buf
        })
    };
    let stdout = drain(Box::new(child.stdout.take().expect("stdout is piped")));
    let stderr = drain(Box::new(child.stderr.take().expect("stderr is piped")));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if start.elapsed() >= call.timeout => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(format!(
                    "no answer within {}",
                    crate::runner::go_duration(call.timeout)
                ));
            }
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(err) => break Err(err.to_string()),
        }
    };
    let _ = writer.join();
    let out = stdout.join().unwrap_or_default();
    let err = String::from_utf8_lossy(&stderr.join().unwrap_or_default())
        .trim()
        .to_string();
    match status {
        Ok(status) if !status.success() && out.is_empty() => Err(if err.is_empty() {
            status.to_string()
        } else {
            format!("{status}: {err}")
        }),
        Ok(_) => Ok(out),
        Err(reason) => Err(reason),
    }
}
