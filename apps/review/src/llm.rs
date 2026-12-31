use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use claude_runner::{READ_ONLY_TOOLS, Request, execute};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::review::Run;

pub use claude_runner::{Call, Error as LlmError};

pub const DEFAULT_MODEL: &str = "claude-sonnet-5-5";
pub const SCHEMA_VERSION: &str = "1";
pub const MAX_DIFF: usize = 200_000;
pub const MAX_REPORT: usize = 50_000;
const DISCOVER_BUDGET: &str = "1.00";
const VALIDATE_BUDGET: &str = "0.50";

const DISCOVER_TIMEOUT: Duration = Duration::from_secs(900);
const VALIDATE_TIMEOUT: Duration = Duration::from_secs(600);

const DISCOVER_PROMPT: &str = include_str!("prompts/discover-prompt.txt");
const VALIDATE_PROMPT: &str = include_str!("prompts/validate-prompt.txt");

macro_rules! citations_schema {
    () => {
        r#"{"type":"array","items":{"type":"object","properties":{"file":{"type":"string"},"line":{"type":"integer"},"text":{"type":"string"}},"required":["file","line","text"],"additionalProperties":false}}"#
    };
}

const DISCOVER_SCHEMA: &str = concat!(
    r#"{"type":"object","properties":{"findings":{"type":"array","items":{"type":"object","properties":{"#,
    r#""category":{"type":"string"},"severity":{"type":"string","enum":["low","medium","high"]},"#,
    r#""claim":{"type":"string"},"trigger":{"type":"string"},"impact":{"type":"string"},"#,
    r#""location":{"type":"object","properties":{"file":{"type":"string"},"symbol":{"type":"string"},"line":{"type":"integer"}},"required":["file","symbol","line"],"additionalProperties":false},"#,
    r#""citations":"#,
    citations_schema!(),
    r#"},"required":["category","severity","claim","trigger","impact","location","citations"],"additionalProperties":false}}},"required":["findings"],"additionalProperties":false}"#
);

const VALIDATE_SCHEMA: &str = concat!(
    r#"{"type":"object","properties":{"verdicts":{"type":"array","items":{"type":"object","properties":{"#,
    r#""finding":{"type":"string"},"stance":{"type":"string","enum":["confirmed","disputed","needs_evidence"]},"#,
    r#""rationale":{"type":"string"},"citations":"#,
    citations_schema!(),
    r#"},"required":["finding","stance","rationale","citations"],"additionalProperties":false}}},"required":["verdicts"],"additionalProperties":false}"#
);

