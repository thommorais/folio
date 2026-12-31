use std::path::Path;

use anyhow::Context;
use folio_adapter_claude::ClaudeSource;
use folio_application::capture::{CaptureSource, ParseOptions, SessionRef};
use folio_domain::{SessionActor, SessionEventKind};

const MESSAGE_LIMIT: usize = 500;

pub struct Transcript {
    pub session: String,
    pub last_message: Option<String>,
}

pub fn transcript(path: &Path) -> anyhow::Result<Transcript> {
    let session = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .context("the transcript has no file name")?
        .to_string();
    let reference = SessionRef {
        path: path.to_path_buf(),
        source_session_id: session,
        modified_at: None,
    };
    let parsed = ClaudeSource.parse(&reference, ParseOptions::default())?;
    let last_message = parsed
        .events
        .iter()
        .rev()
        .filter(|event| {
            event.kind == SessionEventKind::Message
                && event.actor == SessionActor::Agent
                && !event.sidechain
        })
        .find_map(|event| {
            let payload: serde_json::Value = serde_json::from_str(&event.payload).ok()?;
            let text = payload.get("text")?.as_str()?.trim();
            (!text.is_empty()).then(|| one_line(text))
        });
    Ok(Transcript {
        session: parsed.source_session_id,
        last_message,
    })
}

fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MESSAGE_LIMIT)
        .collect()
}
