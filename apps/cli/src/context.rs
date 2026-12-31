use folio_application::{Pinned, Resume, Rule};
use folio_domain::HandoffOutcome;
use serde_json::{Value, json};

pub const BUDGET: usize = 4_800;
const RULE_CHARS: usize = 400;
const STATE_CHARS: usize = 300;
const CHILDREN: usize = 5;
const CUT_NOTE: &str = "(cut to fit: run folio context --json for all rules and pins)";
const UNREAD_NOTE: &str = "(rules or pins could not be read: run folio doctor)";

pub enum Focus<'a> {
    Ticket(&'a Resume),
    Unbound(String),
}

pub struct Context<'a> {
    pub project: &'a str,
    pub focus: Focus<'a>,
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

impl Context<'_> {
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
