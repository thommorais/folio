use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use folio_domain::{
    AnswerKind, Decision, DecisionContent, DecisionOption, DecisionStatus, DomainError,
    DomainResult, Entry, EntryKind, Feedback, FeedbackAnchor, FeedbackKind, FeedbackStatus, Id,
    Interview, InterviewAction, InterviewAnswer, InterviewEvent, InterviewMessage, InterviewOption,
    InterviewQuestion, InterviewRecommendation, InterviewStatus, InterviewTerm, Knowledge, Plan,
    PlanStatus, Priority, Project, QuestionStatus, Size, Slug, Status, Ticket, Wayfinder,
};
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;

use crate::snapshot::MigrationSnapshot;

#[derive(Clone, Debug)]
pub struct PocketBaseReader {
    path: PathBuf,
}

impl PocketBaseReader {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn snapshot(&self) -> DomainResult<MigrationSnapshot> {
        let connection = Connection::open_with_flags(
            &self.path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(db_error)?;
        read_snapshot(&connection)
    }
}

#[derive(Default)]
struct Skipped {
    counts: BTreeMap<String, usize>,
}

impl Skipped {
    fn inc(&mut self, key: &str) {
        *self.counts.entry(key.to_string()).or_insert(0) += 1;
    }
}

struct RawProject {
    id: String,
    slug: String,
    name: String,
    descr: Option<String>,
    archived: i64,
    created: Option<String>,
    updated: Option<String>,
    domain_slug: String,
    domain_name: String,
    client_name: String,
}

struct RawIssue {
    id: String,
    project: String,
    plan: Option<String>,
    parent: Option<String>,
    slug: String,
    title: String,
    body: Option<String>,
    status: String,
    priority: String,
    size: Option<i64>,
    assignee: Option<String>,
    due_date: Option<String>,
    wayfinder: Option<String>,
    external_ref: Option<String>,
    position: i64,
    resolution: Option<String>,
    resolution_entry: Option<String>,
    archived: i64,
    created: Option<String>,
    updated: Option<String>,
    created_by: Option<String>,
    note: Option<String>,
}

struct RawPlan {
    id: String,
    project: String,
    issue: Option<String>,
    title: String,
    goal: Option<String>,
    status: String,
    tags: Option<String>,
    created: Option<String>,
    updated: Option<String>,
    created_by: Option<String>,
}

struct RawEntry {
    id: String,
    project: String,
    issue: Option<String>,
    plan: Option<String>,
    kind: String,
    slug: Option<String>,
    title: Option<String>,
    body: Option<String>,
    branch: Option<String>,
    pr: Option<String>,
    external_ref: Option<String>,
    meta: Option<String>,
    tags: Option<String>,
    created: Option<String>,
    updated: Option<String>,
    created_by: Option<String>,
}

struct RawDecision {
    id: String,
    project: String,
    number: i64,
    slug: String,
    title: String,
    content: Option<String>,
    status: String,
    version: i64,
    issue: Option<String>,
    interview: Option<String>,
    question: Option<String>,
    supersedes: Option<String>,
    superseded_by: Option<String>,
    decided_at: Option<String>,
    created_by: Option<String>,
    created: Option<String>,
    updated: Option<String>,
}

#[derive(Deserialize)]
struct LegacyDecisionContent {
    #[serde(default)]
    title: String,
    #[serde(default)]
    context: String,
    #[serde(default)]
    drivers: Vec<String>,
    #[serde(default)]
    options: Vec<LegacyDecisionOption>,
    #[serde(default)]
    chosen: String,
    #[serde(default)]
    outcome: String,
    #[serde(default)]
    why: String,
    #[serde(default)]
    positive: Vec<String>,
    #[serde(default)]
    negative: Vec<String>,
    #[serde(default)]
    links: Vec<String>,
}

#[derive(Deserialize)]
struct LegacyDecisionOption {
    #[serde(default)]
    k: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    pros: Vec<String>,
    #[serde(default)]
    cons: Vec<String>,
}

struct RawInterview {
    id: String,
    project: String,
    issue: Option<String>,
    topic: String,
    state: Option<String>,
    finished_at: Option<String>,
    created_by: Option<String>,
    created: Option<String>,
    updated: Option<String>,
}

#[derive(Default, Deserialize)]
struct LegacyInterviewState {
    #[serde(default)]
    terms: Vec<LegacyInterviewTerm>,
    #[serde(default)]
    questions: Vec<LegacyInterviewQuestion>,
}

#[derive(Deserialize)]
struct LegacyInterviewTerm {
    #[serde(default)]
    term: String,
    #[serde(default)]
    def: String,
    #[serde(default)]
    avoid: Vec<String>,
}

#[derive(Deserialize)]
struct LegacyInterviewQuestion {
    #[serde(default)]
    id: String,
    #[serde(default = "one")]
    round: u32,
    #[serde(default)]
    deps: Vec<String>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    options: Vec<LegacyInterviewOption>,
    #[serde(default)]
    rec: Option<LegacyInterviewRecommendation>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    durable: bool,
    #[serde(default)]
    answer: Option<LegacyInterviewAnswer>,
    #[serde(default)]
    thread: Vec<LegacyInterviewMessage>,
}

#[derive(Deserialize)]
struct LegacyInterviewOption {
    #[serde(default)]
    k: String,
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct LegacyInterviewRecommendation {
    #[serde(default)]
    option: String,
    #[serde(default)]
    why: String,
}

#[derive(Deserialize)]
struct LegacyInterviewAnswer {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    option: Option<String>,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Deserialize)]
struct LegacyInterviewMessage {
    #[serde(default)]
    role: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    at: Option<String>,
}

struct RawInterviewEvent {
    id: String,
    project: String,
    interview: String,
    seq: i64,
    at: Option<String>,
    actions: Option<String>,
    created: Option<String>,
    updated: Option<String>,
}

#[derive(Deserialize)]
struct LegacyInterviewAction {
    #[serde(default, rename = "type")]
    action: String,
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    option: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default, rename = "title")]
    title: Option<String>,
}

