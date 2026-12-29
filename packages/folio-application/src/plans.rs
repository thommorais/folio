use folio_domain::{DomainResult, Plan, PlanFilter, Slug};

use crate::{Folio, NewPlan, PlanUpdate};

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
        let mut plan = Plan::create(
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
        self.plans.put(self.stamped(&mut plan))?;
        Ok(plan)
    }

    pub fn update_plan(
        &self,
        project_ref: &str,
        reference: &str,
        update: PlanUpdate,
    ) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        let mut plan = self.plan(&project, reference)?;
        let now = self.clock.now();
        if let Some(title) = update.title {
            plan.set_title(title, now)?;
        }
        if let Some(goal) = update.goal {
            plan.set_goal(goal, now)?;
        }
        if let Some(ticket) = update.ticket {
            let id = match ticket {
                Some(reference) => Some(self.ticket(&project, &reference)?.id),
                None => None,
            };
            plan.set_ticket(id, now);
        }
        if let Some(tags) = update.tags {
            plan.set_tags(tags, now)?;
        }
        if let Some(status) = update.status {
            plan.set_status(status, now);
        }
        self.plans.put(self.stamped(&mut plan))?;
        Ok(plan)
    }

    pub fn list_plans(&self, project_ref: &str, filter: &PlanFilter) -> DomainResult<Vec<Plan>> {
        let project = self.project(project_ref)?;
        let mut plans = self.raw.plans.list(&project.id)?;
        plans.retain(|plan| filter.matches(plan));
        plans.sort_by(|left, right| {
            left.status
                .as_str()
                .cmp(right.status.as_str())
                .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
        });
        Ok(plans)
    }

    pub fn set_plan_archived(
        &self,
        project_ref: &str,
        reference: &str,
        archived: bool,
    ) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        let mut plan = self.plan(&project, reference)?;
        crate::set_archived(&mut plan, archived, &self.actor, self.clock.now())?;
        self.plans.put(self.stamped(&mut plan))?;
        Ok(plan)
    }

    pub fn get_plan(&self, project_ref: &str, reference: &str) -> DomainResult<Plan> {
        let project = self.project(project_ref)?;
        self.plan(&project, reference)
    }
}
