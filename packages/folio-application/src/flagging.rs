use folio_domain::flags::{Flag, FlagLimits, FlagSources, drift, flags};
use folio_domain::{DomainResult, Session, Status, TicketFilter};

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

    pub fn drift_flags(&self, project_ref: &str, branch: &str) -> DomainResult<Vec<Flag>> {
        let in_progress = TicketFilter {
            statuses: vec![Status::InProgress],
            ..Default::default()
        };
        let mut found = Vec::new();
        for ticket in self.list_tickets(project_ref, &in_progress)? {
            let resume = self.resume(project_ref, ticket.slug.as_str())?;
            found.extend(
                resume
                    .handoff
                    .and_then(|handoff| drift(&ticket, &handoff, branch)),
            );
        }
        Ok(found)
    }
}