struct RawFeedbackDoc {
    id: String,
    project: String,
    issue: Option<String>,
    page: Option<String>,
    host: Option<String>,
    anchor: Option<String>,
    author: Option<String>,
    content: Option<String>,
    status: String,
    widget_id: Option<String>,
    created: Option<String>,
    updated: Option<String>,
}

struct RawFeedbackThread {
    id: String,
    project: String,
    issue: Option<String>,
    page: Option<String>,
    host: Option<String>,
    anchor: Option<String>,
    author: Option<String>,
    status: String,
    widget_id: Option<String>,
    created: Option<String>,
    updated: Option<String>,
}

struct RawFeedbackMessage {
    id: String,
    project: String,
    thread: String,
    author: Option<String>,
    content: Option<String>,
    created: Option<String>,
}

struct RawFeedbackCorrection {
    id: String,
    project: String,
    doc: String,
    author: Option<String>,
    content: Option<String>,
    status: String,
    created: Option<String>,
}

#[derive(Deserialize)]
struct LegacyFeedbackAnchor {
    #[serde(default)]
    xpath: String,
    #[serde(default, rename = "offsetRatio")]
    offset_ratio: Option<LegacyFeedbackOffset>,
}

#[derive(Deserialize)]
struct LegacyFeedbackOffset {
    #[serde(default)]
    x: f64,
    #[serde(default)]
    y: f64,
}

struct RawKnowledge {
    id: String,
    project: Option<String>,
    slug: String,
    title: String,
    body: Option<String>,
    tags: Option<String>,
    created: Option<String>,
    updated: Option<String>,
    created_by: Option<String>,
    symptom: Option<String>,
    errors: Option<String>,
    cause: Option<String>,
    fix: Option<String>,
    verification: Option<String>,
    source: Option<String>,
}

fn read_snapshot(connection: &Connection) -> DomainResult<MigrationSnapshot> {
    let mut skipped = Skipped::default();
    let users = load_users(connection)?;
    let tag_names = load_tag_names(connection)?;
    let issue_tags = load_join(connection, "journ_issue_tags", "issue", &tag_names)?;
    let entry_tags = load_join(connection, "journ_entry_tags", "entry", &tag_names)?;
    let links = load_links(connection)?;

    let projects = read_projects(connection, &mut skipped)?;
    let project_ids: HashSet<String> = projects
        .iter()
        .map(|project| project.id.to_string())
        .collect();

    let tickets = read_tickets(
        connection,
        &users,
        &issue_tags,
        &links,
        &project_ids,
        &mut skipped,
    )?;
    let plans = read_plans(connection, &users, &project_ids, &mut skipped)?;
    let entries = read_entries(connection, &users, &entry_tags, &project_ids, &mut skipped)?;
    let decisions = read_decisions(connection, &users, &project_ids, &mut skipped)?;
    let interviews = read_interviews(connection, &users, &project_ids, &mut skipped)?;
    let feedback = read_feedback(connection, &users, &project_ids, &mut skipped)?;
    let interview_events = read_interview_events(connection, &project_ids, &mut skipped)?;
    let knowledge = read_knowledge(connection, &users, &mut skipped)?;

    for (name, table) in [
        ("shares_out_of_scope", "journ_shares"),
        ("decision_versions", "journ_decision_versions"),
    ] {
        let count = count_rows(connection, table)?;
        if count > 0 {
            skipped.counts.insert(name.to_string(), count);
        }
    }

    Ok(MigrationSnapshot {
        projects,
        tickets,
        plans,
        entries,
        decisions,
        interviews,
        feedback,
        interview_events,
        knowledge,
        skipped: skipped.counts,
    })
}

fn read_projects(connection: &Connection, skipped: &mut Skipped) -> DomainResult<Vec<Project>> {
    let mut statement = connection
        .prepare(
            "select p.id, p.slug, p.name, p.descr, p.archived, p.created, p.updated,
                    d.slug as domain_slug, d.name as domain_name, c.name as client_name
             from journ_projects p
             join journ_domains d on d.id = p.domain
             join journ_clients c on c.id = d.client
             order by p.created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawProject {
                id: row.get("id")?,
                slug: row.get("slug")?,
                name: row.get("name")?,
                descr: row.get("descr")?,
                archived: row.get("archived")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
                domain_slug: row.get("domain_slug")?,
                domain_name: row.get("domain_name")?,
                client_name: row.get("client_name")?,
            })
        })
        .map_err(db_error)?;
    let raw: Vec<RawProject> = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut counts: HashMap<String, usize> = HashMap::new();
    for project in &raw {
        *counts.entry(project.slug.clone()).or_insert(0) += 1;
    }
    let mut used = HashSet::new();
    let mut projects = Vec::new();
    for project in raw {
        let base = if counts.get(&project.slug).copied().unwrap_or(0) > 1 {
            format!("{}-{}", project.slug, project.domain_slug)
        } else {
            project.slug.clone()
        };
        let Some(slug) = unique_slug(&base, &mut used) else {
            skipped.inc("invalid_project_slug");
            continue;
        };
        let mut record = Project::create(
            Id::new(project.id),
            slug,
            project.name,
            project.descr.unwrap_or_default(),
            time_or_now(project.created),
        )
        .map_err(|_| DomainError::Storage("invalid project".to_string()))?;
        record.client = project.client_name;
        record.domain = project.domain_name;
        record.audit.archived = project.archived != 0;
        record.updated_at = time_or_now(project.updated);
        projects.push(record);
    }
    Ok(projects)
}

