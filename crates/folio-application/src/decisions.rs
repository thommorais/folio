use folio_domain::{Decision, DecisionContent, DecisionStatus, DomainError, DomainResult, Slug};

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
        let decision = Decision::create(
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
        self.decisions.put(&decision)?;
        Ok(decision)
    }

    pub fn list_decisions(
        &self,
        project_ref: &str,
        filter: &DecisionFilter,
    ) -> DomainResult<Vec<Decision>> {
        let project = self.project(project_ref)?;
        let mut decisions = self.decisions.list(&project.id)?;
        if let Some(status) = filter.status {
            decisions.retain(|decision| decision.status == status);
        }
        decisions.sort_by_key(|decision| decision.number);
        Ok(decisions)
    }

    pub fn get_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        self.decision(&project, number)
    }

    pub fn accept_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.accept(self.clock.now())?;
        self.decisions.put(&decision)?;
        Ok(decision)
    }

    pub fn reject_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.reject(self.clock.now())?;
        self.decisions.put(&decision)?;
        Ok(decision)
    }

    pub fn deprecate_decision(&self, project_ref: &str, number: u32) -> DomainResult<Decision> {
        let project = self.project(project_ref)?;
        let mut decision = self.decision(&project, number)?;
        decision.deprecate(self.clock.now())?;
        self.decisions.put(&decision)?;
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
        let now = self.clock.now();
        decision.supersede(replacement.id.clone(), now)?;
        replacement.supersedes = Some(decision.id.clone());
        replacement.updated_at = now;
        self.decisions.put(&decision)?;
        self.decisions.put(&replacement)?;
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
        self.decisions.put(&decision)?;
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
            candidate = Slug::parse(&format!("{}-{suffix}", base.as_str()))?;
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
