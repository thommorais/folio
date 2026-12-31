use std::path::{Path, PathBuf};
use std::{env, fs};

use folio_application::{Choice, Folio, Pinned, Resume, Rule};
use folio_domain::{HandoffOutcome, Project, Ticket};
use serde_json::{Value, json};

use crate::commands::{checkout_of, resolve_session_ticket, ticket_handed_off_by};
use crate::failure::Failure;
use crate::scope::{hook_project, resolve_project, workspace_root};
use crate::{output, runtime, usage};

const HINTED: usize = 5;
pub const BUDGET: usize = 4_800;
const RULE_CHARS: usize = 400;
const STATE_CHARS: usize = 300;
const CHILDREN: usize = 5;
const CUT_NOTE: &str = "(cut to fit: run folio context --json for all rules and pins)";
const UNREAD_NOTE: &str = "(rules or pins could not be read: run folio doctor)";

pub enum Focus {
    Ticket(Box<Resume>),
    Unbound(String),
}

pub struct Context {
    pub project: String,
    pub focus: Focus,
    pub rules: Vec<Rule>,
    pub pinned: Vec<Pinned>,
    pub unread: bool,
}

pub struct Rendered {
    pub text: String,
    pub truncated: bool,
}

fn cut(text: &str, max: usize) -> (String, bool) {
    let mut kept: String = text.chars().take(max).collect();
    let cut = text.chars().count() > max;
    if cut {
        kept.push('…');
    }
    (kept, cut)
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn first_prose_line(body: &str) -> &str {
    body.lines()
        .find(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .unwrap_or_default()
}

impl Context {
    fn build(
        folio: &Folio,
        root: &Path,
        project: &Project,
        directory: &Path,
        explicit: Option<String>,
        flags: &[String],
    ) -> anyhow::Result<Self> {
        let slug = project.slug.as_str();
        let checkout = checkout_of(directory);
        let (ticket, focus) =
            match resolve_session_ticket(root, folio, project, &checkout, explicit)? {
                Choice::Found(ticket) => {
                    let resume = folio.resume(slug, ticket.slug.as_str())?;
                    (Some(ticket), Focus::Ticket(Box::new(resume)))
                }
                Choice::Several(tickets) => (
                    None,
                    Focus::Unbound(unbound_hint(root, directory, &tickets)?),
                ),
                Choice::Nothing => (None, Focus::Unbound(unbound_hint(root, directory, &[])?)),
            };
        let rules = folio.standing_rules(slug, ticket.as_deref(), flags);
        let pinned = folio.pinned(slug);
        Ok(Self {
            project: slug.to_string(),
            focus,
            unread: rules.is_err() || pinned.is_err(),
            rules: rules.unwrap_or_default(),
            pinned: pinned.unwrap_or_default(),
        })
    }

    fn head(&self) -> String {
        let resume = match &self.focus {
            Focus::Unbound(hint) => return hint.clone(),
            Focus::Ticket(resume) => resume,
        };
        let ticket = &resume.ticket;
        let mut text = format!(
            "folio ticket: {} — {}\nproject: {}\nstatus: {} · {}",
            ticket.slug,
            ticket.title,
            self.project,
            ticket.status.as_str(),
            ticket.priority.as_str()
        );
        match &resume.handoff {
            Some(handoff) => {
                let label = if handoff.is_draft() {
                    "draft handoff"
                } else {
                    "handoff"
                };
                let outcome = handoff
                    .outcome()
                    .map(HandoffOutcome::as_str)
                    .unwrap_or("unknown");
                let (state, _) = cut(first_prose_line(&handoff.body), STATE_CHARS);
                text.push_str(&format!("\n{label}: {outcome}\nstate: {state}"));
            }
            None => text.push_str("\nhandoff: none"),
        }
        if !resume.open_children.is_empty() {
            text.push_str("\nopen children:");
            for child in resume.open_children.iter().take(CHILDREN) {
                text.push_str(&format!("\n- {} — {}", child.slug, child.status.as_str()));
            }
        }
        text
    }

    fn tail(&self) -> Option<String> {
        match &self.focus {
            Focus::Ticket(resume) => Some(format!(
                "read more: folio resume --project {} {} --compact",
                self.project, resume.ticket.slug
            )),
            Focus::Unbound(_) => None,
        }
    }

    pub fn render(&self) -> Rendered {
        let mut truncated = false;
        let mut lines = Vec::new();
        if !self.rules.is_empty() {
            lines.push("rules:".to_string());
            for rule in &self.rules {
                let (body, long) = cut(&one_line(&rule.text), RULE_CHARS);
                truncated |= long;
                lines.push(format!("- [{}] {body}", rule.level));
            }
        }
        if !self.pinned.is_empty() {
            lines.push("pinned:".to_string());
            for item in &self.pinned {
                lines.push(format!(
                    "- {} {} — {}",
                    item.kind,
                    item.slug,
                    one_line(&item.title)
                ));
            }
        }
        if self.unread {
            lines.insert(0, UNREAD_NOTE.to_string());
        }
        let head = self.head();
        let tail = self.tail();
        let reserved =
            head.chars().count() + tail.as_ref().map_or(0, |tail| tail.chars().count() + 1);
        let mut used = reserved + CUT_NOTE.chars().count() + 1;
        let mut body = String::new();
        for line in lines {
            let length = line.chars().count() + 1;
            if used + length > BUDGET {
                truncated = true;
                continue;
            }
            used += length;
            body.push('\n');
            body.push_str(&line);
        }
        if truncated {
            body.push('\n');
            body.push_str(CUT_NOTE);
        }
        let mut text = head + &body;
        if let Some(tail) = tail {
            text.push('\n');
            text.push_str(&tail);
        }
        Rendered { text, truncated }
    }

    pub fn json(&self) -> Value {
        let rendered = self.render();
        let ticket = match &self.focus {
            Focus::Ticket(resume) => Some(resume.ticket.slug.to_string()),
            Focus::Unbound(_) => None,
        };
        json!({
            "version": 1,
            "generated_at": chrono::Utc::now(),
            "project": self.project,
            "ticket": ticket,
            "rules": self.rules.iter().map(|rule| json!({
                "level": rule.level,
                "title": rule.title,
                "text": rule.text,
                "overrides": rule.overrides,
            })).collect::<Vec<_>>(),
            "pointers": self.pinned.iter().map(|item| json!({
                "kind": item.kind,
                "id": item.id,
                "slug": item.slug,
                "title": item.title,
            })).collect::<Vec<_>>(),
            "budget": {"chars": rendered.text.chars().count(), "limit": BUDGET, "truncated": rendered.truncated},
            "text": rendered.text,
        })
    }
}

pub fn show(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: Option<String>,
    rules: Vec<String>,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let directory = env::current_dir()?;
    let project = match project {
        Some(reference) => resolve_project(&folio, &reference)?,
        None => hook_project(&root, &folio, &directory)?.ok_or_else(|| {
            Failure::usage("no project: pass --project, or run `folio use PROJECT --here`")
        })?,
    };
    let context = Context::build(&folio, &root, &project, &directory, ticket, &rules)?;
    if output::is_json() {
        println!("{}", context.json());
    } else {
        println!("{}", context.render().text);
    }
    Ok(())
}

pub fn session_start(root: Option<PathBuf>, payload: &serde_json::Value) -> anyhow::Result<()> {
    let cwd = payload
        .get("cwd")
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from);
    let root = workspace_root(root.or(cwd.clone()))?;
    let folio = runtime::build(root.clone());
    let directory = match cwd.clone() {
        Some(cwd) => cwd,
        None => env::current_dir()?,
    };
    let Some(project) = hook_project(&root, &folio, &directory)? else {
        return Ok(());
    };
    let handed_off = match payload
        .get("session_id")
        .and_then(serde_json::Value::as_str)
    {
        Some(session) => {
            ticket_handed_off_by(session, &root, &folio, &project, &checkout_of(&directory))?
        }
        None => None,
    };
    let context = Context::build(&folio, &root, &project, &directory, handed_off, &[])?;
    if let Focus::Ticket(resume) = &context.focus {
        usage::resumed(&root, resume.ticket.id.as_str(), None);
    }
    print_session_context(&context.render().text);
    Ok(())
}

fn print_session_context(text: &str) {
    println!(
        "{}",
        serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "SessionStart",
                "additionalContext": text,
            }
        })
    );
}

fn unbound_hint(root: &Path, directory: &Path, tickets: &[Ticket]) -> anyhow::Result<String> {
    let root = fs::canonicalize(root)?;
    let workspace = if fs::canonicalize(directory)?.starts_with(&root) {
        String::new()
    } else {
        format!(" --root \"{}\"", root.display())
    };
    let mut hint =
        format!("folio: no ticket bound, run `folio{workspace} session start --ticket <slug>`");
    if !tickets.is_empty() {
        let slugs: Vec<String> = tickets
            .iter()
            .take(HINTED)
            .map(|ticket| ticket.slug.to_string())
            .collect();
        hint.push_str(&format!("; in progress: {}", slugs.join(", ")));
    }
    Ok(hint)
}