fn read_tickets(
    connection: &Connection,
    users: &HashMap<String, String>,
    tags: &HashMap<String, Vec<String>>,
    links: &HashMap<String, (Vec<Id>, Vec<Id>)>,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Ticket>> {
    let mut statement = connection
        .prepare(
            "select id, project, plan, parent, slug, title, body, status, priority, size,
                    assignee, due_date, wayfinder, external_ref, position, resolution,
                    resolution_entry, archived, created, updated, created_by, note
             from journ_issues order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawIssue {
                id: row.get("id")?,
                project: row.get("project")?,
                plan: row.get("plan")?,
                parent: row.get("parent")?,
                slug: row.get("slug")?,
                title: row.get("title")?,
                body: row.get("body")?,
                status: row.get("status")?,
                priority: row.get("priority")?,
                size: row.get("size")?,
                assignee: row.get("assignee")?,
                due_date: row.get("due_date")?,
                wayfinder: row.get("wayfinder")?,
                external_ref: row.get("external_ref")?,
                position: row.get("position")?,
                resolution: row.get("resolution")?,
                resolution_entry: row.get("resolution_entry")?,
                archived: row.get("archived")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
                created_by: row.get("created_by")?,
                note: row.get("note")?,
            })
        })
        .map_err(db_error)?;
    let raw = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut used: HashMap<String, HashSet<String>> = HashMap::new();
    let mut tickets = Vec::new();
    for ticket in raw {
        if !project_ids.contains(&ticket.project) {
            skipped.inc("orphan_ticket");
            continue;
        }
        let used_slugs = used.entry(ticket.project.clone()).or_default();
        let Some(slug) = unique_slug(&ticket.slug, used_slugs) else {
            skipped.inc("invalid_ticket_slug");
            continue;
        };
        let status = Status::parse(&ticket.status).unwrap_or_else(|_| {
            skipped.inc("invalid_ticket_status");
            Status::Open
        });
        let priority = Priority::parse(&ticket.priority).unwrap_or_else(|_| {
            skipped.inc("invalid_ticket_priority");
            Priority::Medium
        });
        let size = match ticket.size {
            Some(value) if value > 0 => match Size::parse(value as u8) {
                Ok(size) => Some(size),
                Err(_) => {
                    skipped.inc("invalid_ticket_size");
                    None
                }
            },
            _ => None,
        };
        let wayfinder = match ticket.wayfinder.as_deref() {
            Some(value) if !value.trim().is_empty() => match Wayfinder::parse(value) {
                Ok(value) => Some(value),
                Err(_) => {
                    skipped.inc("invalid_wayfinder");
                    None
                }
            },
            _ => None,
        };
        let parent = non_empty_id(ticket.parent.as_deref())?;
        let plan = non_empty_id(ticket.plan.as_deref())?;
        let resolution_entry = non_empty_id(ticket.resolution_entry.as_deref())?;
        let created = time_or_now(ticket.created);
        let mut record = Ticket::create(
            Id::new(ticket.id.clone()),
            Id::new(ticket.project.clone()),
            slug,
            ticket.title,
            ticket.body.unwrap_or_default(),
            priority,
            size,
            parent,
            plan,
            tags.get(&ticket.id).cloned().unwrap_or_default(),
            ticket.note.unwrap_or_default(),
            created,
        )
        .map_err(|_| {
            skipped.inc("invalid_ticket");
            DomainError::Storage("invalid ticket".to_string())
        })?;
        record.status = status;
        record.resolution = ticket.resolution.unwrap_or_default();
        record.assignee = users
            .get(ticket.assignee.as_deref().unwrap_or_default())
            .cloned()
            .or(ticket.assignee)
            .unwrap_or_default();
        record.due_date = optional_time(ticket.due_date);
        record.external_ref = ticket.external_ref.unwrap_or_default();
        record.position = ticket.position;
        record.wayfinder = wayfinder;
        record.created_by = users
            .get(ticket.created_by.as_deref().unwrap_or_default())
            .cloned()
            .or(ticket.created_by)
            .unwrap_or_default();
        record.resolution_entry = resolution_entry;
        record.audit.archived = ticket.archived != 0;
        record.updated_at = time_or_now(ticket.updated);
        if let Some((blocks, relates)) = links.get(&ticket.id) {
            record.depends_on = blocks.clone();
            record.related_to = relates.clone();
        }
        tickets.push(record);
    }
    Ok(tickets)
}

fn read_plans(
    connection: &Connection,
    users: &HashMap<String, String>,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Plan>> {
    let mut statement = connection
        .prepare(
            "select id, project, issue, title, goal, status, tags, created, updated, created_by
             from journ_plans order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawPlan {
                id: row.get("id")?,
                project: row.get("project")?,
                issue: row.get("issue")?,
                title: row.get("title")?,
                goal: row.get("goal")?,
                status: row.get("status")?,
                tags: row.get("tags")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
                created_by: row.get("created_by")?,
            })
        })
        .map_err(db_error)?;
    let raw = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut used: HashMap<String, HashSet<String>> = HashMap::new();
    let mut plans = Vec::new();
    for plan in raw {
        if !project_ids.contains(&plan.project) {
            skipped.inc("orphan_plan");
            continue;
        }
        let base = match Slug::from_title(&plan.title) {
            Ok(slug) => slug,
            Err(_) => {
                skipped.inc("invalid_plan_slug");
                continue;
            }
        };
        let used_slugs = used.entry(plan.project.clone()).or_default();
        let Some(slug) = unique_slug(base.as_str(), used_slugs) else {
            skipped.inc("invalid_plan_slug");
            continue;
        };
        let status = PlanStatus::parse(&plan.status).unwrap_or_else(|_| {
            skipped.inc("invalid_plan_status");
            PlanStatus::Draft
        });
        let mut record = Plan::create(
            Id::new(plan.id),
            Id::new(plan.project.clone()),
            non_empty_id(plan.issue.as_deref())?,
            slug,
            plan.title,
            plan.goal.unwrap_or_default(),
            status,
            parse_tags_json(plan.tags.as_deref()),
            time_or_now(plan.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_plan");
            DomainError::Storage("invalid plan".to_string())
        })?;
        record.created_by = users
            .get(plan.created_by.as_deref().unwrap_or_default())
            .cloned()
            .or(plan.created_by)
            .unwrap_or_default();
        record.updated_at = time_or_now(plan.updated);
        plans.push(record);
    }
    Ok(plans)
}

