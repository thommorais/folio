use chrono::{DateTime, Utc};

use crate::interview::InterviewQuestion;
use crate::{
    DomainError, DomainResult, Interview, InterviewAction, InterviewOption,
    InterviewRecommendation, InterviewStatus, InterviewTerm, QuestionStatus,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InterviewPatch {
    pub terms: Vec<InterviewTerm>,
    pub questions: Vec<QuestionPatch>,
    pub handled: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionPatch {
    pub id: String,
    pub round: Option<u32>,
    pub deps: Option<Vec<String>>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub options: Option<Vec<InterviewOption>>,
    pub recommendation: Option<InterviewRecommendation>,
    pub durable: Option<bool>,
    pub replies: Vec<String>,
}

impl QuestionPatch {
    fn rewrites(&self) -> bool {
        self.round.is_some()
            || self.deps.is_some()
            || self.title.is_some()
            || self.body.is_some()
            || self.options.is_some()
    }
}

impl Interview {
    pub fn patched(
        &self,
        patch: InterviewPatch,
        last_seq: u32,
        now: DateTime<Utc>,
    ) -> DomainResult<(Self, Vec<InterviewAction>)> {
        if self.status != InterviewStatus::Active {
            return Err(DomainError::Conflict(
                "interview is already closed".to_string(),
            ));
        }
        if patch == InterviewPatch::default() {
            return Err(DomainError::Required { field: "patch" });
        }
        let mut next = self.clone();
        let mut actions = Vec::new();
        for term in patch.terms {
            actions.push(InterviewAction::term(&term.term, &term.definition));
            match next.terms.iter_mut().find(|item| item.term == term.term) {
                Some(existing) => *existing = term,
                None => next.terms.push(term),
            }
        }
        for question in patch.questions {
            next.patch_question(question, &mut actions, now)?;
        }
        next.check_dependencies()?;
        if let Some(handled) = patch.handled {
            if handled < self.handled || handled > last_seq {
                return Err(DomainError::Invalid {
                    field: "agent.handled",
                    reason: format!("must be between {} and {last_seq}", self.handled),
                });
            }
            next.handled = handled;
        }
        next.updated_at = now;
        Ok((next, actions))
    }

    fn patch_question(
        &mut self,
        patch: QuestionPatch,
        actions: &mut Vec<InterviewAction>,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        let id = patch.id.trim().to_string();
        let rewrites = patch.rewrites();
        let round = self.latest_round();
        let position = self.questions.iter().position(|item| item.id == id);
        if let Some(position) = position {
            let current = &self.questions[position];
            if current.status != QuestionStatus::Open
                && (rewrites || patch.recommendation.is_some())
            {
                return Err(DomainError::Conflict(format!(
                    "question {id} is already {}; a patch can only reply to it",
                    current.status.as_str()
                )));
            }
            if rewrites {
                let mut updated = InterviewQuestion::create(
                    &id,
                    patch.round.unwrap_or(current.round),
                    patch.deps.unwrap_or_else(|| current.deps.clone()),
                    patch.title.unwrap_or_else(|| current.title.clone()),
                    patch.body.unwrap_or_else(|| current.body.clone()),
                    patch.options.unwrap_or_else(|| current.options.clone()),
                )?;
                updated.recommendation = current.recommendation.clone();
                updated.thread = current.thread.clone();
                updated.durable = current.durable;
                self.questions[position] = updated;
            }
        } else {
            let title = patch.title.ok_or_else(|| DomainError::Invalid {
                field: "questions",
                reason: format!("{id} is not a question yet; a new question needs a title"),
            })?;
            self.questions.push(InterviewQuestion::create(
                &id,
                patch.round.unwrap_or(round),
                patch.deps.unwrap_or_default(),
                title,
                patch.body.unwrap_or_default(),
                patch.options.unwrap_or_default(),
            )?);
        }
        if let Some(durable) = patch.durable
            && let Some(question) = self.questions.iter_mut().find(|item| item.id == id)
        {
            question.durable = durable;
        }
        if rewrites || patch.durable.is_some() {
            let title = self
                .questions
                .iter()
                .find(|item| item.id == id)
                .map(|item| item.title.clone())
                .unwrap_or_default();
            actions.push(InterviewAction::question(&id, title));
        }
        if let Some(recommendation) = patch.recommendation {
            actions.push(InterviewAction::recommend(
                &id,
                &recommendation.option,
                &recommendation.why,
            ));
            self.recommend(&id, recommendation.option, recommendation.why, now)?;
        }
        for reply in patch.replies {
            actions.push(InterviewAction::message(&id, "agent", &reply));
            self.add_message(&id, "agent", reply, now)?;
        }
        let question = self
            .questions
            .iter()
            .find(|item| item.id == id)
            .ok_or_else(|| DomainError::NotFound(format!("question {id}")))?;
        if let Some(recommendation) = &question.recommendation
            && !question
                .options
                .iter()
                .any(|item| item.key == recommendation.option)
        {
            return Err(DomainError::Invalid {
                field: "recommendation",
                reason: format!("{id} recommends an option that it does not have"),
            });
        }
        Ok(())
    }

    fn check_dependencies(&self) -> DomainResult<()> {
        for question in &self.questions {
            for dep in &question.deps {
                if !self.questions.iter().any(|item| &item.id == dep) {
                    return Err(DomainError::Invalid {
                        field: "deps",
                        reason: format!("unknown question {dep}"),
                    });
                }
            }
            let mut seen: Vec<&str> = Vec::new();
            let mut queue: Vec<&str> = question.deps.iter().map(String::as_str).collect();
            while let Some(id) = queue.pop() {
                if id == question.id {
                    return Err(DomainError::Invalid {
                        field: "deps",
                        reason: format!("{id} would wait on itself"),
                    });
                }
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id);
                queue.extend(
                    self.questions
                        .iter()
                        .filter(|item| item.id == id)
                        .flat_map(|item| item.deps.iter().map(String::as_str)),
                );
            }
        }
        Ok(())
    }
}
