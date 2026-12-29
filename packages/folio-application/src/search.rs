use folio_domain::{
    Decision, DomainResult, Feedback, Interview, SearchHit, SearchKind, search_snippet,
};

use crate::{Folio, SearchQuery};

impl Folio {
    pub fn search(&self, query: &SearchQuery) -> DomainResult<Vec<SearchHit>> {
        let text = query.text.trim();
        if text.is_empty() {
            return Ok(Vec::new());
        }
        let needle = text.to_lowercase();
        let projects = match query.project.as_deref() {
            Some(reference) => vec![self.project(reference)?],
            None => self.projects.list()?,
        };
        let mut hits = Vec::new();
        for project in &projects {
            for ticket in self.tickets.list(&project.id)? {
                if matches!(query.kind, Some(SearchKind::Ticket) | None)
                    && contains(
                        &format!("{} {} {}", ticket.title, ticket.body, ticket.note),
                        &needle,
                    )
                {
                    hits.push(SearchHit {
                        kind: SearchKind::Ticket,
                        id: ticket.id.clone(),
                        archived: ticket.audit.archived,
                        project_slug: Some(project.slug.to_string()),
                        slug: Some(ticket.slug.to_string()),
                        title: ticket.title.clone(),
                        snippet: search_snippet(
                            &ticket.title,
                            &format!("{} {}", ticket.title, ticket.body),
                            &[&needle],
                        ),
                    });
                }
            }
            for plan in self.plans.list(&project.id)? {
                if matches!(query.kind, Some(SearchKind::Plan) | None)
                    && contains(&format!("{} {}", plan.title, plan.goal), &needle)
                {
                    hits.push(SearchHit {
                        kind: SearchKind::Plan,
                        id: plan.id.clone(),
                        archived: plan.audit.archived,
                        project_slug: Some(project.slug.to_string()),
                        slug: Some(plan.slug.to_string()),
                        title: plan.title.clone(),
                        snippet: search_snippet(
                            &plan.title,
                            &format!("{} {}", plan.title, plan.goal),
                            &[&needle],
                        ),
                    });
                }
            }
            for decision in self.decisions.list(&project.id)? {
                if !matches!(query.kind, Some(SearchKind::Decision) | None) {
                    continue;
                }
                let text = decision_text(&decision);
                if contains(&text, &needle) {
                    hits.push(SearchHit {
                        kind: SearchKind::Decision,
                        id: decision.id.clone(),
                        archived: decision.audit.archived,
                        project_slug: Some(project.slug.to_string()),
                        slug: Some(decision.slug.to_string()),
                        title: decision.content.title.clone(),
                        snippet: search_snippet(&decision.content.title, &text, &[&needle]),
                    });
                }
            }
            for interview in self.interviews.list(&project.id)? {
                if !matches!(query.kind, Some(SearchKind::Interview) | None) {
                    continue;
                }
                let text = interview_text(&interview);
                if contains(&text, &needle) {
                    hits.push(SearchHit {
                        kind: SearchKind::Interview,
                        id: interview.id.clone(),
                        archived: interview.audit.archived,
                        project_slug: Some(project.slug.to_string()),
                        slug: Some(interview.slug.to_string()),
                        title: interview.topic.clone(),
                        snippet: search_snippet(&interview.topic, &text, &[&needle]),
                    });
                }
            }
            for item in self.feedback.list(&project.id)? {
                if !matches!(query.kind, Some(SearchKind::Feedback) | None) {
                    continue;
                }
                let text = feedback_text(&item);
                if contains(&text, &needle) {
                    hits.push(SearchHit {
                        kind: SearchKind::Feedback,
                        id: item.id.clone(),
                        archived: item.audit.archived,
                        project_slug: Some(project.slug.to_string()),
                        slug: None,
                        title: if item.content.trim().is_empty() {
                            item.page.clone()
                        } else {
                            first_line(&item.content)
                        },
                        snippet: search_snippet("", &text, &[&needle]),
                    });
                }
            }
            for entry in self.entries.list(&project.id)? {
                let kind = SearchKind::from_entry(entry.kind);
                if matches!(query.kind, Some(selected) if selected != kind) {
                    continue;
                }
                if contains(&format!("{} {}", entry.title, entry.body), &needle) {
                    let title = if entry.title.is_empty() {
                        first_line(&entry.body)
                    } else {
                        entry.title.clone()
                    };
                    hits.push(SearchHit {
                        kind,
                        id: entry.id.clone(),
                        archived: entry.audit.archived,
                        project_slug: Some(project.slug.to_string()),
                        slug: entry.slug.as_ref().map(ToString::to_string),
                        snippet: search_snippet(
                            &title,
                            &format!("{} {}", entry.title, entry.body),
                            &[&needle],
                        ),
                        title,
                    });
                }
            }
        }
        if matches!(query.kind, Some(SearchKind::Knowledge) | None) {
            for note in self.knowledge.list()? {
                if contains(&format!("{} {}", note.title, note.body), &needle) {
                    hits.push(SearchHit {
                        kind: SearchKind::Knowledge,
                        id: note.id.clone(),
                        archived: note.audit.archived,
                        project_slug: None,
                        slug: Some(note.slug.to_string()),
                        title: note.title.clone(),
                        snippet: search_snippet(
                            &note.title,
                            &format!("{} {}", note.title, note.body),
                            &[&needle],
                        ),
                    });
                }
            }
        }
        hits.sort_by(|left, right| {
            title_rank(left, &needle)
                .cmp(&title_rank(right, &needle))
                .then(kind_order(left.kind).cmp(&kind_order(right.kind)))
                .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
        });
        Ok(hits)
    }
}