fn read_entries(
    connection: &Connection,
    users: &HashMap<String, String>,
    tags: &HashMap<String, Vec<String>>,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Entry>> {
    let mut statement = connection
        .prepare(
            "select id, project, issue, plan, kind, slug, title, body, branch, pr, external_ref,
                    meta, tags, created, updated, created_by
             from journ_entries order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawEntry {
                id: row.get("id")?,
                project: row.get("project")?,
                issue: row.get("issue")?,
                plan: row.get("plan")?,
                kind: row.get("kind")?,
                slug: row.get("slug")?,
                title: row.get("title")?,
                body: row.get("body")?,
                branch: row.get("branch")?,
                pr: row.get("pr")?,
                external_ref: row.get("external_ref")?,
                meta: row.get("meta")?,
                tags: row.get("tags")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
                created_by: row.get("created_by")?,
            })
        })
        .map_err(db_error)?;
    let raw = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut used: HashMap<String, HashSet<String>> = HashMap::new();
    let mut entries = Vec::new();
    for entry in raw {
        if !project_ids.contains(&entry.project) {
            skipped.inc("orphan_entry");
            continue;
        }
        let kind = match EntryKind::parse(&entry.kind) {
            Ok(kind) => kind,
            Err(_) => {
                skipped.inc("unknown_entry_kind");
                continue;
            }
        };
        let slug = if kind.is_addressable() {
            let base = match entry.slug.as_deref() {
                Some(value) if !value.trim().is_empty() => match Slug::parse(value) {
                    Ok(slug) => slug,
                    Err(_) => match Slug::from_title(entry.title.as_deref().unwrap_or_default()) {
                        Ok(slug) => slug,
                        Err(_) => {
                            skipped.inc("invalid_entry_slug");
                            continue;
                        }
                    },
                },
                _ => match Slug::from_title(entry.title.as_deref().unwrap_or_default()) {
                    Ok(slug) => slug,
                    Err(_) => {
                        skipped.inc("invalid_entry_slug");
                        continue;
                    }
                },
            };
            let key = format!("{}:{}", entry.project, kind.as_str());
            let used_slugs = used.entry(key).or_default();
            match unique_slug(base.as_str(), used_slugs) {
                Some(slug) => Some(slug),
                None => {
                    skipped.inc("invalid_entry_slug");
                    continue;
                }
            }
        } else {
            None
        };
        let mut meta = parse_meta(entry.meta.as_deref());
        if kind == EntryKind::Handoff && !meta.contains_key("outcome") {
            meta.insert("outcome".to_string(), "succeeded".to_string());
            skipped.inc("handoff_outcome_defaulted");
        }
        let mut record = Entry::create(
            Id::new(entry.id.clone()),
            Id::new(entry.project.clone()),
            non_empty_id(entry.issue.as_deref())?,
            non_empty_id(entry.plan.as_deref())?,
            kind,
            slug,
            entry.title.unwrap_or_default(),
            entry.body.unwrap_or_default(),
            tags.get(&entry.id)
                .cloned()
                .unwrap_or_else(|| parse_tags_json(entry.tags.as_deref())),
            meta,
            time_or_now(entry.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_entry");
            DomainError::Storage("invalid entry".to_string())
        })?;
        record.branch = entry.branch.unwrap_or_default();
        record.pr = entry.pr.unwrap_or_default();
        record.external_ref = entry.external_ref.unwrap_or_default();
        record.created_by = users
            .get(entry.created_by.as_deref().unwrap_or_default())
            .cloned()
            .or(entry.created_by)
            .unwrap_or_default();
        record.updated_at = time_or_now(entry.updated);
        entries.push(record);
    }
    Ok(entries)
}

