use std::collections::BTreeMap;

use folio_domain::audit::Archived;
use folio_domain::session::CaptureLevel;
use folio_domain::{
    DomainError, DomainResult, Entry, EntryKind, EntrySource, HandoffOutcome, Project, Provenance,
    Session, SessionEvent, SessionEventKind, Status, Ticket, find_session,
};

use crate::transcript::truncate;
use crate::{Folio, NewEntry, Resume};

pub enum Choice {
    Found(Box<Ticket>),
    Several(Vec<Ticket>),
    Nothing,
}

impl Choice {
    pub fn found(self) -> Option<Ticket> {
        match self {
            Self::Found(ticket) => Some(*ticket),
            Self::Several(_) | Self::Nothing => None,
        }
    }
}

pub struct CapturedSession {
    pub session: Session,
    pub capture: CaptureLevel,
}

impl CapturedSession {
    fn new(session: Session, handoffs: &[Entry]) -> Self {
        Self {
            capture: session.capture_level_beside(handoffs),
            session,
        }
    }
}

impl Folio {
    pub fn choose_ticket(
        &self,
        project: &Project,
        named: Option<&str>,
        branch: &str,
    ) -> DomainResult<Choice> {
        if let Some(reference) = named {
            let ticket = self.ticket(project, reference)?;
            return Ok(Choice::Found(Box::new(ticket)));
        }
        let tickets = self.tickets.list(&project.id)?;
        let slug = branch
            .strip_prefix("feat/")
            .or_else(|| branch.split('/').next())
            .unwrap_or(branch);
        if let Some(ticket) = tickets.iter().find(|ticket| ticket.slug.as_str() == slug) {
            return Ok(Choice::Found(Box::new(ticket.clone())));
        }
        let mut in_progress: Vec<Ticket> = tickets
            .into_iter()
            .filter(|ticket| ticket.status == Status::InProgress)
            .collect();
        Ok(match in_progress.len() {
            0 => Choice::Nothing,
            1 => Choice::Found(Box::new(in_progress.remove(0))),
            _ => Choice::Several(in_progress),
        })
    }

    pub fn list_sessions(&self, project: &Project) -> DomainResult<Vec<Session>> {
        let mut sessions = self.sessions.list(&project.id)?;
        sessions.sort_by_key(|session| std::cmp::Reverse(session.started_at));
        Ok(sessions)
    }

    pub fn session(&self, project: &Project, reference: &str) -> DomainResult<Session> {
        find_session(self.sessions.list(&project.id)?, reference)
    }

    pub fn with_capture_levels(
        &self,
        project: &Project,
        sessions: Vec<Session>,
    ) -> DomainResult<Vec<CapturedSession>> {
        let handoffs = self.handoffs_beside(project, &sessions)?;
        Ok(sessions
            .into_iter()
            .map(|session| CapturedSession::new(session, &handoffs))
            .collect())
    }

    pub fn with_capture_level(
        &self,
        project: &Project,
        session: Session,
    ) -> DomainResult<CapturedSession> {
        let handoffs = self.handoffs_beside(project, std::slice::from_ref(&session))?;
        Ok(CapturedSession::new(session, &handoffs))
    }

    fn handoffs_beside(&self, project: &Project, sessions: &[Session]) -> DomainResult<Vec<Entry>> {
        if sessions
            .iter()
            .all(|session| session.capture_level() != CaptureLevel::None)
        {
            return Ok(Vec::new());
        }
        self.list_handoffs(project.slug.as_str(), true, Archived::Include)
    }

    pub fn captured_session(
        &self,
        project: &Project,
        agent: &str,
        source_session_id: &str,
    ) -> DomainResult<Option<Session>> {
        self.sessions
            .by_source(&project.id, agent, source_session_id)
    }

    pub fn session_blob(&self, session: &Session, blob: &str) -> DomainResult<Vec<u8>> {
        self.blobs.get_blob(session, blob)
    }

    pub fn events_of(&self, session: &Session) -> DomainResult<Vec<SessionEvent>> {
        self.session_events.list(session)
    }

    pub fn attach_session(
        &self,
        project: &Project,
        reference: &str,
        ticket: &str,
    ) -> DomainResult<Session> {
        let mut session = self.session(project, reference)?;
        let ticket = self.ticket(project, ticket)?;
        session.attach(ticket.id, self.clock.now());
        self.sessions.put(&session)?;
        Ok(session)
    }

    pub fn summarize_session(
        &self,
        project: &Project,
        reference: &str,
        kind: EntryKind,
        outcome: Option<HandoffOutcome>,
    ) -> DomainResult<Entry> {
        let session = self.session(project, reference)?;
        let ticket = session.ticket_id.as_ref().ok_or(DomainError::Invalid {
            field: "session ticket",
            reason: "attach the session to a ticket first".to_string(),
        })?;
        let ticket = self.ticket(project, ticket.as_str())?;
        let events = self.events_of(&session)?;
        let resume = self.resume(project.slug.as_str(), ticket.slug.as_str())?;
        let body = summary_of(&session, &events, &resume);
        let mut provenance = Provenance::new(EntrySource::Capture);
        provenance.set_agent(&session.agent);
        provenance.set_session(&session.source_session_id);
        provenance.mark_draft();
        if !session.model.is_empty() {
            provenance.set_model(&session.model);
        }
        if let Some(outcome) = outcome {
            provenance.set_outcome(outcome);
        }
        let meta = provenance.into();
        let existing = self
            .entries_for_ticket(project.slug.as_str(), ticket.slug.as_str(), kind)?
            .into_iter()
            .find(|entry| {
                entry.is_draft()
                    && entry.agent() == Some(&session.agent)
                    && entry.comes_from(EntrySource::Capture, &session.source_session_id)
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
