use folio_domain::{
    DomainError, DomainResult, Interview, InterviewAction, InterviewAnswer, InterviewEvent,
    InterviewStatus, InterviewTerm, Slug,
};

use crate::{Folio, InterviewFilter, NewAnswer, NewInterview, NewQuestion};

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
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, InterviewAction::create(&interview.topic))?;
        Ok(interview)
    }

    pub fn list_interviews(
        &self,
        project_ref: &str,
        filter: &InterviewFilter,
    ) -> DomainResult<Vec<Interview>> {
        let project = self.project(project_ref)?;
        let mut interviews = self.interviews.list(&project.id)?;
        if let Some(status) = filter.status {
            interviews.retain(|interview| interview.status == status);
        }
        interviews.sort_by_key(|interview| std::cmp::Reverse(interview.updated_at));
        Ok(interviews)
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
        self.interviews.put(&interview)?;
        if let Some(question) = interview.questions.last() {
            self.record_interview_event(
                &interview,
                InterviewAction::question(&question.id, &question.title),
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
        let action = InterviewAction {
            action: "term".to_string(),
            question_id: None,
            answer_kind: None,
            option: None,
            text: Some(term.definition.clone()),
            title: Some(term.term.clone()),
        };
        interview.add_term(term, self.clock.now())?;
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, action)?;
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
        let action = InterviewAction {
            action: "recommend".to_string(),
            question_id: Some(question_id.to_string()),
            answer_kind: None,
            option: Some(option.clone()),
            text: Some(why.clone()),
            title: None,
        };
        interview.recommend(question_id, option, why, self.clock.now())?;
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, action)?;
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
        let action = InterviewAction {
            action: "message".to_string(),
            question_id: Some(question_id.to_string()),
            answer_kind: None,
            option: None,
            text: Some(body.clone()),
            title: Some(role.clone()),
        };
        interview.add_message(question_id, role, body, self.clock.now())?;
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, action)?;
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
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, action)?;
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
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, InterviewAction::skip(question_id))?;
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
        self.interviews.put(&interview)?;
        self.record_interview_event(&interview, InterviewAction::complete())?;
        Ok(interview)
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
        action: InterviewAction,
    ) -> DomainResult<()> {
        let events = self
            .interview_events
            .list(&interview.project_id, &interview.id)?;
        let seq = events.iter().map(|event| event.seq).max().unwrap_or(0) + 1;
        let event = InterviewEvent::create(
            self.ids.next(),
            interview.project_id.clone(),
            interview.id.clone(),
            seq,
            self.clock.now(),
            vec![action],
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