fn read_decisions(
    connection: &Connection,
    users: &HashMap<String, String>,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Decision>> {
    let mut statement = connection
        .prepare(
            "select id, project, number, slug, title, content, status, version, issue, interview,
                    question, supersedes, superseded_by, decided_at, created_by, created, updated
             from journ_decisions order by number",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawDecision {
                id: row.get("id")?,
                project: row.get("project")?,
                number: row.get("number")?,
                slug: row.get("slug")?,
                title: row.get("title")?,
                content: row.get("content")?,
                status: row.get("status")?,
                version: row.get("version")?,
                issue: row.get("issue")?,
                interview: row.get("interview")?,
                question: row.get("question")?,
                supersedes: row.get("supersedes")?,
                superseded_by: row.get("superseded_by")?,
                decided_at: row.get("decided_at")?,
                created_by: row.get("created_by")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
            })
        })
        .map_err(db_error)?;
    let raw = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut used: HashMap<String, HashSet<String>> = HashMap::new();
    let mut decisions = Vec::new();
    for decision in raw {
        if !project_ids.contains(&decision.project) {
            skipped.inc("orphan_decision");
            continue;
        }
        if decision.number <= 0 {
            skipped.inc("invalid_decision_number");
            continue;
        }
        let base = match Slug::parse(&decision.slug) {
            Ok(slug) => slug,
            Err(_) => match Slug::from_title(&decision.title) {
                Ok(slug) => slug,
                Err(_) => {
                    skipped.inc("invalid_decision_slug");
                    continue;
                }
            },
        };
        let used_slugs = used.entry(decision.project.clone()).or_default();
        let Some(slug) = unique_slug(base.as_str(), used_slugs) else {
            skipped.inc("invalid_decision_slug");
            continue;
        };
        let legacy = decision
            .content
            .as_deref()
            .and_then(|value| serde_json::from_str::<LegacyDecisionContent>(value).ok());
        let content = match legacy {
            Some(content) => match legacy_content(content) {
                Ok(content) => content,
                Err(_) => {
                    skipped.inc("invalid_decision");
                    continue;
                }
            },
            None => {
                skipped.inc("invalid_decision");
                continue;
            }
        };
        let issue_id = non_empty_id(decision.issue.as_deref())?;
        let supersedes = non_empty_id(decision.supersedes.as_deref())?;
        let status = DecisionStatus::parse(&decision.status).unwrap_or_else(|_| {
            skipped.inc("invalid_decision_status");
            DecisionStatus::Proposed
        });
        let mut record = Decision::create(
            Id::new(decision.id),
            Id::new(decision.project),
            decision.number as u32,
            slug,
            content,
            issue_id,
            decision.interview.filter(|value| !value.is_empty()),
            decision.question.unwrap_or_default(),
            supersedes,
            users
                .get(decision.created_by.as_deref().unwrap_or_default())
                .cloned()
                .or(decision.created_by)
                .unwrap_or_default(),
            time_or_now(decision.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_decision");
            DomainError::Storage("invalid decision".to_string())
        })?;
        record.status = status;
        record.version = if decision.version > 0 {
            decision.version as u32
        } else {
            1
        };
        record.decided_at = optional_time(decision.decided_at);
        record.superseded_by = non_empty_id(decision.superseded_by.as_deref())?;
        record.updated_at = time_or_now(decision.updated);
        decisions.push(record);
    }
    Ok(decisions)
}

fn legacy_content(content: LegacyDecisionContent) -> DomainResult<DecisionContent> {
    let options = content
        .options
        .into_iter()
        .map(|option| DecisionOption::create(option.k, option.text, option.pros, option.cons))
        .collect::<DomainResult<Vec<_>>>()?;
    DecisionContent::create(
        content.title,
        content.context,
        content.drivers,
        options,
        content.chosen,
        content.outcome,
        content.why,
        content.positive,
        content.negative,
        content.links,
    )
}

fn read_interviews(
    connection: &Connection,
    users: &HashMap<String, String>,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Interview>> {
    let mut statement = connection
        .prepare(
            "select id, project, issue, topic, state, finished_at, created_by, created, updated
             from journ_interviews order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawInterview {
                id: row.get("id")?,
                project: row.get("project")?,
                issue: row.get("issue")?,
                topic: row.get("topic")?,
                state: row.get("state")?,
                finished_at: row.get("finished_at")?,
                created_by: row.get("created_by")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
            })
        })
        .map_err(db_error)?;
    let raw = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut used: HashMap<String, HashSet<String>> = HashMap::new();
    let mut interviews = Vec::new();
    for interview in raw {
        if !project_ids.contains(&interview.project) {
            skipped.inc("orphan_interview");
            continue;
        }
        let state = interview
            .state
            .as_deref()
            .and_then(|value| serde_json::from_str::<LegacyInterviewState>(value).ok())
            .unwrap_or_default();
        let base = match Slug::from_title(&interview.topic) {
            Ok(slug) => slug,
            Err(_) => {
                skipped.inc("invalid_interview_slug");
                continue;
            }
        };
        let used_slugs = used.entry(interview.project.clone()).or_default();
        let Some(slug) = unique_slug(base.as_str(), used_slugs) else {
            skipped.inc("invalid_interview_slug");
            continue;
        };
        let terms = state
            .terms
            .into_iter()
            .filter_map(|term| {
                InterviewTerm::create(term.term, term.def, term.avoid)
                    .map_err(|_| skipped.inc("invalid_interview_term"))
                    .ok()
            })
            .collect::<Vec<_>>();
        let questions = state
            .questions
            .into_iter()
            .filter_map(|question| match legacy_question(question) {
                Ok(question) => Some(question),
                Err(_) => {
                    skipped.inc("invalid_interview_question");
                    None
                }
            })
            .collect::<Vec<_>>();
        let finished_at = optional_time(interview.finished_at);
        let mut record = Interview::create(
            Id::new(interview.id),
            Id::new(interview.project),
            slug,
            interview.topic,
            non_empty_id(interview.issue.as_deref())?,
            users
                .get(interview.created_by.as_deref().unwrap_or_default())
                .cloned()
                .or(interview.created_by)
                .unwrap_or_default(),
            time_or_now(interview.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_interview");
            DomainError::Storage("invalid interview".to_string())
        })?;
        record.terms = terms;
        record.questions = questions;
        record.status = if finished_at.is_some() {
            InterviewStatus::Completed
        } else {
            InterviewStatus::Active
        };
        record.finished_at = finished_at;
        record.updated_at = time_or_now(interview.updated);
        interviews.push(record);
    }
    Ok(interviews)
}

