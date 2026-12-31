use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

pub const READ_ONLY_TOOLS: &str = "Read,Glob,Grep";

const POLL: Duration = Duration::from_millis(50);

#[derive(Debug, thiserror::Error)]
pub enum Error {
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

#[derive(Debug, Clone, Default)]
pub struct Request<'a> {
    pub bin: &'a str,
    pub model: &'a str,
    pub dir: PathBuf,
    pub system: &'a str,
    pub schema: &'a str,
    pub tools: &'a str,
    pub budget: &'a str,
    pub timeout: Duration,
    pub prompt: String,
    pub extra: Vec<String>,
    pub env: &'a [&'a str],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub argv: Vec<String>,
    pub dir: PathBuf,
    pub env: Vec<(String, String)>,
    pub stdin: String,
    pub timeout: Duration,
}

impl From<Request<'_>> for Call {
    fn from(request: Request) -> Self {
        let mut argv = [
            request.bin,
            "-p",
            "--model",
            request.model,
            "--output-format",
            "json",
            "--json-schema",
            request.schema,
            "--tools",
            request.tools,
            "--permission-mode",
            "dontAsk",
            "--no-session-persistence",
            "--max-budget-usd",
            request.budget,
            "--system-prompt",
            request.system,
        ]
        .map(String::from)
        .to_vec();
        argv.extend(request.extra);
        Self {
            argv,
            dir: request.dir,
            env: request
                .env
                .iter()
                .map(|name| (name.to_string(), "1".to_string()))
                .collect(),
            stdin: request.prompt,
            timeout: request.timeout,
        }
    }
}

pub fn ask<T: DeserializeOwned>(
    request: Request,
    run: impl FnOnce(&Call) -> Result<Vec<u8>, String>,
) -> Result<T, Error> {
    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        is_error: bool,
        #[serde(default)]
        subtype: String,
        #[serde(default)]
        structured_output: Option<Box<RawValue>>,
    }
    let raw = run(&request.into()).map_err(Error::Run)?;
    let reply: Reply = serde_json::from_slice(&raw)?;
    if reply.is_error {
        return Err(Error::Claude(reply.subtype));
    }
    let output = reply
        .structured_output
        .filter(|raw| raw.get() != "null")
        .ok_or(Error::NoOutput)?;
    Ok(serde_json::from_str(output.get())?)
}

pub fn execute(call: &Call) -> Result<Vec<u8>, String> {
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
    thread::spawn(move || stdin.write_all(prompt.as_bytes()));
    let stdout = drain(child.stdout.take().expect("stdout is piped"));
    let stderr = drain(child.stderr.take().expect("stderr is piped"));

    let start = Instant::now();
    let late = || format!("no answer within {:?}", call.timeout);
    let left = || call.timeout.saturating_sub(start.elapsed());
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|err| err.to_string())? {
            break status;
        }
        if left().is_zero() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(late());
        }
        thread::sleep(POLL.min(left()));
    };
    let out = stdout.recv_timeout(left()).map_err(|_| late())?;
    if status.success() || !out.is_empty() {
        return Ok(out);
    }
    let err = stderr.recv_timeout(left()).unwrap_or_default();
    let err = String::from_utf8_lossy(&err).trim().to_string();
    Err(if err.is_empty() {
        status.to_string()
    } else {
        format!("{status}: {err}")
    })
}

fn drain(mut pipe: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });
    receiver
}
