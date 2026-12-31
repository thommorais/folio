use folio_domain::{DomainResult, Priority, Ticket};

use crate::{Folio, NewTicket};

const TITLE_LIMIT: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub state: Option<String>,
    pub severity: Option<String>,
    pub claim: String,
    pub category: String,
    pub location: String,
    pub author: String,
    pub stances: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewImport {
    pub review: Option<String>,
    pub findings: Vec<Finding>,
    pub include_closed: bool,
}

impl Finding {
    fn state(&self) -> &str {
        self.state.as_deref().unwrap_or("open")
    }

    fn severity(&self) -> &str {
        self.severity.as_deref().unwrap_or("medium")
    }

    fn is_closed(&self) -> bool {
        matches!(self.state(), "fixed" | "dismissed" | "obsolete")
    }

    fn title(&self) -> String {
        let cut: String = self.claim.trim().chars().take(TITLE_LIMIT).collect();
        cut.trim_end().to_string()
    }

    fn body(&self, review: Option<&str>) -> String {
        let mut lines = vec!["## Review finding".to_string()];
        lines.extend(review.map(|review| format!("- review: {review}")));
        lines.push(format!("- finding: {}", self.id));
        lines.push(format!("- state: {}", self.state()));
        lines.push(format!("- severity: {}", self.severity()));
        for (key, value) in [
            ("category", &self.category),
            ("location", &self.location),
            ("author", &self.author),
        ] {
            if !value.is_empty() {
                lines.push(format!("- {key}: {value}"));
            }
        }
        if !self.stances.is_empty() {
            lines.push("- stances:".to_string());
            for (actor, stance) in &self.stances {
                lines.push(format!("  - {actor}: {stance}"));
            }
        }
        lines.join("\n")
    }

    fn tags(&self, review: Option<&str>) -> Vec<String> {
        let mut tags = vec!["review".to_string()];
        tags.extend(review.map(|review| format!("review:{review}")));
        if !self.id.is_empty() {
            tags.push(format!("finding:{}", self.id));
        }
        tags
    }
}

impl Folio {
    pub fn import_review(
        &self,
        project_ref: &str,
        ticket_ref: &str,
        import: ReviewImport,
    ) -> DomainResult<Vec<Ticket>> {
        let parent = self.get_ticket(project_ref, ticket_ref)?;
        let existing = self.ticket_children(project_ref, ticket_ref, true)?;
        let review = import.review.as_deref();
        let mut created = Vec::new();
        for finding in &import.findings {
            let title = finding.title();
            if finding.claim.trim().is_empty()
                || (finding.is_closed() && !import.include_closed)
                || existing.iter().any(|child| child.title == title)
            {
                continue;
            }
            created.push(self.create_ticket(
                project_ref,
                NewTicket {
                    title,
                    body: finding.body(review),
                    priority: Priority::parse(finding.severity()).unwrap_or(Priority::Medium),
                    parent: Some(parent.slug.to_string()),
                    tags: finding.tags(review),
                    note: "Imported from folio-review".to_string(),
                    ..Default::default()
                },
            )?);
        }
        Ok(created)
    }
}
