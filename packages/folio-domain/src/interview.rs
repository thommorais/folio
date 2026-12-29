use chrono::{DateTime, Utc};

use crate::audit::Audit;
use crate::project::{normalize_optional, normalize_text};
use crate::{DomainError, DomainResult, Id, Slug};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterviewStatus {
    Active,
    Completed,
    Abandoned,
}

impl InterviewStatus {
    pub const ALL: [InterviewStatus; 3] = [
        InterviewStatus::Active,
        InterviewStatus::Completed,
        InterviewStatus::Abandoned,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            InterviewStatus::Active => "active",
            InterviewStatus::Completed => "completed",
            InterviewStatus::Abandoned => "abandoned",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "active" => Ok(InterviewStatus::Active),
            "completed" => Ok(InterviewStatus::Completed),
            "abandoned" => Ok(InterviewStatus::Abandoned),
            other => Err(DomainError::Invalid {
                field: "interview_status",
                reason: format!("unknown interview status {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuestionStatus {
    Open,
    Answered,
    Skipped,
}

impl QuestionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            QuestionStatus::Open => "open",
            QuestionStatus::Answered => "answered",
            QuestionStatus::Skipped => "skipped",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "open" => Ok(QuestionStatus::Open),
            "answered" => Ok(QuestionStatus::Answered),
            "skipped" => Ok(QuestionStatus::Skipped),
            other => Err(DomainError::Invalid {
                field: "question_status",
                reason: format!("unknown question status {other}"),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnswerKind {
    Option,
    Text,
    Accept,
}

impl AnswerKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AnswerKind::Option => "option",
            AnswerKind::Text => "text",
            AnswerKind::Accept => "accept",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "option" => Ok(AnswerKind::Option),
            "text" => Ok(AnswerKind::Text),
            "accept" => Ok(AnswerKind::Accept),
            other => Err(DomainError::Invalid {
                field: "answer_kind",
                reason: format!("unknown answer kind {other}"),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewTerm {
    pub term: String,
    pub definition: String,
    pub avoid: Vec<String>,
}

impl InterviewTerm {
    pub fn create(
        term: impl Into<String>,
        definition: impl Into<String>,
        avoid: Vec<String>,
    ) -> DomainResult<Self> {
        Ok(Self {
            term: normalize_text(term.into(), "term", 200)?,
            definition: normalize_text(definition.into(), "term definition", 4000)?,
            avoid: normalize_list(avoid, "term synonyms")?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewOption {
    pub key: String,
    pub text: String,
}

impl InterviewOption {
    pub fn create(key: impl Into<String>, text: impl Into<String>) -> DomainResult<Self> {
        Ok(Self {
            key: normalize_text(key.into(), "option key", 40)?,
            text: normalize_text(text.into(), "option text", 4000)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewRecommendation {
    pub option: String,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewAnswer {
    pub kind: AnswerKind,
    pub option: Option<String>,
    pub text: Option<String>,
}

impl InterviewAnswer {
    pub fn option(option: impl Into<String>) -> Self {
        Self {
            kind: AnswerKind::Option,
            option: Some(option.into()),
            text: None,
        }
    }

    pub fn text(text: impl Into<String>) -> DomainResult<Self> {
        Ok(Self {
            kind: AnswerKind::Text,
            option: None,
            text: Some(normalize_text(text.into(), "answer", 20_000)?),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewMessage {
    pub role: String,
    pub body: String,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterviewQuestion {
    pub id: String,
    pub round: u32,
    pub deps: Vec<String>,
    pub title: String,
    pub body: String,
    pub options: Vec<InterviewOption>,
    pub recommendation: Option<InterviewRecommendation>,
    pub durable: bool,
    pub status: QuestionStatus,
    pub answer: Option<InterviewAnswer>,
    pub thread: Vec<InterviewMessage>,
}

impl InterviewQuestion {
    pub fn create(
        id: impl Into<String>,
        round: u32,
        deps: Vec<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        options: Vec<InterviewOption>,
    ) -> DomainResult<Self> {
        let question = Self {
            id: normalize_text(id.into(), "question id", 40)?,
            round: round.max(1),
            deps: normalize_list(deps, "question dependencies")?,
            title: normalize_text(title.into(), "question title", 400)?,
            body: normalize_optional(body.into(), "question body", 20_000)?,
            options,
            recommendation: None,
            durable: false,
            status: QuestionStatus::Open,
            answer: None,
            thread: Vec::new(),
        };
        question.validate()?;
        Ok(question)
    }

    pub fn validate(&self) -> DomainResult<()> {
        normalize_text(self.title.clone(), "question title", 400)?;
        let mut keys = Vec::new();
        for option in &self.options {
            if keys.contains(&option.key) {
                return Err(DomainError::Conflict(format!(
                    "duplicate option key {}",
                    option.key
                )));
            }
            keys.push(option.key.clone());
        }
        if let Some(option) = self
            .answer
            .as_ref()
            .and_then(|answer| answer.option.as_ref())
            && !keys.contains(option)
        {
            return Err(DomainError::Invalid {
                field: "answer",
                reason: format!("unknown option {option}"),
            });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interview {
    pub id: Id,
    pub project_id: Id,
    pub slug: Slug,
    pub topic: String,
    pub status: InterviewStatus,
    pub issue_id: Option<Id>,
    pub terms: Vec<InterviewTerm>,
    pub questions: Vec<InterviewQuestion>,
    pub handled: u32,
    pub created_by: String,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit: Audit,
}

impl Interview {
    pub fn set_issue(&mut self, issue_id: Option<Id>, now: DateTime<Utc>) {
        self.issue_id = issue_id;
        self.updated_at = now;
    }

    pub fn create(
        id: Id,
        project_id: Id,
        slug: Slug,
        topic: impl Into<String>,
        issue_id: Option<Id>,
        created_by: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        Ok(Self {
            id,
            project_id,
            slug,
            topic: normalize_text(topic.into(), "topic", 400)?,
            status: InterviewStatus::Active,
            issue_id,
            terms: Vec::new(),
            questions: Vec::new(),
            handled: 0,
            created_by: created_by.into(),
            finished_at: None,
            created_at: now,
            updated_at: now,
            audit: Audit::default(),
        })
    }

    pub fn add_question(
        &mut self,
        title: impl Into<String>,
        body: impl Into<String>,
        options: Vec<InterviewOption>,
        deps: Vec<String>,
        round: Option<u32>,
        now: DateTime<Utc>,
    ) -> DomainResult<&InterviewQuestion> {
        if self.status != InterviewStatus::Active {
            return Err(DomainError::Conflict(
                "cannot add questions to a closed interview".to_string(),
            ));
        }
        for dep in &deps {
            if !self.questions.iter().any(|question| &question.id == dep) {
                return Err(DomainError::Invalid {
                    field: "deps",
                    reason: format!("unknown question {dep}"),
                });
            }
        }
        let mut next = self.questions.len() + 1;
        while self
            .questions
            .iter()
            .any(|question| question.id == format!("q{next}"))
        {
            next += 1;
        }
        let id = format!("q{next}");
        let round = round.unwrap_or_else(|| self.latest_round());
        let question = InterviewQuestion::create(id, round, deps, title, body, options)?;
        self.questions.push(question);
        self.updated_at = now;
        Ok(self.questions.last().expect("question was just pushed"))
    }

    pub fn answer(
        &mut self,
        question_id: &str,
        answer: InterviewAnswer,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.ensure_active()?;
        let question = self
            .questions
            .iter_mut()
            .find(|question| question.id == question_id)
            .ok_or_else(|| DomainError::NotFound(format!("question {question_id}")))?;
        if question.status != QuestionStatus::Open {
            return Err(DomainError::Conflict(format!(
                "question {question_id} is already {}",
                question.status.as_str()
            )));
        }
        if let Some(option) = &answer.option
            && !question.options.iter().any(|item| &item.key == option)
        {
            return Err(DomainError::Invalid {
                field: "answer",
                reason: format!("unknown option {option}"),
            });
        }
        question.answer = Some(answer);
        question.status = QuestionStatus::Answered;
        self.updated_at = now;
        Ok(())
    }

    pub fn add_term(&mut self, term: InterviewTerm, now: DateTime<Utc>) -> DomainResult<()> {
        self.ensure_active()?;
        if self.terms.iter().any(|item| item.term == term.term) {
            return Err(DomainError::Conflict(format!(
                "term {} already exists",
                term.term
            )));
        }
        self.terms.push(term);
        self.updated_at = now;
        Ok(())
    }

    pub fn recommend(
        &mut self,
        question_id: &str,
        option: impl Into<String>,
        why: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.ensure_active()?;
        let option = option.into();
        let why = normalize_optional(why.into(), "recommendation", 20_000)?;
        let question = self
            .questions
            .iter_mut()
            .find(|question| question.id == question_id)
            .ok_or_else(|| DomainError::NotFound(format!("question {question_id}")))?;
        if !question.options.iter().any(|item| item.key == option) {
            return Err(DomainError::Invalid {
                field: "recommendation",
                reason: format!("unknown option {option}"),
            });
        }
        question.recommendation = Some(InterviewRecommendation { option, why });
        self.updated_at = now;
        Ok(())
    }

    pub fn add_message(
        &mut self,
        question_id: &str,
        role: impl Into<String>,
        body: impl Into<String>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        self.ensure_active()?;
        let role = normalize_text(role.into(), "message role", 40)?;
        let body = normalize_text(body.into(), "message body", 20_000)?;
        let question = self
            .questions
            .iter_mut()
            .find(|question| question.id == question_id)
            .ok_or_else(|| DomainError::NotFound(format!("question {question_id}")))?;
        question.thread.push(InterviewMessage {
            role,
            body,
            at: now,
        });
        self.updated_at = now;
        Ok(())
    }

    pub fn skip(&mut self, question_id: &str, now: DateTime<Utc>) -> DomainResult<()> {
        self.ensure_active()?;
        let question = self
            .questions
            .iter_mut()
            .find(|question| question.id == question_id)
            .ok_or_else(|| DomainError::NotFound(format!("question {question_id}")))?;
        if question.status != QuestionStatus::Open {
            return Err(DomainError::Conflict(format!(
                "question {question_id} is already {}",
                question.status.as_str()
            )));
        }
        question.status = QuestionStatus::Skipped;
        self.updated_at = now;
        Ok(())
    }

    pub fn complete(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        self.ensure_active()?;
        self.status = InterviewStatus::Completed;
        self.finished_at = Some(now);
        self.updated_at = now;
        Ok(())
    }

    pub(crate) fn ensure_active(&self) -> DomainResult<()> {
        if self.status == InterviewStatus::Active {
            return Ok(());
        }
        Err(DomainError::Conflict(
            "interview is already closed".to_string(),
        ))
    }

    pub(crate) fn latest_round(&self) -> u32 {
        self.questions
            .iter()
            .map(|question| question.round)
            .max()
            .unwrap_or(1)
    }

    pub fn open_questions(&self) -> usize {
        self.questions
            .iter()
            .filter(|question| question.status == QuestionStatus::Open)
            .count()
    }
}

fn normalize_list(values: Vec<String>, field: &'static str) -> DomainResult<Vec<String>> {
    let mut out = Vec::new();
    for value in values {
        let value = value.trim().to_string();
        if value.is_empty() {
            continue;
        }
        if value.chars().count() > 4000 {
            return Err(DomainError::TooLong { field, max: 4000 });
        }
        if !out.contains(&value) {
            out.push(value);
        }
    }
    if out.len() > 100 {
        return Err(DomainError::TooLong { field, max: 100 });
    }
    Ok(out)
}

crate::audited!(Interview);
