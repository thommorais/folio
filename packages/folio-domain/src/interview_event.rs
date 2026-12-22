use chrono::{DateTime, Utc};

use crate::{DomainError, DomainResult, Id};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewAction {
    pub action: String,
    pub question_id: Option<String>,
    pub answer_kind: Option<String>,
    pub option: Option<String>,
    pub text: Option<String>,
    pub title: Option<String>,
}

impl InterviewAction {
    pub fn create(title: impl Into<String>) -> Self {
        Self {
            action: "create".to_string(),
            question_id: None,
            answer_kind: None,
            option: None,
            text: None,
            title: Some(title.into()),
        }
    }

    pub fn question(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            action: "question".to_string(),
            question_id: Some(id.into()),
            answer_kind: None,
            option: None,
            text: None,
            title: Some(title.into()),
        }
    }

    pub fn term(term: impl Into<String>, definition: impl Into<String>) -> Self {
        Self {
            action: "term".to_string(),
            question_id: None,
            answer_kind: None,
            option: None,
            text: Some(definition.into()),
            title: Some(term.into()),
        }
    }

    pub fn recommend(
        id: impl Into<String>,
        option: impl Into<String>,
        why: impl Into<String>,
    ) -> Self {
        Self {
            action: "recommend".to_string(),
            question_id: Some(id.into()),
            answer_kind: None,
            option: Some(option.into()),
            text: Some(why.into()),
            title: None,
        }
    }

    pub fn message(
        id: impl Into<String>,
        role: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
        Self {
            action: "message".to_string(),
            question_id: Some(id.into()),
            answer_kind: None,
            option: None,
            text: Some(body.into()),
            title: Some(role.into()),
        }
    }

    pub fn finish(answer: impl Into<String>) -> Self {
        Self {
            action: "finish".to_string(),
            question_id: None,
            answer_kind: None,
            option: None,
            text: Some(answer.into()),
            title: None,
        }
    }

    pub fn is_from_user(&self) -> bool {
        match self.action.as_str() {
            "answer" | "skip" => true,
            "message" => self.title.as_deref() == Some("user"),
            _ => false,
        }
    }

    pub fn answer(
        id: impl Into<String>,
        kind: impl Into<String>,
        option: Option<String>,
        text: Option<String>,
    ) -> Self {
        Self {
            action: "answer".to_string(),
            question_id: Some(id.into()),
            answer_kind: Some(kind.into()),
            option,
            text,
            title: None,
        }
    }

    pub fn skip(id: impl Into<String>) -> Self {
        Self {
            action: "skip".to_string(),
            question_id: Some(id.into()),
            answer_kind: None,
            option: None,
            text: None,
            title: None,
        }
    }

    pub fn complete() -> Self {
        Self {
            action: "complete".to_string(),
            question_id: None,
            answer_kind: None,
            option: None,
            text: None,
            title: None,
        }
    }

    pub fn validate(&self) -> DomainResult<()> {
        if self.action.trim().is_empty() {
            return Err(DomainError::Required { field: "action" });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewEvent {
    pub id: Id,
    pub project_id: Id,
    pub interview_id: Id,
    pub seq: u32,
    pub at: DateTime<Utc>,
    pub actions: Vec<InterviewAction>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl InterviewEvent {
    pub fn create(
        id: Id,
        project_id: Id,
        interview_id: Id,
        seq: u32,
        at: DateTime<Utc>,
        actions: Vec<InterviewAction>,
    ) -> DomainResult<Self> {
        if seq == 0 {
            return Err(DomainError::Invalid {
                field: "seq",
                reason: "event sequence starts at 1".to_string(),
            });
        }
        if actions.is_empty() {
            return Err(DomainError::Required { field: "actions" });
        }
        for action in &actions {
            action.validate()?;
        }
        Ok(Self {
            id,
            project_id,
            interview_id,
            seq,
            at,
            actions,
            created_at: at,
            updated_at: at,
        })
    }
}