fn legacy_question(question: LegacyInterviewQuestion) -> DomainResult<InterviewQuestion> {
    let options = question
        .options
        .into_iter()
        .map(|option| InterviewOption::create(option.k, option.text))
        .collect::<DomainResult<Vec<_>>>()?;
    let mut record = InterviewQuestion::create(
        question.id,
        question.round,
        question.deps,
        question.title,
        question.body,
        options,
    )?;
    record.durable = question.durable;
    record.recommendation = question.rec.map(|recommendation| InterviewRecommendation {
        option: recommendation.option,
        why: recommendation.why,
    });
    record.status = match QuestionStatus::parse(&question.status) {
        Ok(status) => status,
        Err(_) => {
            if question.answer.is_some() {
                QuestionStatus::Answered
            } else {
                QuestionStatus::Open
            }
        }
    };
    record.answer = match question.answer {
        Some(answer) => Some(InterviewAnswer {
            kind: AnswerKind::parse(&answer.kind).unwrap_or(AnswerKind::Option),
            option: answer.option,
            text: answer.text,
        }),
        None => None,
    };
    record.thread = question
        .thread
        .into_iter()
        .filter_map(|message| {
            message.at.and_then(|at| {
                DateTime::parse_from_rfc3339(&at)
                    .ok()
                    .map(|at| InterviewMessage {
                        role: message.role,
                        body: message.body,
                        at: at.with_timezone(&Utc),
                    })
            })
        })
        .collect();
    Ok(record)
}

fn one() -> u32 {
    1
}

fn read_feedback(
    connection: &Connection,
    users: &HashMap<String, String>,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Feedback>> {
    let messages = read_feedback_messages(connection, users)?;
    let corrections = read_feedback_corrections(connection, users)?;
    let mut docs = Vec::new();
    let mut statement = connection
        .prepare(
            "select id, project, issue, page, host, anchor, author, content, status, widget_id,
                    created, updated
             from journ_feedback_docs order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawFeedbackDoc {
                id: row.get("id")?,
                project: row.get("project")?,
                issue: row.get("issue")?,
                page: row.get("page")?,
                host: row.get("host")?,
                anchor: row.get("anchor")?,
                author: row.get("author")?,
                content: row.get("content")?,
                status: row.get("status")?,
                widget_id: row.get("widget_id")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
            })
        })
        .map_err(db_error)?;
    for doc in rows.collect::<Result<Vec<_>, _>>().map_err(db_error)? {
        if !project_ids.contains(&doc.project) {
            skipped.inc("orphan_feedback");
            continue;
        }
        let mut value = Feedback::create(
            Id::new(doc.id.clone()),
            Id::new(doc.project),
            non_empty_id(doc.issue.as_deref())?,
            FeedbackKind::Doc,
            doc.page.unwrap_or_default(),
            doc.host.unwrap_or_default(),
            doc.widget_id.unwrap_or_default(),
            legacy_anchor(doc.anchor.as_deref()),
            author(users, doc.author),
            doc.content.unwrap_or_default(),
            time_or_now(doc.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_feedback");
            DomainError::Storage("invalid feedback".to_string())
        })?;
        value.status = FeedbackStatus::parse(&doc.status).unwrap_or(FeedbackStatus::Open);
        value.updated_at = time_or_now(doc.updated);
        if let Some(items) = corrections.get(&doc.id) {
            for correction in items {
                value.add_correction(
                    correction.0.clone(),
                    correction.1.clone(),
                    correction.2.clone(),
                    correction.3,
                )?;
            }
        }
        docs.push(value);
    }

    let mut statement = connection
        .prepare(
            "select id, project, issue, page, host, anchor, author, status, widget_id,
                    created, updated
             from journ_feedback_threads order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawFeedbackThread {
                id: row.get("id")?,
                project: row.get("project")?,
                issue: row.get("issue")?,
                page: row.get("page")?,
                host: row.get("host")?,
                anchor: row.get("anchor")?,
                author: row.get("author")?,
                status: row.get("status")?,
                widget_id: row.get("widget_id")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
            })
        })
        .map_err(db_error)?;
    for thread in rows.collect::<Result<Vec<_>, _>>().map_err(db_error)? {
        if !project_ids.contains(&thread.project) {
            skipped.inc("orphan_feedback");
            continue;
        }
        let mut value = Feedback::create(
            Id::new(thread.id.clone()),
            Id::new(thread.project),
            non_empty_id(thread.issue.as_deref())?,
            FeedbackKind::Thread,
            thread.page.unwrap_or_default(),
            thread.host.unwrap_or_default(),
            thread.widget_id.unwrap_or_default(),
            legacy_anchor(thread.anchor.as_deref()),
            author(users, thread.author),
            String::new(),
            time_or_now(thread.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_feedback");
            DomainError::Storage("invalid feedback".to_string())
        })?;
        value.status = FeedbackStatus::parse(&thread.status).unwrap_or(FeedbackStatus::Open);
        value.updated_at = time_or_now(thread.updated);
        if let Some(items) = messages.get(&thread.id) {
            for message in items {
                value.add_message(
                    message.0.clone(),
                    message.1.clone(),
                    message.2.clone(),
                    message.3,
                )?;
            }
        }
        docs.push(value);
    }
    Ok(docs)
}

type FeedbackItems = HashMap<String, Vec<(String, String, String, DateTime<Utc>)>>;

fn read_feedback_messages(
    connection: &Connection,
    users: &HashMap<String, String>,
) -> DomainResult<FeedbackItems> {
    let mut statement = connection
        .prepare(
            "select id, project, thread, author, content, created
             from journ_feedback_messages order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawFeedbackMessage {
                id: row.get("id")?,
                project: row.get("project")?,
                thread: row.get("thread")?,
                author: row.get("author")?,
                content: row.get("content")?,
                created: row.get("created")?,
            })
        })
        .map_err(db_error)?;
    let mut map: FeedbackItems = HashMap::new();
    for message in rows.collect::<Result<Vec<_>, _>>().map_err(db_error)? {
        if let Some(content) = message.content
            && !content.trim().is_empty()
        {
            map.entry(message.thread).or_default().push((
                message.id,
                author(users, message.author),
                content,
                time_or_now(message.created),
            ));
        }
        let _ = message.project;
    }
    Ok(map)
}

