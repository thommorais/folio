use folio_domain::{
    Decision, DomainError, DomainResult, Interview, InterviewAction, InterviewAnswer,
    InterviewEvent, InterviewPatch, InterviewStatus, InterviewTerm, QuestionStatus, Slug, Ticket,
};

use crate::decisions::interview_decision;
use crate::{Folio, InterviewFilter, NewAnswer, NewInterview, NewQuestion};

#[derive(Clone, Debug)]
pub struct PendingInterview {
    pub handled: u32,
    pub events: Vec<InterviewEvent>,
}

#[derive(Clone, Debug)]
pub struct FinishedInterview {
    pub interview: Interview,
    pub ticket: Ticket,
    pub decisions: Vec<Decision>,
}

impl Folio {
    pub fn create_interview(
        &self,
        project_ref: &str,
        input: NewInterview,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let base = Slug::from_title(&input.topic)?;
        let slug = self.unique_interview_slug(&project, base)?;
        let issue_id = match input.issue.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let now = self.clock.now();
        let mut interview = Interview::create(
            self.ids.next(),
            project.id,
            slug,
            input.topic,
            issue_id,
            input.created_by,
            now,
        )?;
        interview.terms = input.terms;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![InterviewAction::create(&interview.topic)])?;
        Ok(interview)
    }

    pub fn list_interviews(
        &self,
        project_ref: &str,
        filter: &InterviewFilter,
    ) -> DomainResult<Vec<Interview>> {
        let project = self.project(project_ref)?;
        let mut interviews = self.interviews.list(&project.id)?;
        interviews.retain(|interview| filter.archived.keeps(&interview.audit));
        if let Some(status) = filter.status {
            interviews.retain(|interview| interview.status == status);
        }
        interviews.sort_by_key(|interview| std::cmp::Reverse(interview.updated_at));
        Ok(interviews)
    }

    pub fn set_interview_archived(
        &self,
        project_ref: &str,
        interview_ref: &str,
        archived: bool,
    ) -> DomainResult<Interview> {
        let mut interview = self.get_interview(project_ref, interview_ref)?;
        crate::set_archived(&mut interview, archived, &self.actor, self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        Ok(interview)
    }

    pub fn get_interview(&self, project_ref: &str, interview_ref: &str) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        self.interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))
    }

    pub fn add_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        input: NewQuestion,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        interview.add_question(
            input.title,
            input.body,
            input.options,
            input.deps,
            input.round,
            self.clock.now(),
        )?;
        self.interviews.put(self.stamped(&mut interview))?;
        if let Some(question) = interview.questions.last() {
            self.record_interview_event(
                &interview,
                vec![InterviewAction::question(&question.id, &question.title)],
            )?;
        }
        Ok(interview)
    }

    pub fn add_interview_term(
        &self,
        project_ref: &str,
        interview_ref: &str,
        term: InterviewTerm,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        let action = InterviewAction::term(&term.term, &term.definition);
        interview.add_term(term, self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![action])?;
        Ok(interview)
    }

    pub fn recommend_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        option: String,
        why: String,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        let action = InterviewAction::recommend(question_id, &option, &why);
        interview.recommend(question_id, option, why, self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![action])?;
        Ok(interview)
    }

    pub fn add_interview_message(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        role: String,
        body: String,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        let action = InterviewAction::message(question_id, &role, &body);
        interview.add_message(question_id, role, body, self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![action])?;
        Ok(interview)
    }

    pub fn answer_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        input: NewAnswer,
    ) -> DomainResult<Interview> {
        let answer = match (input.option, input.text) {
            (Some(option), None) => InterviewAnswer::option(option),
            (None, Some(text)) => InterviewAnswer::text(text)?,
            (Some(_), Some(_)) => {
                return Err(DomainError::Conflict(
                    "answer with an option or text, not both".to_string(),
                ));
            }
            (None, None) => return Err(DomainError::Required { field: "answer" }),
        };
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        let action = InterviewAction::answer(
            question_id,
            answer.kind.as_str(),
            answer.option.clone(),
            answer.text.clone(),
        );
        interview.answer(question_id, answer, self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![action])?;
        Ok(interview)
    }

    pub fn skip_question(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        interview.skip(question_id, self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![InterviewAction::skip(question_id)])?;
        Ok(interview)
    }

    pub fn complete_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
    ) -> DomainResult<Interview> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let mut interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        interview.complete(self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![InterviewAction::complete()])?;
        Ok(interview)
    }

    pub fn pending_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
    ) -> DomainResult<PendingInterview> {
        let interview = self.active_interview(project_ref, interview_ref)?;
        let mut events = self
            .interview_events
            .list(&interview.project_id, &interview.id)?;
        events.retain(|event| {
            event.seq > interview.handled && event.actions.iter().any(InterviewAction::is_from_user)
        });
        events.sort_by_key(|event| event.seq);
        Ok(PendingInterview {
            handled: interview.handled,
            events,
        })
    }

    pub fn patch_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
        patch: InterviewPatch,
    ) -> DomainResult<Interview> {
        let interview = self.active_interview(project_ref, interview_ref)?;
        let last_seq = self.last_interview_seq(&interview)?;
        let (mut next, actions) = interview.patched(patch, last_seq, self.clock.now())?;
        self.interviews.put(self.stamped(&mut next))?;
        if !actions.is_empty() {
            self.record_interview_event(&next, actions)?;
        }
        Ok(next)
    }

    pub fn finish_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
        answer: &str,
        doc: &str,
        created_by: &str,
    ) -> DomainResult<FinishedInterview> {
        let mut interview = self.active_interview(project_ref, interview_ref)?;
        if interview.questions.is_empty() {
            return Err(DomainError::Conflict(
                "the interview has no questions yet".to_string(),
            ));
        }
        if let Some(question) = interview
            .questions
            .iter()
            .find(|question| question.status == QuestionStatus::Open)
        {
            return Err(DomainError::Conflict(format!(
                "question {} is still open; answer or skip it first",
                question.id
            )));
        }
        if doc.trim().is_empty() {
            return Err(DomainError::Required { field: "doc" });
        }
        let ticket = interview.issue_id.clone().ok_or_else(|| {
            DomainError::Conflict("the interview has no ticket to resolve".to_string())
        })?;
        let decided = self.decisions.list(&interview.project_id)?;
        let proposals = interview
            .questions
            .iter()
            .filter(|question| question.durable && question.status == QuestionStatus::Answered)
            .filter(|question| {
                !decided.iter().any(|decision| {
                    decision.interview_id.as_deref() == Some(interview.id.as_str())
                        && decision.question_id == question.id
                })
            })
            .map(|question| interview_decision(&interview, question, created_by))
            .collect::<DomainResult<Vec<_>>>()?;

        let ticket = self.resolve_ticket(project_ref, ticket.as_str(), answer, Some(doc))?;
        let decisions = proposals
            .into_iter()
            .map(|proposal| self.create_decision(project_ref, proposal))
            .collect::<DomainResult<Vec<_>>>()?;
        interview.handled = self.last_interview_seq(&interview)?;
        interview.complete(self.clock.now())?;
        self.interviews.put(self.stamped(&mut interview))?;
        self.record_interview_event(&interview, vec![InterviewAction::finish(answer.trim())])?;
        Ok(FinishedInterview {
            interview,
            ticket,
            decisions,
        })
    }

    fn active_interview(&self, project_ref: &str, interview_ref: &str) -> DomainResult<Interview> {
        let interview = self.get_interview(project_ref, interview_ref)?;
        if interview.status != InterviewStatus::Active {
            return Err(DomainError::Conflict(format!(
                "interview {} is {}",
                interview.slug,
                interview.status.as_str()
            )));
        }
        Ok(interview)
    }

    fn last_interview_seq(&self, interview: &Interview) -> DomainResult<u32> {
        Ok(self
            .interview_events
            .list(&interview.project_id, &interview.id)?
            .iter()
            .map(|event| event.seq)
            .max()
            .unwrap_or(0))
    }

    pub fn list_interview_events(
        &self,
        project_ref: &str,
        interview_ref: &str,
    ) -> DomainResult<Vec<InterviewEvent>> {
        let interview = self.get_interview(project_ref, interview_ref)?;
        let mut events = self
            .interview_events
            .list(&interview.project_id, &interview.id)?;
        events.sort_by_key(|event| event.seq);
        Ok(events)
    }

    pub fn interview_statuses(&self) -> &'static [InterviewStatus] {
        &InterviewStatus::ALL
    }

    fn record_interview_event(
        &self,
        interview: &Interview,
        actions: Vec<InterviewAction>,
    ) -> DomainResult<()> {
        let seq = self.last_interview_seq(interview)? + 1;
        let event = InterviewEvent::create(
            self.ids.next(),
            interview.project_id.clone(),
            interview.id.clone(),
            seq,
            self.clock.now(),
            actions,
        )?;
        self.interview_events.put(&event)
    }

    fn unique_interview_slug(
        &self,
        project: &folio_domain::Project,
        base: Slug,
    ) -> DomainResult<Slug> {
        let existing = self.interviews.list(&project.id)?;
        let mut candidate = base.clone();
        let mut suffix = 2;
        while existing.iter().any(|interview| interview.slug == candidate) {
            candidate = Slug::parse(&format!("{}-{suffix}", base.as_str()))?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate interview slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }
}
