use folio_domain::{
    Decision, DecisionContent, DecisionOption, DecisionStatus, DomainError, DomainResult,
    Interview, InterviewQuestion, Slug,
};

use crate::{DecisionFilter, Folio, NewDecision};

impl Folio {
    pub fn create_decision(&self, project_ref: &str, input: NewDecision) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let existing = self.decisions.list(&project.id)?;
        let number = existing
            .iter()
            .map(|decision| decision.number)
            .max()
            .unwrap_or(0)
            + 1;
        let base = match input.slug {
            Some(value) => Slug::parse(&value)?,
            None => Slug::from_title(&input.content.title)?,
        };
        let slug = self.unique_decision_slug(&project, base)?;
        let issue_id = match input.issue.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let supersedes = match input.supersedes {
            Some(number) => Some(self.decision(&project, number)?.id),
            None => None,
        };
        let now = self.clock.now();
        let mut decision = Decision::create(
            self.ids.next(),
            project.id,
            number,
            slug,
            input.content,
            issue_id,
            input.interview_id,
            input.question_id,
            supersedes,
            input.created_by,
            now,
        )?;
        self.decisions.put(self.stamped(&mut decision))?;
        Ok(decision)
    }

    pub fn create_decision_from_interview(
        &self,
        project_ref: &str,
        interview_ref: &str,
        question_id: &str,
        created_by: impl Into<String>,
    ) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let slug = Slug::parse(interview_ref)?;
        let interview = self
            .interviews
            .by_slug(&project.id, &slug)?
            .ok_or_else(|| DomainError::NotFound(format!("interview {interview_ref}")))?;
        let question = interview
            .questions
            .iter()
            .find(|question| question.id == question_id)
            .ok_or_else(|| DomainError::NotFound(format!("question {question_id}")))?;
        if question.status != folio_domain::QuestionStatus::Answered {
            return Err(DomainError::Conflict(format!(
                "question {question_id} is {}",
                question.status.as_str()
            )));
        }
        if self.decisions.list(&project.id)?.iter().any(|decision| {
            decision.interview_id.as_deref() == Some(interview.id.as_str())
                && decision.question_id == question_id
        }) {
            return Err(DomainError::Conflict(format!(
                "question {question_id} already has a decision"
            )));
        }
        self.create_decision(
            project_ref,
            interview_decision(&interview, question, created_by)?,
        )
    }

    pub fn list_decisions(
        &self,
        project_ref: &str,
        filter: &DecisionFilter,
    ) -> DomainResult<Vec<Decision>> {
        let project = self.project(project_ref)?;
        let mut decisions = self.decisions.list(&project.id)?;
        decisions.retain(|decision| filter.archived.keeps(&decision.audit));
        if let Some(status) = filter.status {
            decisions.retain(|decision| decision.status == status);
        }
        if let Some(query) = &filter.query {
            let needle = query.to_lowercase();
            decisions.retain(|decision| decision.content.title.to_lowercase().contains(&needle));
        }
        decisions.sort_by_key(|decision| decision.number);
        Ok(decisions)
    }

    pub fn decision_versions(&self, project_ref: &str, number: u32) -> DomainResult<Vec<Decision>> {
        let project = self.project(project_ref)?;
        let decision = self.decision(&project, number)?;
        let mut versions = self.decisions.versions(&project.id, decision.number)?;
        versions.sort_by_key(|version| version.version);
        Ok(versions)
    }

    pub fn get_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        self.decision(&project, number)
    }

    pub fn set_decision_archived(
        &self,
        project_ref: &str,
        number: u32,
        archived: bool,
    ) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        crate::set_archived(&mut decision, archived, &self.actor, self.clock.now())?;
        self.decisions.put(self.stamped(&mut decision))?;
        Ok(decision)
    }

    pub fn accept_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.accept(self.clock.now())?;
        self.decisions.put(self.stamped(&mut decision))?;
        Ok(decision)
    }

    pub fn reject_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.reject(self.clock.now())?;
        self.decisions.put(self.stamped(&mut decision))?;
        Ok(decision)
    }

    pub fn deprecate_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.deprecate(self.clock.now())?;
        self.decisions.put(self.stamped(&mut decision))?;
        Ok(decision)
    }

    pub fn supersede_decision(
        &self,
        project_ref: &str,
        number: u32,
        by_number: u32,
    ) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        let mut replacement = self.decision(&project, by_number)?;
        if replacement.status == DecisionStatus::Superseded {
            return Err(DomainError::Conflict(
                "a superseded decision cannot replace another".to_string(),
            ));
        }
        let now = self.clock.now();
        decision.supersede(replacement.id.clone(), now)?;
        replacement.supersedes = Some(decision.id.clone());
        replacement.updated_at = now;
        self.decisions.put(self.stamped(&mut decision))?;
        self.decisions.put(self.stamped(&mut replacement))?;
        Ok(decision)
    }

    pub fn revise_decision(
        &self,
        project_ref: &str,
        number: u32,
        content: DecisionContent,
    ) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.revise(content, self.clock.now())?;
        self.decisions.put(self.stamped(&mut decision))?;
        Ok(decision)
    }

    pub fn decision_statuses(&self) -> &'static [DecisionStatus] {
        &DecisionStatus::ALL
    }

    fn decision(&self, project: &folio_domain::Project, number: u32) -> DomainResult<Decision> {
        self.decisions
            .by_number(&project.id, number)?
            .ok_or_else(|| DomainError::NotFound(format!("decision {number}")))
    }

    fn unique_decision_slug(
        &self,
        project: &folio_domain::Project,
        base: Slug,
    ) -> DomainResult<Slug> {
        let existing = self.decisions.list(&project.id)?;
        let mut candidate = base.clone();
        let mut suffix = 2;
        while existing.iter().any(|decision| decision.slug == candidate) {
            candidate = crate::resolve::numbered_slug(&base, suffix)?;
            suffix += 1;
            if suffix > 1000 {
                return Err(DomainError::Conflict(
                    "could not allocate decision slug".to_string(),
                ));
            }
        }
        Ok(candidate)
    }
}

pub(crate) fn interview_decision(
    interview: &Interview,
    question: &InterviewQuestion,
    created_by: impl Into<String>,
) -> DomainResult<NewDecision> {
    let answer = question
        .answer
        .as_ref()
        .ok_or_else(|| DomainError::Conflict(format!("question {} has no answer", question.id)))?;
    let chosen = answer.option.clone().unwrap_or_default();
    let why = question
        .recommendation
        .as_ref()
        .filter(|recommendation| !chosen.is_empty() && recommendation.option == chosen)
        .map(|recommendation| recommendation.why.clone())
        .unwrap_or_default();
    let options = question
        .options
        .iter()
        .map(|option| {
            DecisionOption::create(option.key.clone(), option.text.clone(), vec![], vec![])
        })
        .collect::<DomainResult<Vec<_>>>()?;
    let content = DecisionContent::create(
        clip(&question.title, 200),
        question.body.clone(),
        Vec::new(),
        options,
        chosen,
        clip(answer.text.as_deref().unwrap_or_default(), 4000),
        why,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )?;
    Ok(NewDecision {
        content,
        issue: interview.issue_id.as_ref().map(ToString::to_string),
        interview_id: Some(interview.id.to_string()),
        question_id: question.id.clone(),
        supersedes: None,
        created_by: created_by.into(),
        slug: Some(
            Slug::from_title(&question.title)
                .map_or_else(|_| "decision".to_string(), |slug| slug.to_string()),
        ),
    })
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut clipped: String = text.chars().take(max - 1).collect();
    clipped.push('…');
    clipped
}
