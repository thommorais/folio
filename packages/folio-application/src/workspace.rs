use folio_domain::DomainResult;

use crate::Folio;
use crate::ports::WorkspaceInfo;

impl Folio {
    pub fn init_workspace(&self, name: &str) -> DomainResult<WorkspaceInfo> {
        self.workspace.init(name)
    }

    pub fn workspace_info(&self) -> DomainResult<WorkspaceInfo> {
        self.workspace.info()
    }
}