fn read_feedback_corrections(
    connection: &Connection,
    users: &HashMap<String, String>,
) -> DomainResult<FeedbackItems> {
    let mut statement = connection
        .prepare(
            "select id, project, doc, author, content, status, created
             from journ_feedback_corrections order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawFeedbackCorrection {
                id: row.get("id")?,
                project: row.get("project")?,
                doc: row.get("doc")?,
                author: row.get("author")?,
                content: row.get("content")?,
                status: row.get("status")?,
                created: row.get("created")?,
            })
        })
        .map_err(db_error)?;
    let mut map: FeedbackItems = HashMap::new();
    for correction in rows.collect::<Result<Vec<_>, _>>().map_err(db_error)? {
        if let Some(content) = correction.content
            && !content.trim().is_empty()
        {
            map.entry(correction.doc).or_default().push((
                correction.id,
                author(users, correction.author),
                content,
                time_or_now(correction.created),
            ));
        }
        let _ = correction.project;
        let _ = correction.status;
    }
    Ok(map)
}

fn legacy_anchor(value: Option<&str>) -> FeedbackAnchor {
    let Some(value) = value else {
        return FeedbackAnchor::default();
    };
    let Ok(anchor) = serde_json::from_str::<LegacyFeedbackAnchor>(value) else {
        return FeedbackAnchor::default();
    };
    FeedbackAnchor {
        xpath: anchor.xpath,
        x: anchor
            .offset_ratio
            .as_ref()
            .map(|offset| offset.x)
            .unwrap_or(0.0),
        y: anchor
            .offset_ratio
            .as_ref()
            .map(|offset| offset.y)
            .unwrap_or(0.0),
    }
}

fn author(users: &HashMap<String, String>, value: Option<String>) -> String {
    value
        .as_deref()
        .and_then(|id| users.get(id).cloned())
        .or(value)
        .unwrap_or_default()
}

fn read_interview_events(
    connection: &Connection,
    project_ids: &HashSet<String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<InterviewEvent>> {
    let mut statement = connection
        .prepare(
            "select id, project, interview, seq, at, actions, created, updated
             from journ_interview_events order by seq",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawInterviewEvent {
                id: row.get("id")?,
                project: row.get("project")?,
                interview: row.get("interview")?,
                seq: row.get("seq")?,
                at: row.get("at")?,
                actions: row.get("actions")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
            })
        })
        .map_err(db_error)?;
    let mut events = Vec::new();
    for event in rows.collect::<Result<Vec<_>, _>>().map_err(db_error)? {
        if !project_ids.contains(&event.project) {
            skipped.inc("orphan_interview_event");
            continue;
        }
        if event.seq <= 0 {
            skipped.inc("invalid_interview_event");
            continue;
        }
        let actions = event
            .actions
            .as_deref()
            .and_then(|value| serde_json::from_str::<Vec<LegacyInterviewAction>>(value).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|action| InterviewAction {
                action: action.action,
                question_id: action.q,
                answer_kind: action.kind,
                option: action.option,
                text: action.text,
                title: action.title,
            })
            .collect::<Vec<_>>();
        if actions.is_empty() {
            skipped.inc("invalid_interview_event");
            continue;
        }
        let at = optional_time(event.at.clone())
            .or_else(|| optional_time(event.created.clone()))
            .unwrap_or_else(Utc::now);
        let mut record = InterviewEvent::create(
            Id::new(event.id),
            Id::new(event.project),
            Id::new(event.interview),
            event.seq as u32,
            at,
            actions,
        )
        .map_err(|_| {
            skipped.inc("invalid_interview_event");
            DomainError::Storage("invalid interview event".to_string())
        })?;
        record.created_at = time_or_now(event.created);
        record.updated_at = time_or_now(event.updated);
        events.push(record);
    }
    Ok(events)
}

fn read_knowledge(
    connection: &Connection,
    users: &HashMap<String, String>,
    skipped: &mut Skipped,
) -> DomainResult<Vec<Knowledge>> {
    let mut statement = connection
        .prepare(
            "select id, project, slug, title, body, tags, created, updated, created_by,
                    symptom, errors, cause, fix, verification, source
             from journ_knowledge order by created",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(RawKnowledge {
                id: row.get("id")?,
                project: row.get("project")?,
                slug: row.get("slug")?,
                title: row.get("title")?,
                body: row.get("body")?,
                tags: row.get("tags")?,
                created: row.get("created")?,
                updated: row.get("updated")?,
                created_by: row.get("created_by")?,
                symptom: row.get("symptom")?,
                errors: row.get("errors")?,
                cause: row.get("cause")?,
                fix: row.get("fix")?,
                verification: row.get("verification")?,
                source: row.get("source")?,
            })
        })
        .map_err(db_error)?;
    let raw = rows.collect::<Result<Vec<_>, _>>().map_err(db_error)?;
    let mut used = HashSet::new();
    let mut notes = Vec::new();
    for note in raw {
        let base = match Slug::parse(&note.slug) {
            Ok(slug) => slug,
            Err(_) => match Slug::from_title(&note.title) {
                Ok(slug) => slug,
                Err(_) => {
                    skipped.inc("invalid_knowledge_slug");
                    continue;
                }
            },
        };
        let Some(slug) = unique_slug(base.as_str(), &mut used) else {
            skipped.inc("invalid_knowledge_slug");
            continue;
        };
        let mut meta = BTreeMap::new();
        if let Some(project) = note.project.filter(|value| !value.is_empty()) {
            meta.insert("source_project".to_string(), project);
        }
        let mut record = Knowledge::create(
            Id::new(note.id),
            slug,
            note.title,
            note.body.unwrap_or_default(),
            parse_tags_json(note.tags.as_deref()),
            meta,
            time_or_now(note.created),
        )
        .map_err(|_| {
            skipped.inc("invalid_knowledge");
            DomainError::Storage("invalid knowledge".to_string())
        })?;
        record.symptom = note.symptom.unwrap_or_default();
        record.errors = parse_string_array(note.errors.as_deref());
        record.cause = note.cause.unwrap_or_default();
        record.fix = note.fix.unwrap_or_default();
        record.verification = note.verification.unwrap_or_default();
        record.source = note.source.unwrap_or_default();
        record.created_by = users
            .get(note.created_by.as_deref().unwrap_or_default())
            .cloned()
            .or(note.created_by)
            .unwrap_or_default();
        record.updated_at = time_or_now(note.updated);
        notes.push(record);
    }
    Ok(notes)
}