const STANCES: [&str; 3] = ["confirmed", "disputed", "needs_evidence"];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Citation {
    pub file: String,
    pub line: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Location {
    pub file: String,
    pub symbol: String,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Finding {
    pub category: String,
    pub severity: String,
    pub claim: String,
    pub trigger: String,
    pub impact: String,
    pub location: Location,
    pub citations: Vec<Citation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Claim {
    pub id: String,
    pub claim: String,
    pub trigger: String,
    pub impact: String,
    pub file: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub line: u32,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Verdict {
    pub finding: String,
    pub stance: String,
    pub rationale: String,
    pub citations: Vec<Citation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct DiscoverRequest {
    pub dir: PathBuf,
    pub goal: String,
    pub snapshot: String,
    pub base: String,
    pub head: String,
    pub diff: String,
    pub verification: String,
    pub untracked: Vec<String>,
    pub excluded: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ValidateRequest {
    pub dir: PathBuf,
    pub goal: String,
    pub snapshot: String,
    pub diff: String,
    pub findings: Vec<Claim>,
    pub own: Vec<Claim>,
}

pub trait Backend {
    fn discover(&mut self, req: &DiscoverRequest) -> Result<(Vec<Finding>, Run), LlmError>;
    fn validate(&mut self, req: &ValidateRequest) -> Result<(Vec<Verdict>, Run), LlmError>;
}

pub type Runner = Box<dyn FnMut(&Call) -> Result<Vec<u8>, String>>;

pub struct Claude {
    pub bin: String,
    pub model: String,
    run: Runner,
}

impl Default for Claude {
    fn default() -> Self {
        Claude::with_runner(Box::new(execute))
    }
}

impl Claude {
    pub fn with_runner(run: Runner) -> Self {
        Claude {
            bin: "claude".into(),
            model: DEFAULT_MODEL.into(),
            run,
        }
    }

    fn ask<T: DeserializeOwned>(&mut self, request: Request) -> Result<(T, Run), LlmError> {
        let sum = Sha256::digest(format!("{}\0{}", request.system, request.schema));
        let run = Run {
            model: self.model.clone(),
            prompt: format!("sha256:{}", hex(&sum)),
            schema: SCHEMA_VERSION.into(),
        };
        let request = Request {
            bin: &self.bin,
            model: &self.model,
            tools: READ_ONLY_TOOLS,
            env: &["FOLIO_REVIEW_INNER", "FOLIO_VERIFY_INNER"],
            ..request
        };
        let answer = claude_runner::ask(request, |call| (self.run)(call))?;
        Ok((answer, run))
    }
}

impl Backend for Claude {
    fn discover(&mut self, req: &DiscoverRequest) -> Result<(Vec<Finding>, Run), LlmError> {
        let prompt = format!(
            "Goal: {}\nSnapshot: {}\nBase: {}\nHead: {}\nNew untracked files, not in the diff: {}\nExcluded files: {}\n\nfolio-verify report:\n{}\n\nDiff:\n{}\n",
            req.goal,
            req.snapshot,
            req.base,
            req.head,
            req.untracked.join(", "),
            req.excluded.join(", "),
            cut(&req.verification, MAX_REPORT),
            cut(&req.diff, MAX_DIFF),
        );

        #[derive(Deserialize)]
        struct Out {
            #[serde(default)]
            findings: Vec<Finding>,
        }
        let (out, run): (Out, Run) = self.ask(Request {
            dir: req.dir.clone(),
            system: DISCOVER_PROMPT,
            schema: DISCOVER_SCHEMA,
            budget: DISCOVER_BUDGET,
            timeout: DISCOVER_TIMEOUT,
            prompt,
            ..Request::default()
        })?;
        let kept = out
            .findings
            .into_iter()
            .filter_map(|mut f| {
                f.claim = f.claim.trim().to_string();
                f.trigger = f.trigger.trim().to_string();
                f.impact = f.impact.trim().to_string();
                if f.claim.is_empty()
                    || f.trigger.is_empty()
                    || f.impact.is_empty()
                    || !is_local(&f.location.file)
                {
                    return None;
                }
                f.citations = cited(&req.dir, f.citations);
                Some(f)
            })
            .collect();
        Ok((kept, run))
    }

    fn validate(&mut self, req: &ValidateRequest) -> Result<(Vec<Verdict>, Run), LlmError> {
        let prompt = format!(
            "Goal: {}\nSnapshot: {}\n\nFindings to assess:\n{}\n\nYour own findings:\n{}\n\nDiff:\n{}\n",
            req.goal,
            req.snapshot,
            indented(&req.findings),
            indented(&req.own),
            cut(&req.diff, MAX_DIFF),
        );

        #[derive(Deserialize)]
        struct Out {
            #[serde(default)]
            verdicts: Vec<Verdict>,
        }
        let (out, run): (Out, Run) = self.ask(Request {
            dir: req.dir.clone(),
            system: VALIDATE_PROMPT,
            schema: VALIDATE_SCHEMA,
            budget: VALIDATE_BUDGET,
            timeout: VALIDATE_TIMEOUT,
            prompt,
            ..Request::default()
        })?;
        let mut kept: Vec<Verdict> = Vec::new();
        for mut verdict in out.verdicts {
            let known = req.findings.iter().any(|c| c.id == verdict.finding);
            let repeated = kept.iter().any(|k| k.finding == verdict.finding);
            if !known || repeated || !STANCES.contains(&verdict.stance.as_str()) {
                continue;
            }
            verdict.citations = cited(&req.dir, verdict.citations);
            kept.push(verdict);
        }
        Ok((kept, run))
    }
}

fn indented(claims: &[Claim]) -> String {
    if claims.is_empty() {
        return "null".into();
    }
    serde_json::to_string_pretty(claims).unwrap_or_default()
}

fn cited(dir: &Path, citations: Vec<Citation>) -> Vec<Citation> {
    citations
        .into_iter()
        .filter_map(|mut c| {
            c.text = c.text.trim().to_string();
            if c.text.is_empty() || !is_local(&c.file) {
                return None;
            }
            let content = fs::read(dir.join(&c.file)).ok()?;
            String::from_utf8_lossy(&content)
                .contains(&c.text)
                .then_some(c)
        })
        .collect()
}

pub fn is_local(path: &str) -> bool {
    if path.is_empty() || Path::new(path).is_absolute() {
        return false;
    }
    let mut depth = 0i32;
    for component in Path::new(path).components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

fn cut(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let mut end = limit;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!(
        "{}\n[cut at {limit} bytes. Read the files in the copy for the rest]",
        &text[..end]
    )
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
