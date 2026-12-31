use folio_domain::audit::Archived;
use folio_domain::classification::importance_of;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use folio_application::Folio;
use folio_application::ports::Revision;
use folio_domain::{DomainResult, SearchHit, SearchKind, has_tags, search_snippet};

mod text;

const KIND_ORDER: [SearchKind; 11] = [
    SearchKind::Ticket,
    SearchKind::Decision,
    SearchKind::Interview,
    SearchKind::Feedback,
    SearchKind::Plan,
    SearchKind::Doc,
    SearchKind::Journal,
    SearchKind::Handoff,
    SearchKind::Log,
    SearchKind::Resolution,
    SearchKind::Knowledge,
];

struct Document {
    kind: SearchKind,
    id: String,
    project_slug: Option<String>,
    slug: Option<String>,
    title: String,
    tags: Vec<String>,
    text: String,
    title_tokens: Vec<String>,
    body_tokens: Vec<String>,
    archived: bool,
    importance: f64,
    updated_at: i64,
    created_at: i64,
}

const CHECK_INTERVAL: Duration = Duration::from_secs(1);
const SECONDS_PER_DAY: i64 = 86_400;
const RECENCY_HALF_LIFE_DAYS: f64 = 90.0;
const OLDEST_RECENCY: f64 = 0.7;
const WORK_NOTE_WEIGHT: f64 = OLDEST_RECENCY;

fn kind_weight(kind: SearchKind) -> f64 {
    match kind {
        SearchKind::Journal | SearchKind::Handoff | SearchKind::Log | SearchKind::Resolution => {
            WORK_NOTE_WEIGHT
        }
        _ => 1.0,
    }
}

fn recency(updated_at: i64, newest: i64) -> f64 {
    let days = (newest - updated_at) / SECONDS_PER_DAY;
    OLDEST_RECENCY + (1.0 - OLDEST_RECENCY) * 0.5f64.powf(days as f64 / RECENCY_HALF_LIFE_DAYS)
}

#[derive(Clone, Debug, Default)]
pub struct SearchFilter {
    pub project: Option<String>,
    pub kinds: Vec<SearchKind>,
    pub tags: Vec<String>,
    pub created_until: Option<i64>,
    pub without: Vec<String>,
}

pub struct SearchIndex {
    documents: Vec<Document>,
    inverted: HashMap<String, Vec<(usize, u8)>>,
    revision: Revision,
    checked_at: Instant,
}

