use folio_domain::{DomainResult, Plan, Slug};

use crate::{Folio, NewPlan};

impl Folio {
    pub fn create_plan(&self, project_ref: &str, input: NewPlan) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        let base = Slug::from_title(&input.title)?;
        let slug = self.unique_plan_slug(&project, base)?;
        let ticket_id = match input.ticket.as_deref() {
            Some(reference) => Some(self.ticket(&project, reference)?.id),
            None => None,
        };
        let now = self.clock.now();
        let plan = Plan::create(
            self.ids.next(),
            project.id,
            ticket_id,
            slug,
            input.title,
            input.goal,
            input.status,
            input.tags,
            now,
        )?;
        self.plans.put(&plan)?;
        Ok(plan)
    }

    pub fn update_plan(
        &self,
        project_ref: &str,
        reference: &str,
        input: NewPlan,
    ) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        let mut plan = self.plan(&project, reference)?;
        let now = self.clock.now();
        plan.set_title(input.title, now)?;
        plan.set_goal(input.goal, now)?;
        plan.set_tags(input.tags, now)?;
        plan.set_status(input.status, now);
        self.plans.put(&plan)?;
        Ok(plan)
    }

    pub fn list_plans(&self, project_ref: &str) -> DomainResult<Vec<Plan>> {
        let project = self.project(project_ref)?;
        let mut plans = self.plans.list(&project.id)?;
        plans.sort_by(|left, right| {
            left.status
                .as_str()
                .cmp(right.status.as_str())
                .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
        });
        Ok(plans)
    }

    pub fn get_plan(&self, project_ref: &str, reference: &str) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        self.plan(&project, reference)
    }
}
