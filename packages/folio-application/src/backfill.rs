use folio_domain::DomainResult;

use crate::Folio;

impl Folio {
    pub fn backfill_audit(&self, write: bool) -> DomainResult<usize> {
        let mut filled = 0;
        for project in self.raw.projects.list()? {
            for mut ticket in self.raw.tickets.list(&project.id)? {
                let events = self.ticket_events.list(&project.id, &ticket.id)?;
                if ticket.backfill(&events) {
                    filled += 1;
                    if write {
                        self.raw.tickets.put(&ticket)?;
                    }
                }
            }
        }
        Ok(filled)
    }
}