fn tokenize(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn kind_order(kind: SearchKind) -> usize {
    KIND_ORDER
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(99)
}

impl SearchIndex {
    pub fn build(folio: &Folio) -> DomainResult<Self> {
        let revision = folio.revision()?;
        let mut documents = Vec::new();

        for project in folio.list_projects()? {
            let project_slug = Some(project.slug.to_string());
            for ticket in folio.list_tickets(
                project.slug.as_str(),
                &folio_domain::TicketFilter {
                    include_archived: true,
                    ..Default::default()
                },
            )? {
                documents.push(Document {
                    archived: ticket.audit.archived,
                    updated_at: ticket.updated_at.timestamp(),
                    created_at: ticket.created_at.timestamp(),
                    importance: importance_of(&Default::default()),
                    kind: SearchKind::Ticket,
                    id: ticket.id.to_string(),
                    project_slug: project_slug.clone(),
                    slug: Some(ticket.slug.to_string()),
                    title: ticket.title.clone(),
                    tags: ticket.tags.clone(),
                    text: format!("{} {} {}", ticket.title, ticket.body, ticket.note),
                    title_tokens: tokenize(&ticket.title),
                    body_tokens: tokenize(&format!("{} {}", ticket.body, ticket.note)),
                });
            }
            for plan in folio.list_plans(
                project.slug.as_str(),
                &folio_domain::PlanFilter {
                    archived: Archived::Include,
                    ..Default::default()
                },
            )? {
                documents.push(Document {
                    archived: plan.audit.archived,
                    updated_at: plan.updated_at.timestamp(),
                    created_at: plan.created_at.timestamp(),
                    importance: importance_of(&Default::default()),
                    kind: SearchKind::Plan,
                    id: plan.id.to_string(),
                    project_slug: project_slug.clone(),
                    slug: Some(plan.slug.to_string()),
                    title: plan.title.clone(),
                    tags: plan.tags.clone(),
                    text: format!("{} {}", plan.title, plan.goal),
                    title_tokens: tokenize(&plan.title),
                    body_tokens: tokenize(&plan.goal),
                });
            }
            for decision in folio.list_decisions(
                project.slug.as_str(),
                &folio_application::DecisionFilter {
                    archived: Archived::Include,
                    ..Default::default()
                },
            )? {
                let content = &decision.content;
                let body = text::decision(&decision);
                documents.push(Document {
                    archived: decision.audit.archived,
                    updated_at: decision.updated_at.timestamp(),
                    created_at: decision.created_at.timestamp(),
                    importance: importance_of(&Default::default()),
                    kind: SearchKind::Decision,
                    id: decision.id.to_string(),
                    project_slug: project_slug.clone(),
                    slug: Some(decision.slug.to_string()),
                    title: content.title.clone(),
                    tags: Vec::new(),
                    text: format!("{} {body}", content.title),
                    title_tokens: tokenize(&content.title),
                    body_tokens: tokenize(&body),
                });
            }
            for interview in folio.list_interviews(
                project.slug.as_str(),
                &folio_application::InterviewFilter {
                    archived: Archived::Include,
                    ..Default::default()
                },
            )? {
                let body = text::interview(&interview);
                documents.push(Document {
                    archived: interview.audit.archived,
                    updated_at: interview.updated_at.timestamp(),
                    created_at: interview.created_at.timestamp(),
                    importance: importance_of(&Default::default()),
                    kind: SearchKind::Interview,
                    id: interview.id.to_string(),
                    project_slug: project_slug.clone(),
                    slug: Some(interview.slug.to_string()),
                    title: interview.topic.clone(),
                    tags: Vec::new(),
                    text: format!("{} {body}", interview.topic),
                    title_tokens: tokenize(&interview.topic),
                    body_tokens: tokenize(&body),
                });
            }
            for item in folio.list_feedback(
                project.slug.as_str(),
                &folio_application::FeedbackFilter {
                    archived: Archived::Include,
                    ..Default::default()
                },
            )? {
                let body = text::feedback(&item);
                let title = if item.content.trim().is_empty() {
                    item.page.clone()
                } else {
                    item.content
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_string()
                };
                documents.push(Document {
                    archived: item.audit.archived,
                    updated_at: item.updated_at.timestamp(),
                    created_at: item.created_at.timestamp(),
                    importance: importance_of(&Default::default()),
                    kind: SearchKind::Feedback,
                    id: item.id.to_string(),
                    project_slug: project_slug.clone(),
                    slug: None,
                    title: title.clone(),
                    tags: Vec::new(),
                    title_tokens: tokenize(&title),
                    body_tokens: tokenize(&body),
                    text: body,
                });
            }
            for entry in folio.list_entries(
                project.slug.as_str(),
                &folio_domain::EntryFilter {
                    archived: Archived::Include,
                    ..Default::default()
                },
            )? {
                let kind = SearchKind::from_entry(entry.kind);
                let title = if entry.title.is_empty() {
                    entry
                        .body
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_string()
                } else {
                    entry.title.clone()
                };
                documents.push(Document {
                    archived: entry.audit.archived,
                    updated_at: entry.updated_at.timestamp(),
                    created_at: entry.created_at.timestamp(),
                    importance: importance_of(&entry.meta),
                    kind,
                    id: entry.id.to_string(),
                    project_slug: project_slug.clone(),
                    slug: entry.slug.as_ref().map(ToString::to_string),
                    title: title.clone(),
                    tags: entry.tags.clone(),
                    text: format!("{} {}", entry.title, entry.body),
                    title_tokens: tokenize(&title),
                    body_tokens: tokenize(&format!("{} {}", entry.title, entry.body)),
                });
            }
        }

        for note in folio.list_knowledge(&folio_application::KnowledgeFilter {
            archived: Archived::Include,
            ..Default::default()
        })? {
            documents.push(Document {
                archived: note.audit.archived,
                updated_at: note.updated_at.timestamp(),
                created_at: note.created_at.timestamp(),
                importance: importance_of(&note.meta),
                kind: SearchKind::Knowledge,
                id: note.id.to_string(),
                project_slug: None,
                slug: Some(note.slug.to_string()),
                title: note.title.clone(),
                tags: note.tags.clone(),
                text: format!("{} {}", note.title, note.body),
                title_tokens: tokenize(&note.title),
                body_tokens: tokenize(&note.body),
            });
        }

        let mut inverted: HashMap<String, Vec<(usize, u8)>> = HashMap::new();
        for (index, document) in documents.iter().enumerate() {
            let mut seen = HashSet::new();
            for token in &document.title_tokens {
                if seen.insert((token.clone(), 2)) {
                    inverted.entry(token.clone()).or_default().push((index, 2));
                }
            }
            for token in &document.body_tokens {
                if seen.insert((token.clone(), 1)) {
                    inverted.entry(token.clone()).or_default().push((index, 1));
                }
            }
        }

        Ok(Self {
            documents,
            inverted,
            revision,
            checked_at: Instant::now(),
        })
    }

    pub fn is_stale(&self, folio: &Folio) -> DomainResult<bool> {
        Ok(folio.revision()? != self.revision)
    }

    pub fn needs_rebuild(&mut self, folio: &Folio) -> DomainResult<bool> {
        self.needs_rebuild_with(folio, CHECK_INTERVAL)
    }

    pub fn needs_rebuild_with(&mut self, folio: &Folio, interval: Duration) -> DomainResult<bool> {
        if self.checked_at.elapsed() < interval {
            return Ok(false);
        }
        self.checked_at = Instant::now();
        self.is_stale(folio)
    }

    fn matches(&self, token: &str) -> Vec<(usize, u8)> {
        let prefix = token.len() >= 2;
        let mut hits = Vec::new();
        for (indexed, postings) in &self.inverted {
            if indexed == token {
                hits.extend(postings.iter().map(|(document, field)| (*document, *field)));
            } else if prefix && indexed.starts_with(token) {
                hits.extend(postings.iter().map(|(document, _)| (*document, 1)));
            }
        }
        hits
    }

    pub fn query(&self, text: &str, filter: &SearchFilter, limit: usize) -> Vec<SearchHit> {
        let tokens = tokenize(text);
        if tokens.is_empty() {
            return Vec::new();
        }

        let mut candidates: Option<HashSet<usize>> = None;
        for token in &tokens {
            let found: HashSet<usize> = self
                .matches(token)
                .into_iter()
                .map(|(index, _)| index)
                .collect();
            candidates = Some(match candidates {
                Some(current) => current.intersection(&found).copied().collect(),
                None => found,
            });
        }

        let found: Vec<usize> = candidates
            .unwrap_or_default()
            .into_iter()
            .filter(|index| {
                let document = &self.documents[*index];
                (filter.project.is_none() || document.project_slug == filter.project)
                    && (filter.kinds.is_empty() || filter.kinds.contains(&document.kind))
                    && has_tags(&document.tags, &filter.tags)
                    && filter
                        .created_until
                        .is_none_or(|at| document.created_at <= at)
                    && !filter.without.contains(&document.id)
            })
            .collect();
        let newest = found
            .iter()
            .map(|index| self.documents[*index].updated_at)
            .max()
            .unwrap_or_default();

        let mut scored: Vec<(usize, u32)> = found
            .into_iter()
            .map(|index| {
                let document = &self.documents[index];
                let mut score = 0u32;
                for token in &tokens {
                    if document.title_tokens.iter().any(|item| item == token) {
                        score += 20;
                    } else if document
                        .title_tokens
                        .iter()
                        .any(|item| item.starts_with(token))
                    {
                        score += 12;
                    }
                    if document.body_tokens.iter().any(|item| item == token) {
                        score += 4;
                    } else if document
                        .body_tokens
                        .iter()
                        .any(|item| item.starts_with(token))
                    {
                        score += 2;
                    }
                }
                let weight = (0.5 + document.importance)
                    * kind_weight(document.kind)
                    * recency(document.updated_at, newest);
                (index, (f64::from(score) * weight * 100.0).round() as u32)
            })
            .collect();

        scored.sort_by(|(left, left_score), (right, right_score)| {
            right_score.cmp(left_score).then_with(|| {
                let left = &self.documents[*left];
                let right = &self.documents[*right];
                kind_order(left.kind)
                    .cmp(&kind_order(right.kind))
                    .then_with(|| right.updated_at.cmp(&left.updated_at))
                    .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            })
        });

        let needles: Vec<&str> = tokens.iter().map(String::as_str).collect();
        scored
            .into_iter()
            .take(limit)
            .map(|(index, _)| {
                let document = &self.documents[index];
                SearchHit {
                    kind: document.kind,
                    id: folio_domain::Id::new(document.id.clone()),
                    project_slug: document.project_slug.clone(),
                    slug: document.slug.clone(),
                    title: document.title.clone(),
                    snippet: search_snippet(&document.title, &document.text, &needles),
                    archived: document.archived,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{SearchFilter, SearchIndex};
    use folio_domain::SearchKind;

    fn index() -> SearchIndex {
        let seed = [
            (
                "ticket",
                "t1",
                "How dense does the graph get",
                "A hand-rolled layout works up to forty children.",
            ),
            (
                "ticket",
                "t2",
                "Search ranking ignores recency",
                "Titles lose to older bodies.",
            ),
            (
                "doc",
                "d1",
                "Architecture",
                "The domain has no dependencies; ports declare contracts.",
            ),
        ];
        let mut inverted = std::collections::HashMap::new();
        let mut documents = Vec::new();
        for (kind, id, title, body) in seed {
            let kind = match kind {
                "doc" => SearchKind::Doc,
                _ => SearchKind::Ticket,
            };
            let title_tokens = super::tokenize(title);
            let body_tokens = super::tokenize(body);
            let index = documents.len();
            for token in &title_tokens {
                inverted
                    .entry(token.clone())
                    .or_insert_with(Vec::new)
                    .push((index, 2u8));
            }
            for token in &body_tokens {
                inverted
                    .entry(token.clone())
                    .or_insert_with(Vec::new)
                    .push((index, 1u8));
            }
            documents.push(super::Document {
                importance: 0.5,
                updated_at: 0,
                created_at: 0,
                kind,
                id: id.to_string(),
                project_slug: Some("folio".to_string()),
                slug: Some(id.to_string()),
                title: title.to_string(),
                tags: Vec::new(),
                text: format!("{title} {body}"),
                title_tokens,
                body_tokens,
                archived: false,
            });
        }
        SearchIndex {
            documents,
            inverted,
            revision: Default::default(),
            checked_at: std::time::Instant::now(),
        }
    }

    #[test]
    fn ranks_title_matches_over_body_matches() {
        let hits = index().query("graph", &SearchFilter::default(), 10);

        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "How dense does the graph get");
    }

    const DAY: i64 = 86_400;

    fn retry_index(ticket_age: i64, doc_age: i64) -> SearchIndex {
        let mut index = index();
        for (position, age) in [(0, ticket_age), (2, doc_age)] {
            let document = &mut index.documents[position];
            document.title_tokens.push("retry".to_string());
            document.updated_at = (10_000 - age) * DAY;
        }
        index
            .inverted
            .insert("retry".to_string(), vec![(0, 2), (2, 2)]);
        index
    }

    fn ids(index: &SearchIndex) -> Vec<String> {
        index
            .query("retry", &SearchFilter::default(), 10)
            .into_iter()
            .map(|hit| hit.id.to_string())
            .collect()
    }

    #[test]
    fn a_newer_record_beats_an_older_one_with_the_same_match() {
        assert_eq!(ids(&retry_index(400, 0)), ["d1", "t1"]);
        assert_eq!(ids(&retry_index(0, 400)), ["t1", "d1"]);
    }

    #[test]
    fn a_new_body_match_does_not_beat_an_old_title_match() {
        let mut index = retry_index(5_000, 0);
        let doc = &mut index.documents[2];
        doc.title_tokens.pop();
        doc.body_tokens.push("retry".to_string());

        assert_eq!(ids(&index), ["t1", "d1"]);
    }

    #[test]
    fn records_less_than_a_day_apart_keep_the_kind_order() {
        let mut index = retry_index(0, 0);
        index.documents[2].updated_at += DAY / 2;

        assert_eq!(ids(&index), ["t1", "d1"]);
    }

    #[test]
    fn a_new_work_note_does_not_beat_an_old_ticket_with_the_same_match() {
        for kind in [
            SearchKind::Journal,
            SearchKind::Handoff,
            SearchKind::Log,
            SearchKind::Resolution,
        ] {
            let mut index = retry_index(5_000, 0);
            index.documents[2].kind = kind;

            assert_eq!(ids(&index), ["t1", "d1"], "{kind:?}");
        }
    }

    #[test]
    fn importance_can_outweigh_age() {
        let mut index = retry_index(400, 0);
        index.documents[0].importance = 1.0;

        assert_eq!(ids(&index), ["t1", "d1"]);
    }

    #[test]
    fn matches_prefixes_while_typing() {
        let hits = index().query("arch", &SearchFilter::default(), 10);

        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, SearchKind::Doc);
    }

    #[test]
    fn requires_every_token_and_filters_by_kind() {
        let hits = index().query(
            "ranking recency",
            &SearchFilter {
                project: Some("folio".to_string()),
                kinds: vec![SearchKind::Ticket],
                ..SearchFilter::default()
            },
            10,
        );
        let none = index().query(
            "ranking recency",
            &SearchFilter {
                kinds: vec![SearchKind::Doc],
                ..SearchFilter::default()
            },
            10,
        );

        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].slug.as_deref(), Some("t2"));
        assert!(none.is_empty());
    }

    #[test]
    fn returns_no_hits_for_an_empty_query() {
        assert!(
            index()
                .query("   ", &SearchFilter::default(), 10)
                .is_empty()
        );
    }

    fn titled(title: &str) -> folio_application::input::NewTicket {
        folio_application::input::NewTicket {
            title: title.to_string(),
            ..Default::default()
        }
    }

    fn folio_at(root: &std::path::Path) -> folio_application::Folio {
        folio_bootstrap::open(root.to_path_buf(), "test")
    }

    #[test]
    fn builds_from_a_real_workspace_and_goes_stale_after_a_write() {
        use folio_application::input::{NewEntry, NewKnowledge, NewTicket};
        use folio_domain::{EntryKind, Priority};

        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Wire the OAuth callback".to_string(),
                    body: "Callback edge cases.".to_string(),
                    priority: Priority::Medium,
                    size: None,
                    parent: None,
                    plan: None,
                    tags: Vec::new(),
                    note: String::new(),
                    ..Default::default()
                },
            )
            .unwrap();
        folio
            .write_entry(NewEntry {
                origin: Default::default(),
                project: "acme".to_string(),
                kind: EntryKind::Doc,
                ticket: None,
                plan: None,
                title: Some("Architecture".to_string()),
                slug: None,
                body: "Ports and adapters.".to_string(),
                tags: Vec::new(),
                outcome: None,
                meta: Default::default(),
            })
            .unwrap();
        folio
            .create_knowledge(NewKnowledge {
                slug: None,
                title: "Lock contention".to_string(),
                body: "One writer at a time.".to_string(),
                ..Default::default()
            })
            .unwrap();

        let index = SearchIndex::build(&folio).unwrap();
        let hits = index.query(
            "callback",
            &SearchFilter {
                project: Some("acme".to_string()),
                ..SearchFilter::default()
            },
            10,
        );
        let knowledge = index.query(
            "lock",
            &SearchFilter {
                kinds: vec![SearchKind::Knowledge],
                ..SearchFilter::default()
            },
            10,
        );

        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].slug.as_deref(), Some("wire-the-oauth-callback"));
        assert_eq!(knowledge.len(), 1);
        assert!(!index.is_stale(&folio).unwrap());

        folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Rotate the keys".to_string(),
                    body: String::new(),
                    priority: Priority::Low,
                    size: None,
                    parent: None,
                    plan: None,
                    tags: Vec::new(),
                    note: String::new(),
                    ..Default::default()
                },
            )
            .unwrap();

        assert!(index.is_stale(&folio).unwrap());
    }

    #[test]
    fn finds_archived_records_and_marks_them() {
        use folio_application::input::{NewEntry, NewKnowledge, NewPlan, NewTicket};
        use folio_domain::{EntryKind, PlanStatus};

        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let ticket = folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Retired ticket".to_string(),
                    ..Default::default()
                },
            )
            .unwrap();
        let plan = folio
            .create_plan(
                "acme",
                NewPlan {
                    title: "Retired plan".to_string(),
                    goal: String::new(),
                    ticket: None,
                    status: PlanStatus::Active,
                    tags: Vec::new(),
                },
            )
            .unwrap();
        let doc = folio
            .write_entry(NewEntry {
                origin: Default::default(),
                project: "acme".to_string(),
                kind: EntryKind::Doc,
                ticket: None,
                plan: None,
                title: Some("Retired doc".to_string()),
                slug: None,
                body: String::new(),
                tags: Vec::new(),
                outcome: None,
                meta: Default::default(),
            })
            .unwrap();
        let note = folio
            .create_knowledge(NewKnowledge {
                slug: None,
                title: "Retired note".to_string(),
                body: String::new(),
                ..Default::default()
            })
            .unwrap();
        folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Retired but live".to_string(),
                    ..Default::default()
                },
            )
            .unwrap();
        folio
            .update_ticket(
                "acme",
                ticket.slug.as_str(),
                folio_application::input::TicketUpdate {
                    archived: Some(true),
                    ..Default::default()
                },
            )
            .unwrap();
        folio
            .set_plan_archived("acme", plan.slug.as_str(), true)
            .unwrap();
        folio
            .set_entry_archived("acme", doc.id.as_str(), true)
            .unwrap();
        folio
            .set_knowledge_archived(note.slug.as_str(), true)
            .unwrap();

        let index = SearchIndex::build(&folio).unwrap();
        let hits = index.query("retired", &SearchFilter::default(), 10);

        let archived: Vec<&str> = hits
            .iter()
            .filter(|hit| hit.archived)
            .map(|hit| hit.title.as_str())
            .collect();
        assert_eq!(hits.len(), 5);
        assert_eq!(archived.len(), 4);
        assert!(!archived.contains(&"Retired but live"));
    }

    #[test]
    fn goes_stale_when_a_file_leaves_or_arrives_with_an_old_time() {
        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        for title in ["First", "Second"] {
            folio.create_ticket("acme", titled(title)).unwrap();
        }
        let tickets = folder.path().join("projects/acme/tickets");
        let file = std::fs::read_dir(&tickets)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_string_lossy().contains("first"))
            .unwrap();
        let text = std::fs::read(&file).unwrap();

        let full = SearchIndex::build(&folio).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert!(full.is_stale(&folio).unwrap(), "a file left");

        let short = SearchIndex::build(&folio).unwrap();
        std::fs::write(&file, text).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000))
            .unwrap();
        assert!(short.is_stale(&folio).unwrap(), "a file arrived");
    }

    #[test]
    fn waits_for_the_interval_before_it_checks_again() {
        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let mut index = SearchIndex::build(&folio).unwrap();
        folio.create_ticket("acme", titled("First")).unwrap();
        let mut stale = |seconds| {
            index
                .needs_rebuild_with(&folio, std::time::Duration::from_secs(seconds))
                .unwrap()
        };

        assert!(!stale(60));
        assert!(stale(0));
    }

    #[test]
    fn finds_decisions_interviews_and_feedback() {
        use folio_application::input::{NewDecision, NewFeedback, NewInterview, NewQuestion};
        use folio_domain::{DecisionContent, FeedbackAnchor, FeedbackKind};

        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let content = DecisionContent::create(
            "Storage",
            "The portable choice",
            vec![],
            vec![],
            "",
            "",
            "",
            vec![],
            vec![],
            vec![],
        )
        .unwrap();
        folio
            .create_decision(
                "acme",
                NewDecision {
                    content,
                    issue: None,
                    interview_id: None,
                    question_id: String::new(),
                    supersedes: None,
                    created_by: "tester".to_string(),
                    slug: None,
                },
            )
            .unwrap();
        let interview = folio
            .create_interview(
                "acme",
                NewInterview {
                    topic: "Files".to_string(),
                    issue: None,
                    terms: Vec::new(),
                    created_by: "tester".to_string(),
                },
            )
            .unwrap();
        folio
            .add_question(
                "acme",
                interview.slug.as_str(),
                NewQuestion {
                    title: "Format".to_string(),
                    body: "Keep the files portable.".to_string(),
                    options: Vec::new(),
                    deps: Vec::new(),
                    round: None,
                },
            )
            .unwrap();
        folio
            .create_feedback(
                "acme",
                NewFeedback {
                    issue: None,
                    kind: FeedbackKind::Doc,
                    page: "/".to_string(),
                    host: "localhost".to_string(),
                    widget_id: String::new(),
                    anchor: FeedbackAnchor::default(),
                    content: "Say what portable means.".to_string(),
                    author: "tester".to_string(),
                },
            )
            .unwrap();

        let hits =
            SearchIndex::build(&folio)
                .unwrap()
                .query("portable", &SearchFilter::default(), 10);

        let kinds: Vec<SearchKind> = hits.iter().map(|hit| hit.kind).collect();
        assert_eq!(kinds.len(), 3);
        for kind in [
            SearchKind::Decision,
            SearchKind::Interview,
            SearchKind::Feedback,
        ] {
            assert!(kinds.contains(&kind), "{kinds:?}");
        }
    }

    fn assert_each_word_finds(folio: &folio_application::Folio, kind: SearchKind, words: &[&str]) {
        let index = SearchIndex::build(folio).unwrap();
        let missed: Vec<&&str> = words
            .iter()
            .filter(|word| {
                let hits = index.query(word, &SearchFilter::default(), 10);
                !(hits.len() == 1
                    && hits[0].kind == kind
                    && hits[0].snippet.to_lowercase().contains(**word))
            })
            .collect();
        assert!(missed.is_empty(), "{missed:?}");
    }

    #[test]
    fn finds_every_text_of_a_decision() {
        use folio_application::input::NewDecision;
        use folio_domain::{DecisionContent, DecisionOption};

        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let list = |text: &str| vec![text.to_string()];
        let option =
            DecisionOption::create("walnut", "Maple", list("Birch"), list("Cedar")).unwrap();
        let content = DecisionContent::create(
            "Storage",
            "Aspen",
            list("Hazel"),
            vec![option],
            "walnut",
            "Willow",
            "Rowan",
            list("Linden"),
            list("Juniper"),
            list("Cypress"),
        )
        .unwrap();
        folio
            .create_decision(
                "acme",
                NewDecision {
                    content,
                    issue: None,
                    interview_id: None,
                    question_id: String::new(),
                    supersedes: None,
                    created_by: "tester".to_string(),
                    slug: None,
                },
            )
            .unwrap();

        assert_each_word_finds(
            &folio,
            SearchKind::Decision,
            &[
                "aspen", "hazel", "walnut", "maple", "birch", "cedar", "willow", "rowan", "linden",
                "juniper", "cypress",
            ],
        );
    }

    #[test]
    fn finds_every_text_of_an_interview() {
        use folio_application::input::{NewAnswer, NewInterview, NewQuestion};
        use folio_domain::{InterviewOption, InterviewTerm};

        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let interview = folio
            .create_interview(
                "acme",
                NewInterview {
                    topic: "Files".to_string(),
                    issue: None,
                    terms: vec![
                        InterviewTerm::create("Aspen", "Hazel", vec!["Walnut".to_string()])
                            .unwrap(),
                    ],
                    created_by: "tester".to_string(),
                },
            )
            .unwrap();
        let slug = interview.slug.as_str();
        folio
            .add_question(
                "acme",
                slug,
                NewQuestion {
                    title: "Maple".to_string(),
                    body: "Birch".to_string(),
                    options: vec![InterviewOption::create("cedar", "Willow").unwrap()],
                    deps: Vec::new(),
                    round: None,
                },
            )
            .unwrap();
        folio
            .recommend_question("acme", slug, "q1", "cedar".to_string(), "Rowan".to_string())
            .unwrap();
        folio
            .add_interview_message("acme", slug, "q1", "user".to_string(), "Linden".to_string())
            .unwrap();
        folio
            .answer_question(
                "acme",
                slug,
                "q1",
                NewAnswer {
                    option: None,
                    text: Some("Juniper".to_string()),
                },
            )
            .unwrap();

        assert_each_word_finds(
            &folio,
            SearchKind::Interview,
            &[
                "aspen", "hazel", "walnut", "maple", "birch", "cedar", "willow", "rowan", "linden",
                "juniper",
            ],
        );
    }

    #[test]
    fn finds_every_text_of_feedback() {
        use folio_application::input::{NewFeedback, NewFeedbackCorrection, NewFeedbackMessage};
        use folio_domain::{FeedbackAnchor, FeedbackKind};

        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        let feedback = folio
            .create_feedback(
                "acme",
                NewFeedback {
                    issue: None,
                    kind: FeedbackKind::Doc,
                    page: "/aspen".to_string(),
                    host: "localhost".to_string(),
                    widget_id: String::new(),
                    anchor: FeedbackAnchor::default(),
                    content: "Shorten this.\nHazel".to_string(),
                    author: "Walnut".to_string(),
                },
            )
            .unwrap();
        let id = feedback.id.as_str();
        folio
            .add_feedback_message(
                "acme",
                id,
                NewFeedbackMessage {
                    author: "Maple".to_string(),
                    content: "Birch".to_string(),
                },
            )
            .unwrap();
        folio
            .add_feedback_correction(
                "acme",
                id,
                NewFeedbackCorrection {
                    author: "Cedar".to_string(),
                    content: "Willow".to_string(),
                },
            )
            .unwrap();

        assert_each_word_finds(
            &folio,
            SearchKind::Feedback,
            &[
                "aspen", "hazel", "walnut", "maple", "birch", "cedar", "willow",
            ],
        );
    }

    #[test]
    fn leaves_deleted_records_out() {
        let folder = tempfile::tempdir().unwrap();
        let folio = folio_at(folder.path());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        for title in ["Work today", "Work later"] {
            folio.create_ticket("acme", titled(title)).unwrap();
        }
        let before = SearchIndex::build(&folio).unwrap();
        folio.delete_ticket("acme", "work-later").unwrap();

        let hits = SearchIndex::build(&folio)
            .unwrap()
            .query("work", &SearchFilter::default(), 10);

        assert!(before.is_stale(&folio).unwrap());
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].slug.as_deref(), Some("work-today"));
    }
}
