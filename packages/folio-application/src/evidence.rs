use std::collections::BTreeSet;

use folio_domain::{Entry, Ticket, VerifyRun};

use crate::ports::{CommitHistory, FileChange};

const LISTED: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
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

pub fn draft(evidence: &Evidence, history: &dyn CommitHistory) -> String {
    format!(
        "## State\n{}\n## Next\n{}\n## Traps\n{}",
        bullets(
            state(evidence, history),
            "no checkout: run this from the repository"
        ),
        bullets(next(evidence), "none recorded"),
        bullets(traps(evidence, history), "none found"),
    )
}

pub fn checkpoint(
    evidence: &Evidence,
    questions: Vec<String>,
    history: &dyn CommitHistory,
) -> String {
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
    let mut files: Vec<String> = state(evidence, history)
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

fn state(evidence: &Evidence, history: &dyn CommitHistory) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(checkout) = evidence.checkout {
        let branch = checkout.branch.as_deref().unwrap_or("detached HEAD");
        lines.push(format!("branch: {branch} @ {}", short(&checkout.head)));
        let base = evidence
            .previous
            .and_then(Entry::commit)
            .filter(|commit| history.has_commit(commit));
        if let Some(base) = base {
            lines.extend(
                history
                    .commits_since(base)
                    .into_iter()
                    .take(LISTED)
                    .map(|line| format!("commit: {line}")),
            );
        }
        lines.extend(
            churn(history.changes_since(base.unwrap_or("HEAD")))
                .into_iter()
                .take(LISTED)
                .map(|change| format!("changed: {} ({} lines)", change.path, change.lines)),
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

fn traps(evidence: &Evidence, history: &dyn CommitHistory) -> Vec<String> {
    let failing = evidence
        .verify_run
        .filter(|run| run.failed > 0)
        .map(|run| format!("failing checks: {} in verify run {}", run.failed, run.id));
    failing
        .into_iter()
        .chain(checkout_traps(evidence, history))
        .collect()
}

fn checkout_traps(evidence: &Evidence, history: &dyn CommitHistory) -> Vec<String> {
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
    if let Some(commit) = previous.commit()
        && !history.head_contains(commit)
    {
        lines.push(format!(
            "drift: HEAD does not contain {} from the last handoff",
            short(commit)
        ));
    }
    lines
}

fn churn(mut changes: Vec<FileChange>) -> Vec<FileChange> {
    changes.sort_by(|left, right| {
        right
            .lines
            .cmp(&left.lines)
            .then_with(|| left.path.cmp(&right.path))
    });
    changes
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
