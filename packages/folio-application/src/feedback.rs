use folio_domain::{DomainError, DomainResult, Feedback, Id};

use crate::{FeedbackFilter, Folio, NewFeedback, NewFeedbackCorrection, NewFeedbackMessage};

impl Folio {
    pub fn create_feedback(&self, project_ref: &str, input: NewFeedback) -> DomainResult<Feedback> {
        let project = self.project(project_ref)?;
        let issue_id = match input.issue.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let mut feedback = Feedback::create(
            self.ids.next(),
            project.id,
            issue_id,
            input.kind,
            input.page,
            input.host,
            input.widget_id,
            input.anchor,
            input.author,
            input.content,
            self.clock.now(),
        )?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn list_feedback(
        &self,
        project_ref: &str,
        filter: &FeedbackFilter,
    ) -> DomainResult<Vec<Feedback>> {
        let project = self.project(project_ref)?;
        let mut feedback = self.feedback.list(&project.id)?;
        feedback.retain(|item| filter.archived.keeps(&item.audit));
        if let Some(status) = filter.status {
            feedback.retain(|item| item.status == status);
        }
        feedback.sort_by_key(|item| std::cmp::Reverse(item.updated_at));
        Ok(feedback)
    }

    pub fn set_feedback_archived(
        &self,
        project_ref: &str,
        feedback_ref: &str,
        archived: bool,
    ) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        crate::set_archived(&mut feedback, archived, &self.actor, self.clock.now())?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn get_feedback(&self, project_ref: &str, feedback_ref: &str) -> DomainResult<Feedback> {
        let project = self.project(project_ref)?;
        let feedback = self.feedback.get(&Id::parse(feedback_ref)?)?;
        if feedback.project_id != project.id {
            return Err(DomainError::NotFound(format!("feedback {feedback_ref}")));
        }
        Ok(feedback)
    }

    pub fn add_feedback_message(
        &self,
        project_ref: &str,
        feedback_ref: &str,
        input: NewFeedbackMessage,
    ) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.add_message(
            self.ids.next().to_string(),
            input.author,
            input.content,
            self.clock.now(),
        )?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn add_feedback_correction(
        &self,
        project_ref: &str,
        feedback_ref: &str,
        input: NewFeedbackCorrection,
    ) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.add_correction(
            self.ids.next().to_string(),
            input.author,
            input.content,
            self.clock.now(),
        )?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn resolve_feedback_correction(
        &self,
        project_ref: &str,
        feedback_ref: &str,
        correction_id: &str,
    ) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.resolve_correction(correction_id, self.clock.now())?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn resolve_feedback(
        &self,
        project_ref: &str,
        feedback_ref: &str,
    ) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.resolve(self.clock.now())?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn link_feedback(
        &self,
        project_ref: &str,
        feedback_ref: &str,
        ticket_ref: Option<&str>,
    ) -> DomainResult<Feedback> {
        let ticket_id = match ticket_ref {
            Some(reference) => {
                let project = self.project(project_ref)?;
                Some(self.ticket(&project, reference)?.id)
            }
            None => None,
        };
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.set_issue(ticket_id, self.clock.now());
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn dismiss_feedback(
        &self,
        project_ref: &str,
        feedback_ref: &str,
    ) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.dismiss(self.clock.now())?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }

    pub fn reopen_feedback(&self, project_ref: &str, feedback_ref: &str) -> DomainResult<Feedback> {
        let mut feedback = self.get_feedback(project_ref, feedback_ref)?;
        feedback.reopen(self.clock.now())?;
        self.feedback.put(self.stamped(&mut feedback))?;
        Ok(feedback)
    }
}