fn load_users(connection: &Connection) -> DomainResult<HashMap<String, String>> {
    let mut statement = connection
        .prepare("select id, email, name from users")
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            let id: String = row.get("id")?;
            let email: Option<String> = row.get("email")?;
            let name: Option<String> = row.get("name")?;
            Ok((
                id,
                email
                    .filter(|value| !value.is_empty())
                    .or(name)
                    .unwrap_or_default(),
            ))
        })
        .map_err(db_error)?;
    rows.collect::<Result<HashMap<_, _>, _>>().map_err(db_error)
}

fn load_tag_names(connection: &Connection) -> DomainResult<HashMap<String, String>> {
    let mut statement = connection
        .prepare("select id, name from journ_tags")
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>("id")?, row.get::<_, String>("name")?))
        })
        .map_err(db_error)?;
    rows.collect::<Result<HashMap<_, _>, _>>().map_err(db_error)
}

fn load_join(
    connection: &Connection,
    table: &str,
    key: &str,
    tag_names: &HashMap<String, String>,
) -> DomainResult<HashMap<String, Vec<String>>> {
    let sql = format!("select {key} as target, tag from {table}");
    let mut statement = connection.prepare(&sql).map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>("target")?,
                row.get::<_, String>("tag")?,
            ))
        })
        .map_err(db_error)?;
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for row in rows {
        let (target, tag) = row.map_err(db_error)?;
        if let Some(name) = tag_names.get(&tag) {
            let values = map.entry(target).or_default();
            if !values.contains(name) {
                values.push(name.clone());
            }
        }
    }
    Ok(map)
}

type LinkMap = HashMap<String, (Vec<Id>, Vec<Id>)>;

fn load_links(connection: &Connection) -> DomainResult<LinkMap> {
    let mut statement = connection
        .prepare("select \"from\" as source, \"to\" as target, kind from journ_issue_links")
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>("source")?,
                row.get::<_, String>("target")?,
                row.get::<_, String>("kind")?,
            ))
        })
        .map_err(db_error)?;
    let mut map: LinkMap = HashMap::new();
    for row in rows {
        let (source, target, kind) = row.map_err(db_error)?;
        let entry = map.entry(source).or_default();
        match kind.as_str() {
            "blocks" => entry.0.push(Id::new(target)),
            "relates" => entry.1.push(Id::new(target)),
            _ => {}
        }
    }
    Ok(map)
}

fn count_rows(connection: &Connection, table: &str) -> DomainResult<usize> {
    let sql = format!("select count(*) from {table}");
    let count: i64 = connection
        .query_row(&sql, [], |row| row.get(0))
        .map_err(db_error)?;
    Ok(count as usize)
}

fn unique_slug(value: &str, used: &mut HashSet<String>) -> Option<Slug> {
    let base = Slug::parse(value).ok()?;
    if used.insert(base.to_string()) {
        return Some(base);
    }
    for suffix in 2..1000 {
        let candidate = Slug::parse(&format!("{}-{suffix}", base.as_str())).ok()?;
        if used.insert(candidate.to_string()) {
            return Some(candidate);
        }
    }
    None
}

fn non_empty_id(value: Option<&str>) -> DomainResult<Option<Id>> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(Some(Id::parse(value)?)),
        _ => Ok(None),
    }
}

fn parse_tags_json(value: Option<&str>) -> Vec<String> {
    value
        .and_then(|value| serde_json::from_str::<Vec<String>>(value).ok())
        .unwrap_or_default()
}

fn parse_string_array(value: Option<&str>) -> Vec<String> {
    value
        .and_then(|value| serde_json::from_str::<Vec<String>>(value).ok())
        .unwrap_or_default()
}

fn parse_meta(value: Option<&str>) -> BTreeMap<String, String> {
    let Some(value) = value else {
        return BTreeMap::new();
    };
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(value)
    else {
        return BTreeMap::new();
    };
    map.into_iter()
        .map(|(key, value)| {
            let value = match value {
                serde_json::Value::String(text) => text,
                other => other.to_string(),
            };
            (key, value)
        })
        .collect()
}

fn optional_time(value: Option<String>) -> Option<DateTime<Utc>> {
    value.and_then(|value| {
        if value.trim().is_empty() {
            None
        } else {
            DateTime::parse_from_rfc3339(&value)
                .ok()
                .map(|date| date.with_timezone(&Utc))
        }
    })
}

fn time_or_now(value: Option<String>) -> DateTime<Utc> {
    optional_time(value).unwrap_or_else(Utc::now)
}

fn db_error(error: rusqlite::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}
