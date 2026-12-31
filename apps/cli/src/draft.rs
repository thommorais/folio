use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Context;
use folio_adapter_claude::ClaudeSource;
use folio_adapter_git::git_output;
use folio_application::capture::{CaptureSource, ParseOptions, SessionRef};
use folio_domain::{Entry, SessionActor, SessionEventKind, Ticket, VerifyRun};

const LISTED: usize = 10;
const MESSAGE_LIMIT: usize = 500;

pub struct Transcript {
    pub session: String,
    pub last_message: Option<String>,
}

pub struct Checkout {
    pub branch: Option<String>,
    pub head: String,
    pub uncommitted: Vec<String>,
}

pub struct Evidence<'a> {
    pub checkout: Option<&'a Checkout>,
    pub previous: Option<&'a Entry>,
    pub open_children: &'a [Ticket],
    pub verify_run: Option<&'a VerifyRun>,
    pub last_message: Option<&'a str>,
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

pub fn render(evidence: &Evidence) -> String {
    format!(
        "## State\n{}\n## Next\n{}\n## Traps\n{}",
        bullets(state(evidence), "no checkout: run this from the repository"),
        bullets(next(evidence), "none recorded"),
        bullets(traps(evidence), "none found"),
    )
}

pub fn checkpoint(evidence: &Evidence, questions: Vec<String>) -> String {
    let title = match evidence.checkout {
        Some(checkout) => format!(
            "Checkpoint before compaction: {} @ {}",
            checkout.branch.as_deref().unwrap_or("detached HEAD"),
            short(&checkout.head)
        ),
        None => "Checkpoint before compaction".to_string(),
    };
    let verified = evidence.verify_run.map(|run| {
        format!(
            "verify: {} passed, {} failed · run {}",
            run.passed, run.failed, run.id
        )
    });
    let mut files: Vec<String> = state(evidence)
        .into_iter()
        .filter(|line| !line.starts_with("branch: "))
        .collect();
    if let Some(checkout) = evidence.checkout {
        files.extend(
            checkout
                .uncommitted
                .iter()
                .take(LISTED)
                .map(|path| format!("uncommitted: {path}")),
        );
    }
    format!(
        "{title}\n\n## Last verified change\n{}\n## Open questions\n{}\n## Files touched\n{}",
        bullets(verified.into_iter().collect(), "no verify run recorded"),
        bullets(questions, "none recorded"),
        bullets(files, "none found"),
    )
}

fn state(evidence: &Evidence) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(checkout) = evidence.checkout {
        let branch = checkout.branch.as_deref().unwrap_or("detached HEAD");
        lines.push(format!("branch: {branch} @ {}", short(&checkout.head)));
        let base = evidence.previous.and_then(known_commit);
        if let Some(base) = base {
            let range = format!("{base}..HEAD");
            lines.extend(
                git_lines(&["log", "--format=%h %s", &range])
                    .into_iter()
                    .take(LISTED)
                    .map(|line| format!("commit: {line}")),
            );
        }
        lines.extend(
            churn(base.unwrap_or("HEAD"))
                .into_iter()
                .take(LISTED)
                .map(|(count, path)| format!("changed: {path} ({count} lines)")),
        );
    }
    if let Some(message) = evidence.last_message {
        lines.push(format!("last message: {message}"));
    }
    lines
}

fn next(evidence: &Evidence) -> Vec<String> {
    let children = evidence
        .open_children
        .iter()
        .take(LISTED)
        .map(|child| format!("{}: {}", child.slug, child.title));
    let carried = evidence
        .previous
        .map(|handoff| section(&handoff.body, "## Next"))
        .unwrap_or_default()
        .into_iter()
        .filter(|line| line != "none recorded");
    let mut seen = BTreeSet::new();
    children
        .chain(carried)
        .filter(|line| seen.insert(line.clone()))
        .collect()
}

fn traps(evidence: &Evidence) -> Vec<String> {
    let failing = evidence
        .verify_run
        .filter(|run| run.failed > 0)
        .map(|run| format!("failing checks: {} in verify run {}", run.failed, run.id));
    failing
        .into_iter()
        .chain(checkout_traps(evidence))
        .collect()
}

fn checkout_traps(evidence: &Evidence) -> Vec<String> {
    let Some(checkout) = evidence.checkout else {
        return Vec::new();
    };
    let mut lines: Vec<String> = checkout
        .uncommitted
        .iter()
        .take(LISTED)
        .map(|path| format!("uncommitted: {path}"))
        .collect();
    let Some(previous) = evidence.previous else {
        return lines;
    };
    if let Some(branch) = &checkout.branch
        && !previous.branch.is_empty()
        && previous.branch != *branch
    {
        lines.push(format!(
            "drift: the last handoff was on {}, this checkout is on {branch}",
            previous.branch
        ));
    }
    if let Some(commit) = previous.meta.get("commit")
        && git_output(".", &["merge-base", "--is-ancestor", commit, "HEAD"]).is_err()
    {
        lines.push(format!(
            "drift: HEAD does not contain {} from the last handoff",
            short(commit)
        ));
    }
    lines
}

fn known_commit(handoff: &Entry) -> Option<&str> {
    let commit = handoff.meta.get("commit")?;
    let object = format!("{commit}^{{commit}}");
    git_output(".", &["cat-file", "-e", &object]).ok()?;
    Some(commit)
}

fn churn(base: &str) -> Vec<(u64, String)> {
    let mut files: Vec<(u64, String)> = git_lines(&["diff", "--numstat", base])
        .iter()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            let added: u64 = fields.next()?.parse().unwrap_or(0);
            let removed: u64 = fields.next()?.parse().unwrap_or(0);
            Some((added + removed, fields.next()?.to_string()))
        })
        .collect();
    files.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    files
}

fn git_lines(args: &[&str]) -> Vec<String> {
    let args = [&["-c", "core.quotepath=off"][..], args].concat();
    git_output(".", &args)
        .map(|text| text.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

fn section(body: &str, heading: &str) -> Vec<String> {
    body.lines()
        .skip_while(|line| line.trim() != heading)
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .map(|line| line.trim().trim_start_matches("- ").to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

fn bullets(lines: Vec<String>, empty: &str) -> String {
    if lines.is_empty() {
        return format!("- {empty}\n");
    }
    lines.iter().map(|line| format!("- {line}\n")).collect()
}

fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MESSAGE_LIMIT)
        .collect()
}
