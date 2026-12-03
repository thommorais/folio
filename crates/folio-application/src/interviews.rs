use folio_domain::{DomainError, DomainResult, Interview, InterviewAnswer, InterviewStatus, Slug};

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
        interview.answer(question_id, answer, self.clock.now())?;
        self.interviews.put(&interview)?;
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
        Ok(interview)
    }

    pub fn interview_statuses(&self) -> &'static [InterviewStatus] {
        &InterviewStatus::ALL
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
