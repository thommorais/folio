use std::collections::BTreeMap;

use folio_domain::{
    DomainResult, Entry, EntryKind, HandoffOutcome, Project, Session, SessionEvent,
    SessionEventKind, Ticket,
};

use crate::capture::truncate;
use crate::{Folio, NewEntry, Resume};

impl Folio {
    pub fn record_session_summary(
        &self,
        project: &Project,
        ticket: &Ticket,
        session: &Session,
        events: &[SessionEvent],
        kind: EntryKind,
        outcome: Option<HandoffOutcome>,
    ) -> DomainResult<Entry> {
        let resume = self.resume(project.slug.as_str(), ticket.slug.as_str())?;
        let body = summary_of(session, events, &resume);
        let mut meta = BTreeMap::new();
        meta.insert("source".to_string(), "capture".to_string());
        meta.insert("agent".to_string(), session.agent.clone());
        meta.insert("session".to_string(), session.source_session_id.clone());
        meta.insert("draft".to_string(), "true".to_string());
        if !session.model.is_empty() {
            meta.insert("model".to_string(), session.model.clone());
        }
        let existing = self
            .entries_for_ticket(project.slug.as_str(), ticket.slug.as_str(), kind)?
            .into_iter()
            .find(|entry| {
                let captured = entry.meta.get("source").is_some_and(|by| by == "capture");
                entry.meta.get("session") == Some(&session.source_session_id)
                    && (!captured || entry.meta.get("agent") == Some(&session.agent))
            });
        match existing {
            Some(entry) => self.replace_entry(project.slug.as_str(), entry.id.as_str(), body, meta),
            None => self.write_entry(NewEntry {
                origin: Default::default(),
                project: project.slug.to_string(),
                kind,
                ticket: Some(ticket.slug.to_string()),
                plan: None,
                title: None,
                slug: None,
                body,
                tags: vec!["capture".to_string()],
                outcome,
                meta,
            }),
        }
    }
}

fn summary_of(session: &Session, events: &[SessionEvent], resume: &Resume) -> String {
    let mut tools: BTreeMap<String, usize> = BTreeMap::new();
    let mut files: Vec<String> = Vec::new();
    let mut messages: Vec<String> = Vec::new();
    let mut prompt = String::new();
    for event in events {
        let payload: serde_json::Value =
            serde_json::from_str(&event.payload).unwrap_or(serde_json::Value::Null);
        match event.kind {
            SessionEventKind::ToolCall => {
                if let Some(name) = payload.get("name").and_then(serde_json::Value::as_str) {
                    *tools.entry(name.to_string()).or_insert(0) += 1;
                }
            }
            SessionEventKind::FileChange => {
                if let Some(path) = payload.get("path").and_then(serde_json::Value::as_str)
                    && !files.iter().any(|value| value == path)
                {
                    files.push(path.to_string());
                }
            }
            SessionEventKind::Message => {
                if let Some(text) = payload.get("text").and_then(serde_json::Value::as_str)
                    && !text.trim().is_empty()
                {
                    messages.push(text.to_string());
                }
            }
            SessionEventKind::TurnStart => {
                if prompt.is_empty()
                    && let Some(text) = payload.get("prompt").and_then(serde_json::Value::as_str)
                {
                    prompt = text.to_string();
                }
            }
            _ => {}
        }
    }
    let mut body = String::new();
    body.push_str(
        "## Session
",
    );
    body.push_str(&format!(
        "- {} · {} · {} events\n",
        session.source_session_id, session.agent, session.event_count
    ));
    if !session.git_branch.is_empty() {
        body.push_str(&format!("- branch: {}\n", session.git_branch));
    }
    if let Some(ended) = session.ended_at {
        body.push_str(&format!(
            "- {} → {}\n",
            session.started_at.format("%Y-%m-%d %H:%M"),
            ended.format("%H:%M")
        ));
    }
    if !prompt.is_empty() {
        body.push_str(&format!("- prompt: {}\n", truncate(&prompt, 500)));
    }
    body.push_str("\n## Work\n");
    if !tools.is_empty() {
        let tools = tools
            .iter()
            .map(|(name, count)| format!("{name} ×{count}"))
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&format!("- tools: {tools}\n"));
    }
    if !files.is_empty() {
        body.push_str("- files:\n");
        for file in files.iter().take(10) {
            body.push_str(&format!("  - {file}\n"));
        }
    }
    for message in messages.iter().rev().take(3).rev() {
        body.push_str(&format!("- {}\n", truncate(message, 800)));
    }
    body.push_str("\n## Next\n");
    if resume.open_children.is_empty() {
        body.push_str("- no open children\n");
    } else {
        for child in resume.open_children.iter().take(5) {
            body.push_str(&format!("- {} — {}\n", child.slug, child.status.as_str()));
        }
    }
    body.push_str(&format!(
        "\n_Session source: {} · draft, edit before relying on it._\n",
        session.source_session_id
    ));
    body
}