fn feedback_text(feedback: &Feedback) -> String {
    let mut parts = vec![
        feedback.page.clone(),
        feedback.author.clone(),
        feedback.content.clone(),
    ];
    for message in &feedback.messages {
        parts.push(message.author.clone());
        parts.push(message.content.clone());
    }
    for correction in &feedback.corrections {
        parts.push(correction.author.clone());
        parts.push(correction.content.clone());
    }
    parts.join(" ")
}

fn decision_text(decision: &Decision) -> String {
    let content = &decision.content;
    let mut parts = vec![
        content.title.clone(),
        content.context.clone(),
        content.chosen.clone(),
        content.outcome.clone(),
        content.why.clone(),
    ];
    parts.extend(content.drivers.iter().cloned());
    parts.extend(content.positive.iter().cloned());
    parts.extend(content.negative.iter().cloned());
    parts.extend(content.links.iter().cloned());
    for option in &content.options {
        parts.push(option.key.clone());
        parts.push(option.text.clone());
        parts.extend(option.pros.iter().cloned());
        parts.extend(option.cons.iter().cloned());
    }
    parts.join(" ")
}

fn interview_text(interview: &Interview) -> String {
    let mut parts = vec![interview.topic.clone()];
    for term in &interview.terms {
        parts.push(term.term.clone());
        parts.push(term.definition.clone());
        parts.extend(term.avoid.iter().cloned());
    }
    for question in &interview.questions {
        parts.push(question.title.clone());
        parts.push(question.body.clone());
        for option in &question.options {
            parts.push(option.key.clone());
            parts.push(option.text.clone());
        }
        if let Some(recommendation) = &question.recommendation {
            parts.push(recommendation.why.clone());
        }
        if let Some(answer) = &question.answer {
            if let Some(option) = &answer.option {
                parts.push(option.clone());
            }
            if let Some(text) = &answer.text {
                parts.push(text.clone());
            }
        }
        for message in &question.thread {
            parts.push(message.body.clone());
        }
    }
    parts.join(" ")
}

fn title_rank(hit: &SearchHit, needle: &str) -> u8 {
    let title = hit.title.to_lowercase();
    if title == needle {
        0
    } else if title.contains(needle) {
        1
    } else {
        2
    }
}

fn kind_order(kind: SearchKind) -> u8 {
    match kind {
        SearchKind::Ticket => 0,
        SearchKind::Decision => 1,
        SearchKind::Interview => 2,
        SearchKind::Feedback => 3,
        SearchKind::Plan => 4,
        SearchKind::Doc => 5,
        SearchKind::Journal => 6,
        SearchKind::Handoff => 7,
        SearchKind::Log => 8,
        SearchKind::Resolution => 9,
        SearchKind::Knowledge => 10,
    }
}

fn contains(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(needle)
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_string()
}
