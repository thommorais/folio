use chrono::Duration;
use folio_domain::{Claim, DomainError, DomainResult, TicketEventKind};

use crate::Folio;

impl Folio {
    pub fn claim_ticket(
        &self,
        project_ref: &str,
        ticket_ref: &str,
        actor: &str,
        session: &str,
        ttl_minutes: u64,
        force: bool,
    ) -> DomainResult<Claim> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, ticket_ref)?;
        let now = self.clock.now();
        if let Some(existing) = self.claims.get(&ticket.id)?
            && existing.live(now)
            && (existing.actor != actor || existing.session != session)
            && !force
        {
            return Err(DomainError::Conflict(format!(
                "ticket is claimed by {} until {}",
                existing.actor,
                existing.until.to_rfc3339()
            )));
        }
        let claim = Claim::create(
            project.id,
            ticket.id.clone(),
            actor,
            session,
            now + Duration::minutes(ttl_minutes as i64),
            now,
        )?;
        self.claims.put(&claim)?;
        let mut meta = std::collections::BTreeMap::new();
        meta.insert("until".to_string(), claim.until.to_rfc3339());
        meta.insert("session".to_string(), claim.session.clone());
        self.record_ticket_event(&ticket, TicketEventKind::Claim, "", "", meta)?;
        Ok(claim)
    }

    pub fn release_ticket(&self, project_ref: &str, ticket_ref: &str) -> DomainResult<()> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, ticket_ref)?;
        self.claims.remove(&ticket.id)?;
        self.record_ticket_event(
            &ticket,
            TicketEventKind::Released,
            "",
            "",
            std::collections::BTreeMap::new(),
        )
    }

    pub fn claim_for_ticket(
        &self,
        project_ref: &str,
        ticket_ref: &str,
    ) -> DomainResult<Option<Claim>> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, ticket_ref)?;
        Ok(self
            .claims
            .get(&ticket.id)?
            .filter(|claim| claim.live(self.clock.now())))
    }

    pub fn claims(&self, project_ref: &str) -> DomainResult<Vec<Claim>> {
        let project = self.project(project_ref)?;
        let now = self.clock.now();
        let mut claims = self
            .claims
            .list(&project.id)?
            .into_iter()
            .filter(|claim| claim.live(now))
            .collect::<Vec<_>>();
        claims.sort_by_key(|claim| claim.until);
        Ok(claims)
    }
}
