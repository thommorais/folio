use folio_domain::{DomainResult, Project, Slug};

use crate::{Folio, ProjectUpdate};

impl Folio {
    pub fn create_project(&self, name: &str, description: &str) -> DomainResult<Project> {
        let base = Slug::from_title(name)?;
        let slug = self.unique_project_slug(base)?;
        let now = self.clock.now();
        let mut project = Project::create(self.ids.next(), slug, name, description, now)?;
        self.projects.put(self.stamped(&mut project))?;
        Ok(project)
    }

    pub fn list_projects(&self) -> DomainResult<Vec<Project>> {
        let mut projects = self.projects.list()?;
        projects.sort_by_key(|left| left.name.to_lowercase());
        Ok(projects)
    }

    pub fn get_project(&self, reference: &str) -> DomainResult<Project> {
        self.project(reference)
    }

    pub fn update_project(&self, reference: &str, update: ProjectUpdate) -> DomainResult<Project> {
        let mut project = self.project(reference)?;
        let now = self.clock.now();
        if let Some(name) = update.name {
            project.rename(name, now)?;
        }
        if let Some(description) = update.description {
            project.set_description(description, now)?;
        }
        if let Some(require_verify) = update.require_verify {
            project.set_require_verify(require_verify, now);
        }
        if let Some(capture) = update.capture {
            project.set_capture(capture, now);
        }
        if let Some(archived) = update.archived {
            crate::set_archived(&mut project, archived, &self.actor, now)?;
        }
        self.projects.put(self.stamped(&mut project))?;
        Ok(project)
    }

    pub fn rename_project(&self, reference: &str, name: &str) -> DomainResult<Project> {
        let mut project = self.project(reference)?;
        project.rename(name, self.clock.now())?;
        self.projects.put(self.stamped(&mut project))?;
        Ok(project)
    }

    pub fn set_project_description(
        &self,
        reference: &str,
        description: &str,
    ) -> DomainResult<Project> {
        let mut project = self.project(reference)?;
        project.set_description(description.to_string(), self.clock.now())?;
        self.projects.put(self.stamped(&mut project))?;
        Ok(project)
    }

    pub fn set_project_archived(&self, reference: &str, archived: bool) -> DomainResult<Project> {
        let mut project = self.project(reference)?;
        crate::set_archived(&mut project, archived, &self.actor, self.clock.now())?;
        self.projects.put(self.stamped(&mut project))?;
        Ok(project)
    }
}
