use folio_domain::flags::{Flag, FlagLimits, FlagSources, flags};
use folio_domain::{DomainResult, Session};

use crate::Folio;

impl Folio {
    pub fn flags(
        &self,
        project_ref: &str,
        sessions: &[Session],
        limits: FlagLimits,
    ) -> DomainResult<Vec<Flag>> {
        let project = self.project(project_ref)?;
        let tickets = self.tickets.list(&project.id)?;
        let entries = self.entries.list(&project.id)?;
        let decisions = self.decisions.list(&project.id)?;
        let sources = FlagSources {
            tickets: &tickets,
            entries: &entries,
            decisions: &decisions,
            sessions,
        };
        Ok(flags(&sources, self.clock.now(), limits))
    }
}
