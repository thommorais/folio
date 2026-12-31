use folio_domain::DomainResult;

use crate::Folio;
use crate::ports::{Revision, WorkspaceInfo};

impl Folio {
    pub fn init_workspace(&self, name: &str) -> DomainResult<WorkspaceInfo> {
        self.workspace.init(name)
    }

    pub fn workspace_info(&self) -> DomainResult<WorkspaceInfo> {
        self.workspace.info()
    }

    pub fn revision(&self) -> DomainResult<Revision> {
        self.workspace.revision()
    }
}
