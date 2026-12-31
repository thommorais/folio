use std::path::{Path, PathBuf};
use std::time::Duration;

use claude_runner::{READ_ONLY_TOOLS, Request, execute};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use claude_runner::{Call, Error as LlmError};

pub const MAX_LINES: usize = 20;
pub const DEFAULT_MODEL: &str = "claude-sonnet-5-5";

const EXCERPT_BUDGET: &str = "0.25";
const PROPOSE_BUDGET: &str = "0.50";
const JUDGE_BUDGET: &str = "0.25";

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

pub trait Backend: Sync {
    fn excerpt(&self, req: &ExcerptRequest) -> Result<Excerpt, LlmError>;
    fn propose(&self, req: &ProposeRequest) -> Result<Vec<Proposal>, LlmError>;
    fn judge(&self, req: &JudgeRequest) -> Result<String, LlmError>;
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

    fn ask<T: DeserializeOwned>(&self, request: Request) -> Result<T, LlmError> {
        let request = Request {
            bin: &self.bin,
            model: &self.model,
            dir: self.dir.clone(),
            env: &["FOLIO_VERIFY_INNER"],
            ..request
        };
        claude_runner::ask(request, |call| (self.run)(call))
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
        let out: Out = self.ask(Request {
            system: EXCERPT_PROMPT,
            schema: EXCERPT_SCHEMA,
            tools: "",
            budget: EXCERPT_BUDGET,
            timeout: EXCERPT_TIMEOUT,
            prompt,
            ..Request::default()
        })?;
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
        let out: Out = self.ask(Request {
            system: PROPOSE_PROMPT,
            schema: PROPOSE_SCHEMA,
            tools: READ_ONLY_TOOLS,
            budget: PROPOSE_BUDGET,
            timeout: PROPOSE_TIMEOUT,
            prompt,
            ..Request::default()
        })?;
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
        let out: Out = self.ask(Request {
            system: JUDGE_PROMPT,
            schema: JUDGE_SCHEMA,
            tools: "Read",
            budget: JUDGE_BUDGET,
            timeout: JUDGE_TIMEOUT,
            prompt,
            extra: vec!["--add-dir".into(), folder],
            ..Request::default()
        })?;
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
