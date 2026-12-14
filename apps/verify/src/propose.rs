use std::fs;
use std::io;
use std::path::{Component, Path};

use serde_yaml_ng::Value;
use verify_events::Judgment;

use crate::llm::{Evidence, Proposal};
use crate::profile::{OVERRIDE_FILE, load};

pub const KIND: &str = "proposal";

const SHELLS: &[&str] = &["sh", "bash", "zsh", "dash", "fish"];

pub fn ground(
    dir: &Path,
    wanted: &[String],
    proposals: Vec<Proposal>,
) -> (Vec<Proposal>, Vec<String>) {
    let mut kept = Vec::new();
    let mut notes = Vec::new();
    for mut p in proposals {
        let why = match p.run.first().map(|program| program.trim()) {
            _ if !wanted.contains(&p.check) => Some("folio-verify did not ask for this check"),
            None | Some("") => Some("it has no command"),
            Some(program) if SHELLS.contains(&base(program)) => Some("it runs a shell"),
            Some(_) => {
                p.evidence.retain(|e| grounded(dir, e));
                p.evidence
                    .is_empty()
                    .then_some("no evidence matches a line in the repository")
            }
        };
        match why {
            Some(why) => notes.push(format!("The {} proposal was dropped: {why}.", p.check)),
            None => kept.push(p),
        }
    }
    (kept, notes)
}

fn base(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

fn grounded(dir: &Path, e: &Evidence) -> bool {
    let text = e.text.trim();
    if text.is_empty() || e.line < 1 || !is_local(&e.file) {
        return false;
    }
    let Ok(raw) = fs::read(dir.join(&e.file)) else {
        return false;
    };
    let content = String::from_utf8_lossy(&raw);
    usize::try_from(e.line - 1)
        .ok()
        .and_then(|index| content.split('\n').nth(index))
        .is_some_and(|line| line.contains(text))
}

fn is_local(file: &str) -> bool {
    if file.is_empty() {
        return false;
    }
    let mut depth: i64 = 0;
    for component in Path::new(file).components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

pub fn judgment(p: &Proposal) -> Judgment {
    let mut lines = vec!["checks:".to_string()];
    lines.extend(entry(p, "  "));
    Judgment {
        kind: KIND.into(),
        check: p.check.clone(),
        verdict: p.reason.clone(),
        lines,
        evidence: p
            .evidence
            .iter()
            .map(|e| format!("{}:{}", e.file, e.line))
            .collect::<Vec<_>>()
            .join(", "),
        ..Judgment::default()
    }
}

fn entry(p: &Proposal, indent: &str) -> Vec<String> {
    let run: Vec<String> = p.run.iter().map(|arg| scalar(arg)).collect();
    let mut lines = vec![
        format!("{indent}{}:", p.check),
        format!("{indent}{indent}run: [{}]", run.join(", ")),
    ];
    if p.paths {
        lines.push(format!("{indent}{indent}paths: true"));
    }
    lines
}

fn scalar(arg: &str) -> String {
    let plain = serde_yaml_ng::from_str::<Vec<Value>>(&format!("[{arg}]"))
        .is_ok_and(|items| items == [Value::String(arg.to_string())]);
    if plain {
        arg.to_string()
    } else {
        serde_json::to_string(arg).expect("a string always serializes")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProposeError {
    #[error("{OVERRIDE_FILE}: {0}")]
    Invalid(String),
    #[error("the proposals did not make a valid {OVERRIDE_FILE}, so it was not changed: {0}")]
    Rejected(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub fn write(
    dir: &Path,
    proposals: &[Proposal],
) -> Result<(Vec<String>, Vec<String>), ProposeError> {
    let path = dir.join(OVERRIDE_FILE);
    let original = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(err.into()),
    };
    let text = original.clone().unwrap_or_default();
    let configured = configured(&text)?;
    let mut written = Vec::new();
    let mut notes = Vec::new();
    let mut lines_of = Vec::new();
    for p in proposals {
        if configured.contains(&p.check) || written.contains(&p.check) {
            notes.push(format!(
                "{OVERRIDE_FILE} already configures {}, so its proposal was not written.",
                p.check
            ));
            continue;
        }
        written.push(p.check.clone());
        lines_of.push(p);
    }
    if written.is_empty() {
        return Ok((written, notes));
    }
    let updated = insert(&text, &lines_of)?;
    fs::write(&path, updated)?;
    if let Err(err) = load(dir) {
        match &original {
            Some(original) => fs::write(&path, original)?,
            None => fs::remove_file(&path)?,
        }
        return Err(ProposeError::Rejected(err.to_string()));
    }
    Ok((written, notes))
}

fn configured(text: &str) -> Result<Vec<String>, ProposeError> {
    let invalid = |message: &str| ProposeError::Invalid(message.to_string());
    let value: Value = if text.trim().is_empty() {
        Value::Null
    } else {
        serde_yaml_ng::from_str(text).map_err(|err| ProposeError::Invalid(err.to_string()))?
    };
    let root = match value {
        Value::Null => return Ok(Vec::new()),
        Value::Mapping(root) => root,
        _ => return Err(invalid("the top level must be a map")),
    };
    match root.get("checks") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Mapping(checks)) => Ok(checks
            .keys()
            .filter_map(|key| key.as_str().map(String::from))
            .collect()),
        Some(_) => Err(invalid("checks must be a map")),
    }
}

fn top_level(line: &str) -> bool {
    !line.is_empty() && !line.starts_with([' ', '\t', '#'])
}

fn content(line: &str) -> bool {
    let trimmed = line.trim_start();
    !trimmed.is_empty() && !trimmed.starts_with('#')
}

fn insert(text: &str, proposals: &[&Proposal]) -> Result<String, ProposeError> {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let header = lines.iter().position(|line| {
        line.strip_prefix("checks:")
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
    });
    let Some(header) = header else {
        let at = lines
            .iter()
            .position(|line| content(line) && line.trim() != "---")
            .unwrap_or(lines.len());
        let mut block = vec!["checks:".to_string()];
        for p in proposals {
            block.extend(entry(p, "  "));
        }
        lines.splice(at..at, block);
        return Ok(finish(lines));
    };
    let rest = lines[header]["checks:".len()..].trim();
    let value = rest.split('#').next().unwrap_or_default().trim();
    match value {
        "" => {}
        "~" | "null" => lines[header] = "checks:".into(),
        _ => {
            return Err(ProposeError::Invalid(
                "checks is not written as a block, so the proposals were not written".into(),
            ));
        }
    }
    let end = lines[header + 1..]
        .iter()
        .position(|line| top_level(line))
        .map_or(lines.len(), |offset| header + 1 + offset);
    let last = lines[header + 1..end]
        .iter()
        .rposition(|line| content(line))
        .map_or(header, |offset| header + 1 + offset);
    let indent = lines[header + 1..end]
        .iter()
        .find(|line| content(line))
        .map_or(2, |line| line.len() - line.trim_start().len());
    let indent = " ".repeat(indent);
    let block: Vec<String> = proposals.iter().flat_map(|p| entry(p, &indent)).collect();
    lines.splice(last + 1..last + 1, block);
    Ok(finish(lines))
}

fn finish(lines: Vec<String>) -> String {
    let mut out = lines.join("\n");
    out.push('\n');
    out
}
