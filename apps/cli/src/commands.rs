use folio_application::PurgeFilter;
use folio_domain::audit::Archived;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use flate2::Compression;
use flate2::write::GzEncoder;
use folio_adapter_claude::ClaudeSource;
use folio_adapter_codex::CodexSource;
use folio_adapter_git::GitSync;
use folio_adapter_markdown::MarkdownStore;
use folio_application::capture::{CaptureSource, ParseOptions, SessionRef};
use folio_application::ports::{
    DecisionStore, EntryStore, FeedbackStore, InterviewStore, KnowledgeStore, ProjectStore,
    SessionBlobStore, SessionEventStore, SessionStore, SyncPort, TicketStore, WorkspaceStore,
};
use folio_application::{
    DecisionFilter, EntryOrigin, EntryUpdate, FeedbackFilter, InterviewFilter, KnowledgeFilter,
    KnowledgeUpdate, NewAnswer, NewDecision, NewEntry, NewFeedback, NewFeedbackCorrection,
    NewFeedbackMessage, NewInterview, NewKnowledge, NewPlan, NewQuestion, NewTicket, PlanUpdate,
    ProjectUpdate, Target, TicketUpdate,
};
use folio_domain::{
    CapturePolicy, DecisionContent, DecisionOption, DecisionStatus, DomainError, EntryFilter,
    EntryKind, FeedbackAnchor, FeedbackKind, FeedbackStatus, HandoffOutcome, Id, InterviewOption,
    InterviewStatus, InterviewTerm, PlanFilter, PlanStatus, Priority, QuestionStatus, SearchKind,
    Session, SessionStatus, Size, Slug, Status, TicketFilter, Wayfinder,
};
use folio_search::{SearchFilter, SearchIndex};

use crate::cli::{
    CrystalCommand,
    Agent, CaptureCommand, Classify, Cli, Command, DecisionCommand, Drafting, EntryCommand, Evidence,
    FeedbackCommand, HandoffCommand, InterviewCommand, KnowledgeCommand, LinkCommand, LogCommand, Page,
    PlanCommand, ProjectCommand, IntegrationsCommand, ReviewCommand, SessionCommand, SkillsCommand, SyncCommand,
    TicketCommand, WorklogCommand,
};
use crate::consent;
use crate::transfer;
use folio_application::{Candidate, CandidateKind};
use folio_domain::relation::RelationKind;
use folio_domain::flags::{Flag, FlagKind, FlagLimits};
use crate::observation::{self, Observation};
use crate::context;
use folio_domain::session::{CAPTURE, CAPTURED_LATER, CAPTURED_LIVE, CAPTURED_NOTHING, LIVE_CAPTURE};
use folio_domain::classification::classification;
use crate::draft;
use crate::export;
use crate::failure::Failure;
use crate::integrations;
use crate::marker;
use crate::output;
use crate::patch;
use crate::runtime;
use crate::scope;
use crate::usage;

const SEARCH_LIMIT: u32 = 100;
const PULL_REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

pub fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::Init {
            name,
            path,
            agent,
            hooks,
            project,
            git,
            force,
            connect,
        } => init(Init {
            root: cli.root,
            name,
            path,
            agent,
            hooks,
            project,
            git,
            force,
            connect,
        }),
        Command::Use {
            project,
            clear,
            here,
        } => select_project(cli.root, project, clear, here),
        Command::Status => status(cli.root),
        Command::Stats { since } => stats(cli.root, since),
        Command::Backfill { dry_run } => backfill(cli.root, dry_run),
        Command::Purge {
            project,
            older_than,
            yes,
        } => purge(cli.root, project, older_than, yes),
        Command::Doctor => doctor(cli.root),
        Command::Project { command } => project(cli.root, command),
        Command::Ticket { scope, command } => ticket(cli.root, scope.project, command),
        Command::Plan { scope, command } => plan(cli.root, scope.project, command),
        Command::Doc { scope, command } => {
            entries(cli.root, scope.project, EntryKind::Doc, command)
        }
        Command::Journal { scope, command } => {
            entries(cli.root, scope.project, EntryKind::Journal, command)
        }
        Command::Log { scope, command } => logs(cli.root, scope.project, command),
        Command::Worklog { scope, command } => worklog(cli.root, scope.project, command),
        Command::Review { scope, command } => review(cli.root, scope.project, command),
        Command::Handoff { scope, command } => handoffs(cli.root, scope.project, command),
        Command::Handoffs {
            scope,
            ticket,
            all,
            page,
        } => handoffs(
            cli.root,
            scope.project,
            HandoffCommand::List {
                ticket,
                all,
                archived: false,
                page,
            },
        ),
        Command::Stop {
            scope,
            ticket,
            note,
            drafting,
            outcome,
            allow_dirty,
        } => stop(
            cli.root,
            scope.project,
            ticket,
            note,
            drafting,
            outcome,
            allow_dirty,
        ),
        Command::Resume {
            scope,
            ticket,
            compact,
        } => resume(cli.root, scope.project, ticket, compact),
        Command::Search {
            query,
            scope,
            all,
            as_of,
            kind,
            tags,
            page,
        } => search(cli.root, query, scope.project, all, as_of, kind, tags, page),
        Command::Tags { scope } => {
            let root = workspace_root(cli.root)?;
            let project = scope::require(&root, scope.project)?;
            output::tag_counts(&runtime::build(root).tag_counts(&project)?);
            Ok(())
        }
        Command::Knowledge { command } => knowledge(cli.root, command),
        Command::Sync { command } => sync(cli.root, command),
        Command::Flags {
            scope,
            stale_days,
            orphan_days,
        } => list_flags(cli.root, scope.project, stale_days, orphan_days),
        Command::Context {
            scope,
            ticket,
            rules,
        } => context(cli.root, scope.project, ticket, rules),
        Command::Distill {
            session,
            scope,
            candidates,
            apply,
        } => distill(cli.root, scope.project, &session, &candidates, apply),
        Command::Crystal { scope, command } => crystal(cli.root, scope.project, command),
        Command::Export { scope, dir } => {
            let root = workspace_root(cli.root)?;
            let project = scope::require(&root, scope.project)?;
            let _lock = runtime::lock(root.clone())?;
            let found = resolve_project(&MarkdownStore::new(root.clone()), &project)?;
            let count = transfer::export(&root, found.slug.as_str(), &dir)?;
            output::transferred("exported", found.slug.as_str(), count);
            Ok(())
        }
        Command::Import { dir } => {
            let root = workspace_root(cli.root)?;
            let _lock = runtime::lock(root.clone())?;
            let (slug, count) = transfer::import(&root, &dir)?;
            output::transferred("imported", &slug, count);
            Ok(())
        }
        Command::Link { scope, command } => link(cli.root, scope.project, command),
        Command::Pin {
            scope,
            reference,
            kind,
        } => pin(cli.root, scope.project, reference, kind, true),
        Command::Unpin {
            scope,
            reference,
            kind,
        } => pin(cli.root, scope.project, Some(reference), kind, false),
        Command::Connect { skill } => {
            connect(skill);
            Ok(())
        }
        Command::Integrations {
            command: IntegrationsCommand::List,
        } => {
            output::integrations(&integrations::registry()?);
            Ok(())
        }
        Command::Skills { command } => {
            let reference = command.and_then(|SkillsCommand::Get { reference }| reference);
            if reference.as_deref() == Some("behavior") {
                print!("{}", include_str!("../BEHAVIOR.md"));
                return Ok(());
            }
            if reference.is_some() {
                eprintln!("folio: the guide is one page, so this prints all of it");
            }
            skills()
        }
        Command::Decision { scope, command } => decision(cli.root, scope.project, command),
        Command::Interview { scope, command } => interview(cli.root, scope.project, command),
        Command::Feedback { scope, command } => feedback(cli.root, scope.project, command),
        Command::Claim {
            ticket,
            scope,
            ttl_minutes,
            session,
            force,
        } => claim(cli.root, scope.project, ticket, ttl_minutes, session, force),
        Command::Release { ticket, scope } => release(cli.root, scope.project, ticket),
        Command::Claims { scope } => claims(cli.root, scope.project),
        Command::Note {
            body,
            scope,
            ticket,
            plan,
            kind,
            title,
            tags,
            outcome,
            resolve,
        } => note(
            cli.root,
            body,
            scope.project,
            ticket,
            plan,
            kind,
            title,
            tags,
            outcome,
            resolve,
        ),
        Command::Capture { command } => capture(cli.root, command),
        Command::Hook { event } => run_hook(cli.root, &event),
        Command::Session { scope, command } => sessions(cli.root, scope.project, command),
    }
}

#[allow(clippy::too_many_arguments)]
fn claim(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: String,
    ttl_minutes: u64,
    session: Option<String>,
    force: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    let actor = folio.actor().to_string();
    let session = session
        .or_else(|| env::var("FOLIO_SESSION").ok())
        .or_else(|| env::var("CLAUDE_SESSION_ID").ok())
        .unwrap_or_else(|| "-".to_string());
    let claim = folio.claim_ticket(&project, &ticket, &actor, &session, ttl_minutes, force);
    if matches!(claim, Err(DomainError::Conflict(_))) {
        usage::claim_conflict(&root, &ticket);
    }
    output::claim(&claim?);
    Ok(())
}

fn release(root: Option<PathBuf>, project: Option<String>, ticket: String) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    folio.release_ticket(&project, &ticket)?;
    println!("released {ticket}");
    Ok(())
}

fn claims(root: Option<PathBuf>, project: Option<String>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let folio = runtime::build(root);
    output::claims(&folio.claims(&project)?);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn review(
    root: Option<PathBuf>,
    project: Option<String>,
    command: ReviewCommand,
) -> anyhow::Result<()> {
    let ReviewCommand::Import {
        ticket,
        review,
        all,
    } = command;
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    let parent = folio.get_ticket(&project, &ticket)?;
    let existing = folio.ticket_children(&project, &ticket, true)?;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let findings: Vec<serde_json::Value> = serde_json::from_str(&input)?;
    let mut created = Vec::new();
    for finding in findings {
        let state = finding
            .get("state")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("open");
        if !all && matches!(state, "fixed" | "dismissed" | "obsolete") {
            continue;
        }
        let claim = finding
            .get("claim")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        if claim.trim().is_empty() {
            continue;
        }
        let title: String = claim.chars().take(200).collect();
        if existing.iter().any(|child| child.title == title) {
            continue;
        }
        let severity = finding
            .get("severity")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("medium");
        let priority = Priority::parse(severity).unwrap_or(Priority::Medium);
        let id = finding
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let mut body = String::new();
        body.push_str("## Review finding\n");
        if let Some(review) = review.as_deref() {
            body.push_str(&format!("- review: {review}\n"));
        }
        body.push_str(&format!("- finding: {id}\n"));
        body.push_str(&format!("- state: {state}\n"));
        body.push_str(&format!("- severity: {severity}\n"));
        for key in ["category", "location", "author"] {
            if let Some(value) = finding.get(key).and_then(serde_json::Value::as_str)
                && !value.is_empty()
            {
                body.push_str(&format!("- {key}: {value}\n"));
            }
        }
        if let Some(stances) = finding
            .get("stances")
            .and_then(serde_json::Value::as_object)
        {
            body.push_str("- stances:\n");
            for (actor, stance) in stances {
                body.push_str(&format!(
                    "  - {actor}: {}\n",
                    stance.as_str().unwrap_or_default()
                ));
            }
        }
        let mut tags = vec!["review".to_string()];
        if let Some(review) = review.as_deref() {
            tags.push(format!("review:{review}"));
        }
        if !id.is_empty() {
            tags.push(format!("finding:{id}"));
        }
        let child = folio.create_ticket(
            &project,
            NewTicket {
                title,
                body,
                priority,
                size: None,
                parent: Some(parent.slug.to_string()),
                plan: None,
                tags,
                note: "Imported from folio-review".to_string(),
                ..Default::default()
            },
        )?;
        created.push(child);
    }
    output::ticket_list(&created);
    Ok(())
}

fn ticket_or_plan<'a>(ticket: Option<&'a str>, plan: Option<&'a str>) -> Option<(Target, &'a str)> {
    ticket
        .map(|ticket| (Target::Ticket, ticket))
        .or(plan.map(|plan| (Target::Plan, plan)))
}

fn project_of(
    root: &Path,
    flag: Option<String>,
    reference: Option<(Target, &str)>,
) -> anyhow::Result<String> {
    let Some((target, reference)) = reference.filter(|_| flag.is_none()) else {
        return scope::require(root, flag);
    };
    let selected = scope::optional(root, None)?;
    let project =
        runtime::build(root.to_path_buf()).locate(selected.as_deref(), target, reference)?;
    Ok(project.slug.to_string())
}

struct Stop {
    root: PathBuf,
    project: String,
    ticket: String,
    note: Option<String>,
    drafting: Drafting,
    outcome: HandoffOutcome,
    allow_dirty: bool,
    hook_session: Option<String>,
}

fn stop(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: String,
    note: Option<String>,
    drafting: Drafting,
    outcome: String,
    allow_dirty: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let request = Stop {
        root,
        project,
        ticket,
        note,
        drafting,
        outcome: HandoffOutcome::parse(&outcome)?,
        allow_dirty,
        hook_session: None,
    };
    match hand_off(request)? {
        Handoff::Drafted(body) => print!("{body}"),
        Handoff::Written(entry) if output::is_json() => output::entry(&entry),
        Handoff::Written(entry) => println!(
            "{}\nnext: folio resume {}",
            entry.id,
            entry.ticket_id.as_ref().map(Id::as_str).unwrap_or_default()
        ),
        Handoff::Kept => {}
    }
    Ok(())
}

enum Handoff {
    Drafted(String),
    Written(Box<folio_domain::Entry>),
    Kept,
}

fn hand_off(request: Stop) -> anyhow::Result<Handoff> {
    let Stop {
        root,
        project,
        ticket,
        note,
        drafting,
        outcome,
        allow_dirty,
        hook_session,
    } = request;
    let mut meta = provenance_meta();
    let checkout = current_checkout(&root)?;
    if let Some(checkout) = &checkout {
        meta.insert("commit".to_string(), checkout.head.clone());
        if !checkout.uncommitted.is_empty() {
            let changes = checkout.uncommitted.join(", ");
            if !(allow_dirty || drafting.auto || drafting.draft) {
                bail!(Failure::rejected(format!(
                    "uncommitted changes: {changes}; commit, then run this again, or pass --allow-dirty"
                )));
            }
            meta.insert("uncommitted".to_string(), changes);
            if drafting.auto {
                meta.insert("dirty".to_string(), "true".to_string());
            }
        }
    }
    let transcript = drafting
        .from
        .as_deref()
        .map(draft::transcript)
        .transpose()?;
    if let Some(transcript) = &transcript {
        meta.insert("session".to_string(), transcript.session.clone());
    }
    if drafting.auto {
        meta.insert("draft".to_string(), "true".to_string());
    }
    let from_hook = hook_session.is_some();
    if let Some(session) = hook_session {
        meta.insert("source".to_string(), "hook".to_string());
        meta.insert("session".to_string(), session);
    }
    stamp_model(&root, &mut meta);
    let written = note.as_deref().map(read_text).transpose()?;

    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    let ticket = folio.get_ticket(&project, &ticket)?;
    let handoffs = folio.entries_for_ticket(&project, ticket.id.as_str(), EntryKind::Handoff)?;
    let session = meta.get("session").cloned();
    let (drafts, finished): (Vec<_>, Vec<_>) = handoffs.into_iter().partition(|handoff| {
        session.is_some()
            && handoff.meta.get("session") == session.as_ref()
            && handoff.meta.contains_key("draft")
    });
    let wrote_one = session.is_some()
        && finished
            .iter()
            .any(|handoff| handoff.meta.get("session") == session.as_ref());
    if from_hook && wrote_one {
        return Ok(Handoff::Kept);
    }
    let body = match written {
        Some(body) => body,
        None => {
            let previous = finished.iter().max_by_key(|handoff| handoff.created_at);
            let resume = folio.resume(&project, ticket.id.as_str())?;
            draft::render(&draft::Evidence {
                checkout: checkout.as_ref(),
                previous,
                open_children: &resume.open_children,
                verify_run: resume.verify_run.as_ref(),
                last_message: transcript
                    .as_ref()
                    .and_then(|transcript| transcript.last_message.as_deref()),
            })
        }
    };
    if drafting.draft {
        return Ok(Handoff::Drafted(body));
    }
    let branch = checkout.and_then(|checkout| checkout.branch);
    let pr = branch
        .as_ref()
        .filter(|_| !from_hook)
        .and_then(|_| open_pull_request())
        .unwrap_or_default();
    let branch = branch.unwrap_or_default();
    meta.insert("outcome".to_string(), outcome.as_str().to_string());
    let entry = match drafts.first() {
        Some(existing) if drafting.auto || drafting.yes => {
            let id = existing.id.as_str();
            folio.replace_entry(&project, id, body, meta)?;
            folio.update_entry(
                &project,
                EntryKind::Handoff,
                id,
                EntryUpdate {
                    branch: Some(branch),
                    pr: Some(pr),
                    ..EntryUpdate::default()
                },
            )?
        }
        _ => folio.write_entry(NewEntry {
            origin: EntryOrigin {
                branch,
                pr,
                external_ref: String::new(),
            },
            project,
            kind: EntryKind::Handoff,
            ticket: Some(ticket.id.to_string()),
            plan: None,
            title: None,
            slug: None,
            body,
            tags: Vec::new(),
            outcome: Some(outcome),
            meta,
        })?,
    };
    Ok(Handoff::Written(Box::new(entry)))
}

fn current_checkout(workspace: &Path) -> anyhow::Result<Option<draft::Checkout>> {
    if !in_other_checkout(workspace) {
        return Ok(None);
    }
    let Ok(head) = git_output(".", &["rev-parse", "HEAD"]) else {
        return Ok(None);
    };
    Ok(Some(draft::Checkout {
        branch: checkout_branch(workspace),
        head,
        uncommitted: changed_paths()?,
    }))
}

fn changed_paths() -> anyhow::Result<Vec<String>> {
    Ok(git_output(
        ".",
        &["-c", "core.quotepath=off", "status", "--porcelain=v1", "-z"],
    )?
    .split('\0')
    .filter_map(|entry| entry.trim_start().split_once(' '))
    .map(|(_, path)| path.trim_start().to_string())
    .collect())
}

fn worklog(
    root: Option<PathBuf>,
    project: Option<String>,
    command: WorklogCommand,
) -> anyhow::Result<()> {
    let (body, ticket, plan, evidence) = match command {
        WorklogCommand::Write {
            body,
            body_flag,
            ticket,
            plan,
            evidence,
        } => (
            body.or(body_flag).unwrap_or_default(),
            ticket,
            plan,
            evidence,
        ),
        WorklogCommand::List {
            ticket,
            plan,
            query,
            archive,
            deleted,
            page,
        } => {
            return logs(
                root,
                project,
                LogCommand::List {
                    ticket,
                    plan,
                    query,
                    archive,
                    deleted,
                    page,
                },
            );
        }
        WorklogCommand::Delete { log } => {
            return logs(root, project, LogCommand::Delete { log });
        }
    };
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    if ticket.is_some() && plan.is_some() {
        bail!(Failure::rejected("give --ticket or --plan, not both"));
    }
    if ticket.is_none() && plan.is_none() {
        bail!(Failure::rejected("give --ticket or --plan"));
    }
    let selected = scope::optional(&root, project.clone())?;
    let folio = runtime::build(root.clone());
    let project = match (project, ticket_or_plan(ticket.as_deref(), plan.as_deref())) {
        (None, Some((target, reference))) => {
            let nearest = folio.locate(selected.as_deref(), target, reference)?;
            let holds = match target {
                Target::Plan => folio.plan_ref(&nearest, reference).map(|_| ()),
                _ => folio.ticket_ref(&nearest, reference).map(|_| ()),
            };
            match holds {
                Err(DomainError::NotFound(_)) => folio.locate(None, target, reference)?,
                other => {
                    other?;
                    nearest
                }
            }
            .slug
            .to_string()
        }
        _ => scope::needed(selected)?,
    };
    let entry = folio.write_entry(NewEntry {
        origin: Default::default(),
        project,
        kind: EntryKind::Log,
        ticket,
        plan,
        title: None,
        slug: None,
        body: read_text(&body)?,
        tags: Vec::new(),
        outcome: None,
        meta: evidence_meta(&root, evidence),
    })?;
    if output::is_json() {
        output::entry(&entry);
    } else {
        println!("{}", entry.id);
    }
    Ok(())
}

fn evidence_meta(root: &Path, evidence: Evidence) -> BTreeMap<String, String> {
    let mut meta = stamped_meta(root);
    if let (Some(run_id), Some(passed), Some(failed)) =
        (evidence.run_id, evidence.passed, evidence.failed)
    {
        meta.insert("source".to_string(), "folio-verify".to_string());
        meta.insert("run_id".to_string(), run_id);
        meta.insert("passed".to_string(), passed.to_string());
        meta.insert("failed".to_string(), failed.to_string());
    }
    meta
}

#[allow(clippy::too_many_arguments)]
fn note(
    root: Option<PathBuf>,
    body: String,
    project: Option<String>,
    ticket: Option<String>,
    plan: Option<String>,
    kind: Option<String>,
    title: Option<String>,
    tags: Vec<String>,
    outcome: Option<String>,
    resolve: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    if let Some(ticket) = ticket.as_deref().filter(|_| resolve) {
        let closed = folio.resolve_ticket(&project, ticket, &read_text(&body)?, None)?;
        output::ticket(&closed);
        return Ok(());
    }
    let kind = match kind.as_deref() {
        Some("auto") | None if title.is_some() => EntryKind::Doc,
        Some("auto") | None if outcome.is_some() => EntryKind::Handoff,
        Some("auto") | None if ticket.is_some() || plan.is_some() => EntryKind::Log,
        Some("auto") | None => EntryKind::Journal,
        Some(value) => EntryKind::parse(value)?,
    };
    let outcome = match (kind, outcome) {
        (EntryKind::Handoff, Some(outcome)) => Some(HandoffOutcome::parse(&outcome)?),
        (EntryKind::Handoff, None) => bail!(Failure::rejected(
            "--outcome is required for a handoff note"
        )),
        (_, Some(_)) => bail!(Failure::rejected(
            "--outcome is only valid for a handoff note"
        )),
        (_, None) => None,
    };
    let body = read_text(&body)?;
    let title = match (kind, title) {
        (EntryKind::Journal | EntryKind::Doc, None) => Some(
            body.lines()
                .next()
                .unwrap_or_default()
                .trim()
                .chars()
                .take(200)
                .collect::<String>(),
        ),
        (_, title) => title,
    };
    let entry = folio.write_entry(NewEntry {
        origin: Default::default(),
        project,
        kind,
        ticket,
        plan,
        title,
        slug: None,
        body,
        tags,
        outcome,
        meta: stamped_meta(&root),
    })?;
    output::entry(&entry);
    Ok(())
}

fn stamped_meta(root: &Path) -> BTreeMap<String, String> {
    let mut meta = provenance_meta();
    stamp_model(root, &mut meta);
    meta
}

fn stamp_model(root: &Path, meta: &mut BTreeMap<String, String>) {
    let model = env::var("FOLIO_MODEL")
        .ok()
        .filter(|model| !model.is_empty())
        .or_else(|| captured_model(root, meta.get("session")?));
    if let Some(model) = model {
        meta.insert("model".to_string(), model);
    }
}

fn captured_model(root: &Path, session: &str) -> Option<String> {
    let store = MarkdownStore::new(root.to_path_buf());
    live_projects(&store)
        .ok()?
        .iter()
        .find_map(|project| {
            SessionStore::by_source(&store, &project.id, "claude-code", session)
                .ok()
                .flatten()
        })
        .map(|session| session.model)
        .filter(|model| !model.is_empty())
}

fn provenance_meta() -> BTreeMap<String, String> {
    let mut meta = BTreeMap::new();
    meta.insert("source".to_string(), "cli".to_string());
    let agent = env::var("FOLIO_AGENT").ok().unwrap_or_else(|| {
        if env::var("CLAUDECODE").is_ok() {
            "claude-code".to_string()
        } else if env::var("CODEX").is_ok() || env::var("CODEX_HOME").is_ok() {
            "codex".to_string()
        } else {
            "human".to_string()
        }
    });
    meta.insert("agent".to_string(), agent);
    for key in [
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_SESSION_ID",
        "CODEX_SESSION_ID",
        "FOLIO_SESSION",
    ] {
        if let Ok(value) = env::var(key)
            && !value.is_empty()
        {
            meta.insert("session".to_string(), value);
            break;
        }
    }
    if let Ok(cwd) = env::current_dir() {
        meta.insert("cwd".to_string(), cwd.display().to_string());
    }
    meta
}

fn feedback(
    root: Option<PathBuf>,
    project: Option<String>,
    command: FeedbackCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        FeedbackCommand::Create {
            content,
            kind,
            page,
            host,
            widget_id,
            xpath,
            x,
            y,
            issue,
            author,
        } => {
            let kind = FeedbackKind::parse(&kind)?;
            let author = author.unwrap_or_else(|| folio.actor().to_string());
            let feedback = folio.create_feedback(
                &project,
                NewFeedback {
                    issue,
                    kind,
                    page,
                    host,
                    widget_id,
                    anchor: FeedbackAnchor { xpath, x, y },
                    content: content.unwrap_or_default(),
                    author,
                },
            )?;
            output::feedback(&feedback);
        }
        FeedbackCommand::List {
            status,
            archive,
            page,
        } => {
            let status = status
                .map(|value| FeedbackStatus::parse(&value))
                .transpose()?;
            let feedback = folio.list_feedback(
                &project,
                &FeedbackFilter {
                    status,
                    archived: archive.filter(),
                },
            )?;
            output::feedback_list(&paged(feedback, &page));
        }
        FeedbackCommand::Archive { feedback } => {
            output::feedback(&folio.set_feedback_archived(&project, &feedback, true)?);
        }
        FeedbackCommand::Unarchive { feedback } => {
            output::feedback(&folio.set_feedback_archived(&project, &feedback, false)?);
        }
        FeedbackCommand::Show { feedback } => {
            output::feedback(&folio.get_feedback(&project, &feedback)?);
        }
        FeedbackCommand::Message {
            feedback,
            content,
            author,
        } => {
            let author = author.unwrap_or_else(|| folio.actor().to_string());
            let feedback = folio.add_feedback_message(
                &project,
                &feedback,
                NewFeedbackMessage { author, content },
            )?;
            output::feedback(&feedback);
        }
        FeedbackCommand::Correction {
            feedback,
            content,
            author,
        } => {
            let author = author.unwrap_or_else(|| folio.actor().to_string());
            let feedback = folio.add_feedback_correction(
                &project,
                &feedback,
                NewFeedbackCorrection { author, content },
            )?;
            output::feedback(&feedback);
        }
        FeedbackCommand::CorrectionResolve {
            feedback,
            correction,
        } => {
            output::feedback(&folio.resolve_feedback_correction(
                &project,
                &feedback,
                &correction,
            )?);
        }
        FeedbackCommand::Resolve { feedback } => {
            output::feedback(&folio.resolve_feedback(&project, &feedback)?);
        }
        FeedbackCommand::Dismiss { feedback } => {
            output::feedback(&folio.dismiss_feedback(&project, &feedback)?);
        }
    }
    Ok(())
}

fn interview(
    root: Option<PathBuf>,
    project: Option<String>,
    command: InterviewCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        InterviewCommand::Create {
            topic,
            issue,
            created_by,
        } => {
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let interview = folio.create_interview(
                &project,
                NewInterview {
                    topic,
                    issue,
                    terms: Vec::new(),
                    created_by,
                },
            )?;
            output::interview(&interview);
        }
        InterviewCommand::List {
            status,
            archive,
            page,
        } => {
            let status = status
                .map(|value| InterviewStatus::parse(&value))
                .transpose()?;
            let interviews = folio.list_interviews(
                &project,
                &InterviewFilter {
                    status,
                    archived: archive.filter(),
                },
            )?;
            output::interview_list(&paged(interviews, &page));
        }
        InterviewCommand::Archive { interview } => {
            output::interview(&folio.set_interview_archived(&project, &interview, true)?);
        }
        InterviewCommand::Unarchive { interview } => {
            output::interview(&folio.set_interview_archived(&project, &interview, false)?);
        }
        InterviewCommand::Show { interview } => {
            output::interview(&folio.get_interview(&project, &interview)?);
        }
        InterviewCommand::AddQuestion {
            interview,
            title,
            body,
            options,
            deps,
            round,
        } => {
            let options = options
                .iter()
                .map(|value| parse_interview_option(value))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let interview = folio.add_question(
                &project,
                &interview,
                NewQuestion {
                    title,
                    body,
                    options,
                    deps,
                    round,
                },
            )?;
            output::interview(&interview);
        }
        InterviewCommand::Answer {
            interview,
            question,
            option,
            text,
        } => {
            let interview = folio.answer_question(
                &project,
                &interview,
                &question,
                NewAnswer { option, text },
            )?;
            output::interview(&interview);
        }
        InterviewCommand::Skip {
            interview,
            question,
        } => {
            let interview = folio.skip_question(&project, &interview, &question)?;
            output::interview(&interview);
        }
        InterviewCommand::Complete { interview } => {
            let interview = folio.complete_interview(&project, &interview)?;
            output::interview(&interview);
        }
        InterviewCommand::History { interview } => {
            let events = folio.list_interview_events(&project, &interview)?;
            output::interview_events(&events);
        }
        InterviewCommand::Pending { interview } => {
            output::pending_interview(&folio.pending_interview(&project, &interview)?);
        }
        InterviewCommand::Patch { interview } => {
            let patch = patch::parse(&read_text("-")?)?;
            output::interview(&folio.patch_interview(&project, &interview, patch)?);
        }
        InterviewCommand::Finish {
            interview,
            answer,
            doc,
            created_by,
        } => {
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let doc = read_text(&doc)?;
            output::finished_interview(&folio.finish_interview(
                &project,
                &interview,
                &answer,
                &doc,
                &created_by,
            )?);
        }
        InterviewCommand::Term {
            interview,
            term,
            definition,
            avoid,
        } => {
            let term = InterviewTerm::create(term, definition, avoid)?;
            output::interview(&folio.add_interview_term(&project, &interview, term)?);
        }
        InterviewCommand::Recommend {
            interview,
            question,
            option,
            why,
        } => {
            output::interview(
                &folio.recommend_question(&project, &interview, &question, option, why)?,
            );
        }
        InterviewCommand::Message {
            interview,
            question,
            text,
            role,
        } => {
            output::interview(
                &folio.add_interview_message(&project, &interview, &question, role, text)?,
            );
        }
    }
    Ok(())
}

fn parse_interview_option(value: &str) -> anyhow::Result<InterviewOption> {
    let (key, text) = value
        .split_once('=')
        .ok_or_else(|| Failure::rejected("--option must be key=text"))?;
    Ok(InterviewOption::create(key.trim(), text.trim())?)
}

fn decision(
    root: Option<PathBuf>,
    project: Option<String>,
    command: DecisionCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        DecisionCommand::Propose {
            title,
            context,
            drivers,
            options,
            chosen,
            outcome,
            why,
            positive,
            negative,
            links,
            issue,
            interview,
            question,
            created_by,
            slug,
        } => {
            let options = options
                .iter()
                .map(|value| parse_decision_option(value))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let content = DecisionContent::create(
                title,
                context,
                drivers,
                options,
                chosen.unwrap_or_default(),
                outcome.unwrap_or_default(),
                why.unwrap_or_default(),
                positive,
                negative,
                links,
            )?;
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let decision = folio.create_decision(
                &project,
                NewDecision {
                    content,
                    issue,
                    interview_id: interview,
                    question_id: question.unwrap_or_default(),
                    supersedes: None,
                    created_by,
                    slug,
                },
            )?;
            output::decision(&decision);
        }
        DecisionCommand::FromInterview {
            interview,
            question,
            created_by,
        } => {
            let created_by = created_by.unwrap_or_else(|| folio.actor().to_string());
            let decision = folio
                .create_decision_from_interview(&project, &interview, &question, created_by)?;
            output::decision(&decision);
        }
        DecisionCommand::Revise {
            number,
            title,
            context,
            drivers,
            options,
            chosen,
            outcome,
            why,
            positive,
            negative,
            links,
        } => {
            let options = options
                .iter()
                .map(|value| parse_decision_option(value))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let content = DecisionContent::create(
                title,
                context,
                drivers,
                options,
                chosen.unwrap_or_default(),
                outcome.unwrap_or_default(),
                why.unwrap_or_default(),
                positive,
                negative,
                links,
            )?;
            output::decision(&folio.revise_decision(&project, number, content)?);
        }
        DecisionCommand::List {
            status,
            query,
            archive,
            page,
        } => {
            let status = status
                .map(|value| DecisionStatus::parse(&value))
                .transpose()?;
            let decisions = folio.list_decisions(
                &project,
                &DecisionFilter {
                    status,
                    query,
                    archived: archive.filter(),
                },
            )?;
            output::decision_list(&paged(decisions, &page));
        }
        DecisionCommand::Archive { number } => {
            output::decision(&folio.set_decision_archived(&project, number, true)?);
        }
        DecisionCommand::Unarchive { number } => {
            output::decision(&folio.set_decision_archived(&project, number, false)?);
        }
        DecisionCommand::Show { number } => {
            output::decision(&folio.get_decision(&project, number)?);
        }
        DecisionCommand::Accept { number } => {
            output::decision(&folio.accept_decision(&project, number)?);
        }
        DecisionCommand::Reject { number } => {
            output::decision(&folio.reject_decision(&project, number)?);
        }
        DecisionCommand::Deprecate { number } => {
            output::decision(&folio.deprecate_decision(&project, number)?);
        }
        DecisionCommand::History { number } => {
            let mut versions = folio.decision_versions(&project, number)?;
            versions.push(folio.get_decision(&project, number)?);
            output::decision_versions(&versions);
        }
        DecisionCommand::Export { dir } => {
            let folder = match dir {
                Some(folder) => folder,
                None => git_output(".", &["rev-parse", "--show-toplevel"])
                    .map(PathBuf::from)
                    .or_else(|_| env::current_dir())?
                    .join("docs/adr"),
            };
            let decisions = folio.list_decisions(&project, &DecisionFilter::default())?;
            output::decision_export(&folder, &export::write(&folder, &decisions)?);
        }
        DecisionCommand::Supersede { number, by } => {
            output::decision(&folio.supersede_decision(&project, number, by)?);
        }
    }
    Ok(())
}

fn parse_decision_option(value: &str) -> anyhow::Result<DecisionOption> {
    let (key, text) = value
        .split_once('=')
        .ok_or_else(|| Failure::rejected("--option must be key=text"))?;
    Ok(DecisionOption::create(
        key.trim(),
        text.trim(),
        Vec::new(),
        Vec::new(),
    )?)
}

fn skills() -> anyhow::Result<()> {
    print!("{}", include_str!("../AGENT.md"));
    Ok(())
}

struct Init {
    root: Option<PathBuf>,
    name: Option<String>,
    path: Option<PathBuf>,
    agent: Option<String>,
    hooks: bool,
    project: Option<String>,
    git: bool,
    force: bool,
    connect: bool,
}

fn connect(skill: bool) {
    if skill {
        print!(
            "{}",
            include_str!("../SKILL.md").replace("{{version}}", env!("CARGO_PKG_VERSION"))
        );
    } else {
        println!(
            "Run `folio connect --skill` and follow the instructions to set up folio for the AI tool I am using."
        );
    }
}

fn detected_agent() -> anyhow::Result<&'static str> {
    let home = env::var_os("HOME").map(PathBuf::from);
    let present = |folder: &str| home.as_ref().is_some_and(|home| home.join(folder).is_dir());
    let claude = env::var_os("CLAUDECODE").is_some()
        || env::var_os("CLAUDE_CONFIG_DIR").is_some()
        || present(".claude");
    match (claude, present(".codex")) {
        (true, true) => Ok("both"),
        (true, false) => Ok("claude"),
        (false, true) => Ok("codex"),
        (false, false) => bail!(Failure::rejected(
            "found no AI tool; pass --agent claude, codex or both"
        )),
    }
}

fn init(request: Init) -> anyhow::Result<()> {
    let Init {
        root,
        name,
        path,
        agent,
        hooks,
        project,
        git,
        force,
        connect,
    } = request;
    let detected = connect.then(detected_agent).transpose()?;
    let agent = agent.or_else(|| detected.map(str::to_string));
    let hooks = hooks || matches!(detected, Some("claude" | "both"));
    let root = path
        .or(root)
        .map(Ok)
        .unwrap_or_else(env::current_dir)
        .context("cannot resolve workspace path")?;
    std::fs::create_dir_all(&root).context("cannot create workspace directory")?;
    let store = MarkdownStore::new(root.clone());
    let info = store.init(name.as_deref().unwrap_or("folio"))?;
    let root = fs::canonicalize(&root)?;
    let mut report = Vec::new();
    let mut checkout = None;
    let mut bound = None;
    if let Some(reference) = project {
        let directory = fs::canonicalize(env::current_dir()?)?;
        let _lock = runtime::lock(root.clone())?;
        let (slug, created) = find_or_create_project(&root, &reference)?;
        let outcome = if created { "created" } else { "found" };
        report.push(format!("project {slug}: {outcome}"));
        scope::bind(&root, &directory, &slug)?;
        report.push(format!("folder {}: bound to {slug}", directory.display()));
        if !directory.starts_with(&root) {
            checkout = Some(directory);
        }
        bound = Some(slug);
    }
    let target = checkout.as_deref().unwrap_or(&root);
    if let Some(agent) = agent.as_deref() {
        report.extend(install_agent_block(target, agent)?);
    }
    if hooks {
        report.push(install_claude_hooks(&root, checkout.as_deref())?);
    }
    if git {
        report.push(install_git_hook(&root, &env::current_dir()?, force)?);
    }
    if output::is_json() {
        output::workspace_info(&info);
        return Ok(());
    }
    println!("workspace {} at {}", info.name, root.display());
    for line in report {
        println!("{line}");
    }
    if let Some(slug) = bound {
        println!(
            "next: folio --root \"{}\" ticket list -p {slug}",
            root.display()
        );
    }
    Ok(())
}

fn find_or_create_project(root: &Path, reference: &str) -> anyhow::Result<(String, bool)> {
    let folio = runtime::build(root.to_path_buf());
    if let Ok(project) = folio.project_ref(reference) {
        return Ok((project.slug.to_string(), false));
    }
    let wanted = reference.trim().to_lowercase();
    let mut named: Vec<String> = live_projects(&MarkdownStore::new(root.to_path_buf()))?
        .into_iter()
        .filter(|project| !project.audit.archived && project.name.to_lowercase() == wanted)
        .map(|project| project.slug.to_string())
        .collect();
    named.sort();
    match named.len() {
        0 => {}
        1 => return Ok((named.remove(0), false)),
        _ => bail!(Failure::rejected(format!(
            "several projects are named {reference}: {}; pass the slug",
            named.join(", ")
        ))),
    }
    let slug = Slug::from_title(reference)?;
    match folio.project_ref(slug.as_str()) {
        Ok(project) => Ok((project.slug.to_string(), false)),
        Err(DomainError::NotFound(_)) => {
            let project = folio.create_project(reference, "")?;
            Ok((project.slug.to_string(), true))
        }
        Err(error) => Err(error.into()),
    }
}

fn install_git_hook(root: &Path, directory: &Path, force: bool) -> anyhow::Result<String> {
    let directory = fs::canonicalize(directory)?;
    let folder = directory.display().to_string();
    let found = |args: &[&str]| -> anyhow::Result<PathBuf> {
        let answer = git_output(&folder, &[&["rev-parse"][..], args].concat())
            .map_err(|_| Failure::rejected(format!("{folder} is not a git repository")))?;
        Ok(directory.join(answer))
    };
    let toplevel = fs::canonicalize(found(&["--show-toplevel"])?)?;
    let common = fs::canonicalize(found(&["--git-common-dir"])?)?;
    let hooks = found(&["--git-path", "hooks"])?;
    fs::create_dir_all(&hooks)?;
    let hooks = fs::canonicalize(hooks)?;
    if !hooks.starts_with(&toplevel) && !hooks.starts_with(&common) {
        bail!(Failure::rejected(format!(
            "git hooks are in {}, outside this repository; unset core.hooksPath to use --git",
            hooks.display()
        )));
    }
    let path = hooks.join("post-commit");
    let ours = fs::read_to_string(&path).map_or(!path.exists(), |text| text.contains(GIT_HOOK));
    if !ours && !force {
        return Ok(format!(
            "{}: left alone, not written by folio; pass --force to replace it",
            path.display()
        ));
    }
    let script = format!(
        "#!/bin/sh\n\"{}\" --root \"{}\" hook post-commit </dev/null || true\n",
        env::current_exe()?.display(),
        root.display()
    );
    let report = write_if_changed(&path, &script)?;
    make_executable(&path)?;
    Ok(report)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> anyhow::Result<()> {
    Ok(())
}

fn record_commit(root: Option<PathBuf>) -> anyhow::Result<()> {
    let Ok(session_id) = env::var("CLAUDE_CODE_SESSION_ID") else {
        return Ok(());
    };
    let directory = fs::canonicalize(env::current_dir()?)?;
    let root = fs::canonicalize(workspace_root(root)?)?;
    let store = MarkdownStore::new(root.clone());
    let Some(project) = hook_project(&root, &store, &directory)? else {
        return Ok(());
    };
    let _lock = runtime::lock(root)?;
    let session = SessionStore::list(&store, &project.id)?
        .into_iter()
        .find(|session| session.source_session_id == session_id);
    let Some(mut session) = session else {
        return Ok(());
    };
    if project.capture == CapturePolicy::Full
        && fs::canonicalize(&session.cwd).is_ok_and(|cwd| cwd.starts_with(&directory))
    {
        git_snapshot(&store, &mut session, None)?;
    }
    Ok(())
}

fn write_if_changed(path: &Path, text: &str) -> anyhow::Result<String> {
    let outcome = if fs::read_to_string(path).is_ok_and(|existing| existing == text) {
        "unchanged"
    } else {
        fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))?;
        "written"
    };
    Ok(format!("{}: {outcome}", path.display()))
}

const CLAUDE_HOOKS: [(&str, &str); 4] = [
    ("SessionStart", "session-start"),
    ("Stop", "stop"),
    ("PreCompact", "pre-compact"),
    ("PostToolUse", POST_TOOL),
];
const POST_TOOL: &str = "post-tool";
const POST_TOOL_SECONDS: u64 = 2;
const GIT_HOOK: &str = " hook post-commit";
const BLOCK_START: &str = "<!-- folio:start -->";

fn install_claude_hooks(root: &Path, checkout: Option<&Path>) -> anyhow::Result<String> {
    let directory = checkout.unwrap_or(root).join(".claude");
    fs::create_dir_all(&directory)?;
    let path = directory.join(match checkout {
        Some(_) => "settings.local.json",
        None => "settings.json",
    });
    let workspace = match checkout {
        Some(_) => format!(" --root \"{}\"", root.display()),
        None => String::new(),
    };
    let mut settings: serde_json::Value = if path.exists() {
        serde_json::from_str(&fs::read_to_string(&path)?)?
    } else {
        serde_json::json!({})
    };
    let object = settings
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!(".claude/settings.json is not an object"))?;
    let hooks = object
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!(".claude/settings.json hooks is not an object"))?;
    let executable = std::env::current_exe()?;
    for (event, action) in CLAUDE_HOOKS {
        let command = format!("\"{}\"{workspace} hook {action}", executable.display());
        let entries = hooks
            .entry(event)
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()
            .ok_or_else(|| anyhow::anyhow!("hooks.{event} is not an array"))?;
        entries.retain(|entry| {
            entry
                .get("hooks")
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    !items.iter().any(|item| {
                        item.get("command")
                            .and_then(serde_json::Value::as_str)
                            .map(|value| is_folio_hook(value, &executable, action))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(true)
        });
        let mut hook = serde_json::json!({"type": "command", "command": command});
        if action == POST_TOOL {
            hook["timeout"] = POST_TOOL_SECONDS.into();
        }
        entries.push(serde_json::json!({"hooks": [hook]}));
    }
    write_if_changed(&path, &serde_json::to_string_pretty(&settings)?)
}

fn is_folio_hook(command: &str, executable: &Path, action: &str) -> bool {
    let name = executable
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("folio");
    command.contains("capture hook")
        || command == format!("folio hook {action}")
        || command.ends_with(&format!("{name}\" hook {action}"))
        || (command.contains(&format!("{name}\" --root "))
            && command.ends_with(&format!(" hook {action}")))
}

fn install_agent_block(root: &Path, agent: &str) -> anyhow::Result<Vec<String>> {
    let block = "<!-- folio:start -->\n## folio\nBefore your first action, read `folio skills`.\nBefore you finish, write a handoff with `folio handoff write`.\n<!-- folio:end -->";
    let files: Vec<&str> = match agent {
        "claude" => vec!["CLAUDE.md"],
        "codex" => vec!["AGENTS.md"],
        "both" => vec!["CLAUDE.md", "AGENTS.md"],
        other => bail!(Failure::rejected(format!(
            "unknown agent {other}; use claude, codex or both"
        ))),
    };
    let mut report = Vec::new();
    for file in files {
        let path = root.join(file);
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let next = if let (Some(start), Some(end)) = (
            existing.find(BLOCK_START),
            existing.find("<!-- folio:end -->"),
        ) {
            let end = end + "<!-- folio:end -->".len();
            format!("{}{}{}", &existing[..start], block, &existing[end..])
        } else {
            let mut next = existing;
            if !next.is_empty() && !next.ends_with('\n') {
                next.push('\n');
            }
            next.push_str(&format!("\n{block}\n"));
            next
        };
        report.push(write_if_changed(&path, &next)?);
    }
    Ok(report)
}

fn select_project(
    root: Option<PathBuf>,
    project: Option<String>,
    clear: bool,
    here: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let directory = env::current_dir().context("cannot read current directory")?;
    if clear && here {
        let _lock = runtime::lock(root.clone())?;
        let (folder, removed) = scope::unbind(&root, &directory)?;
        if removed {
            eprintln!("removed the binding of {}", folder.display());
        } else {
            eprintln!("{} has no binding", folder.display());
        }
        return Ok(());
    }
    if clear {
        println!("unset {}", scope::PROJECT_VARIABLE);
        return Ok(());
    }
    let Some(reference) = project else {
        if here {
            bail!(Failure::usage("give the project to bind, or --clear"));
        }
        output::selection(scope::select(&root, &directory)?.as_ref());
        return Ok(());
    };
    let project = resolve_project(&MarkdownStore::new(root.clone()), &reference)?;
    if !here {
        println!("export {}={}", scope::PROJECT_VARIABLE, project.slug);
        return Ok(());
    }
    let _lock = runtime::lock(root.clone())?;
    let folder = scope::bind(&root, &directory, project.slug.as_str())?;
    eprintln!("bound {} to {}", folder.display(), project.slug);
    if let Some(current) = scope::select(&root, &directory)?
        && current.project != project.slug.as_str()
    {
        eprintln!(
            "{}={} in this shell still wins",
            scope::PROJECT_VARIABLE,
            current.project
        );
    }
    Ok(())
}

fn status(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let info = folio.workspace_info()?;
    let projects = folio.list_projects()?;
    let mut summaries = Vec::new();
    for project in &projects {
        let filter = TicketFilter {
            include_archived: true,
            ..TicketFilter::default()
        };
        let tickets = folio.list_tickets(project.slug.as_str(), &filter)?;
        let plans = folio.list_plans(project.slug.as_str(), &Default::default())?;
        summaries.push(output::project_summary(
            project.slug.as_str(),
            &project.name,
            tickets.len(),
            plans.len(),
        ));
    }
    let notes = folio.list_knowledge(&Default::default())?;
    let view = output::workspace_status_view(&info, &root, summaries, notes.len());
    output::workspace_status(&view);
    Ok(())
}

fn project(root: Option<PathBuf>, command: ProjectCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        ProjectCommand::Create { name, description } => {
            let project = folio.create_project(&name, &description)?;
            output::project(&project);
        }
        ProjectCommand::List { deleted } => {
            let projects = if deleted {
                folio.list_deleted_projects()?
            } else {
                folio.list_projects()?
            };
            output::project_list(&projects);
        }
        ProjectCommand::Restore { project } => {
            output::project(&folio.restore_project(&project)?);
        }
        ProjectCommand::Archive { project } => {
            output::project(&folio.set_project_archived(&project, true)?);
        }
        ProjectCommand::Unarchive { project } => {
            output::project(&folio.set_project_archived(&project, false)?);
        }
        ProjectCommand::Show { project } => {
            output::project(&folio.get_project(&project)?);
        }
        ProjectCommand::Rename { project, name } => {
            output::project(&folio.rename_project(&project, &name)?);
        }
        ProjectCommand::Update {
            project,
            name,
            description,
            require_verify,
            no_require_verify,
            capture,
            archive,
            unarchive,
        } => {
            let update = ProjectUpdate {
                name,
                description,
                require_verify: (require_verify || no_require_verify).then_some(require_verify),
                capture: capture
                    .map(|value| CapturePolicy::parse(&value))
                    .transpose()?,
                archived: archived_flag(archive, unarchive)?,
            };
            refuse_empty(&update)?;
            output::project(&folio.update_project(&project, update)?);
        }
        ProjectCommand::Delete { project, yes } => {
            if !yes {
                bail!(Failure::rejected(
                    "refusing to delete a project and its contents without --yes"
                ));
            }
            output::removal(&folio.delete_project(&project)?);
        }
    }
    Ok(())
}

fn ticket(
    root: Option<PathBuf>,
    project: Option<String>,
    command: TicketCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let reference = match &command {
        TicketCommand::Create { .. }
        | TicketCommand::List { .. }
        | TicketCommand::Restore { .. } => None,
        TicketCommand::Show { ticket }
        | TicketCommand::Update { ticket, .. }
        | TicketCommand::Resolve { ticket, .. }
        | TicketCommand::Children { ticket, .. }
        | TicketCommand::Frontier { ticket }
        | TicketCommand::Brief { ticket, .. }
        | TicketCommand::History { ticket }
        | TicketCommand::Archive { ticket }
        | TicketCommand::Unarchive { ticket }
        | TicketCommand::Delete { ticket } => Some((Target::Ticket, ticket.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        TicketCommand::Create {
            title,
            body,
            priority,
            size,
            parent,
            plan,
            tags,
            note,
            assignee,
            due,
            external_ref,
            wayfinder,
            depends_on,
            status,
            slug,
        } => {
            let input = NewTicket {
                title,
                body: read_text(&body)?,
                priority: Priority::parse(&priority)?,
                size: parse_size(size)?,
                parent,
                plan,
                tags,
                note,
                assignee: person(&root, assignee),
                due_date: parse_due(due)?.flatten(),
                external_ref,
                wayfinder: parse_wayfinder(wayfinder)?.flatten(),
                depends_on: references(depends_on),
                status: status.as_deref().map(Status::parse).transpose()?,
                slug,
            };
            output::ticket(&folio.create_ticket(&project, input)?);
        }
        TicketCommand::List {
            status,
            parent,
            plan,
            tags,
            query,
            assignee,
            all,
            priority,
            archived,
            deleted,
            page,
        } => {
            let project_record = folio.project_ref(&project)?;
            let statuses = status
                .iter()
                .map(|value| Status::parse(value))
                .collect::<folio_domain::DomainResult<Vec<_>>>()?;
            let parent_id = match parent.as_deref() {
                Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                None => None,
            };
            let plan_id = match plan.as_deref() {
                Some(reference) => Some(folio.plan_ref(&project_record, reference)?.id),
                None => None,
            };
            let filter = TicketFilter {
                statuses,
                parent_id,
                plan_id,
                tags,
                query,
                assignee: assignee.map(|name| person(&root, name)),
                priority: priority.as_deref().map(Priority::parse).transpose()?,
                include_archived: all,
                only_archived: archived,
                deleted,
            };
            output::ticket_list(&paged(folio.list_tickets(&project, &filter)?, &page));
        }
        TicketCommand::Restore { ticket } => {
            output::ticket(&folio.restore_ticket(&project, &ticket)?);
        }
        TicketCommand::Archive { ticket } => {
            let update = TicketUpdate {
                archived: Some(true),
                ..TicketUpdate::default()
            };
            output::ticket(&folio.update_ticket(&project, &ticket, update)?);
        }
        TicketCommand::Unarchive { ticket } => {
            let update = TicketUpdate {
                archived: Some(false),
                ..TicketUpdate::default()
            };
            output::ticket(&folio.update_ticket(&project, &ticket, update)?);
        }
        TicketCommand::Show { ticket } => {
            output::ticket(&folio.get_ticket(&project, &ticket)?);
        }
        TicketCommand::Update {
            ticket,
            title,
            body,
            status,
            priority,
            size,
            note,
            expect_updated_at,
            slug,
            tags,
            parent,
            plan,
            clear_parent,
            clear_plan,
            archive,
            unarchive,
            assignee,
            due,
            external_ref,
            wayfinder,
            depends_on,
            force,
        } => {
            let status = status.as_deref().map(Status::parse).transpose()?;
            if status == Some(Status::Done) && force.is_none() {
                folio.check_done_gate(&project, &ticket)?;
            }
            let parent = if clear_parent {
                Some(None)
            } else {
                parent.map(Some)
            };
            let plan = if clear_plan {
                Some(None)
            } else {
                plan.map(Some)
            };
            let update = TicketUpdate {
                slug,
                title,
                body: read_optional(body)?,
                priority: match priority {
                    Some(value) => Some(Priority::parse(&value)?),
                    None => None,
                },
                size: parse_size(size)?,
                note,
                expected_updated_at: match expect_updated_at {
                    Some(value) => Some(
                        chrono::DateTime::parse_from_rfc3339(&value)
                            .context(Failure::rejected("--expect-updated-at must be RFC 3339"))?
                            .with_timezone(&chrono::Utc),
                    ),
                    None => None,
                },
                tags,
                parent,
                plan,
                archived: archived_flag(archive, unarchive)?,
                related_to: None,
                assignee: assignee.map(|name| person(&root, name)),
                due_date: parse_due(due)?,
                external_ref,
                wayfinder: parse_wayfinder(wayfinder)?,
                depends_on: depends_on.map(references),
            };
            let updated = folio.update_ticket(&project, &ticket, update)?;
            match (status, force) {
                (Some(Status::Done), Some(reason)) => {
                    output::ticket(&folio.force_ticket_done(&project, &ticket, &reason)?)
                }
                (Some(status), _) => {
                    output::ticket(&folio.set_ticket_status(&project, &ticket, status)?)
                }
                (None, _) => output::ticket(&updated),
            }
        }
        TicketCommand::Resolve {
            ticket,
            answer,
            detail,
            cancel,
            force,
        } => {
            let detail = read_optional(detail)?;
            let detail = detail.as_deref();
            let closed = if cancel {
                folio.cancel_ticket(&project, &ticket, &answer, detail)?
            } else if let Some(reason) = force {
                folio.force_resolve_ticket(&project, &ticket, &answer, detail, &reason)?
            } else {
                folio.resolve_ticket(&project, &ticket, &answer, detail)?
            };
            output::ticket(&closed);
        }
        TicketCommand::Children { ticket, all } => {
            output::ticket_list(&folio.ticket_children(&project, &ticket, all)?);
        }
        TicketCommand::Frontier { ticket } => {
            output::ticket_list(&folio.ticket_frontier(&project, &ticket)?);
        }
        TicketCommand::Brief {
            ticket,
            recent_journal,
        } => {
            let ticket = folio.get_ticket(&project, &ticket)?;
            let reference = ticket.id.to_string();
            let mut children = folio.ticket_children(&project, &reference, true)?;
            children.retain(|child| !child.audit.archived);
            let plans = folio.list_plans(
                &project,
                &PlanFilter {
                    ticket_id: Some(ticket.id.clone()),
                    ..PlanFilter::default()
                },
            )?;
            let mut docs = folio.entries_for_ticket(&project, &reference, EntryKind::Doc)?;
            docs.retain(|doc| !doc.audit.archived);
            let mut journal = folio.entries_for_ticket(&project, &reference, EntryKind::Journal)?;
            journal.retain(|entry| !entry.audit.archived);
            journal.sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
            journal.truncate(recent_journal);
            output::brief(&ticket, &children, &plans, &docs, &journal);
        }
        TicketCommand::History { ticket } => {
            output::ticket_events(&folio.ticket_events(&project, &ticket)?);
        }
        TicketCommand::Delete { ticket } => {
            output::removal(&folio.delete_ticket(&project, &ticket)?);
        }
    }
    Ok(())
}

fn plan(
    root: Option<PathBuf>,
    project: Option<String>,
    command: PlanCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let reference = match &command {
        PlanCommand::Create { .. } | PlanCommand::List { .. } | PlanCommand::Restore { .. } => None,
        PlanCommand::Show { plan }
        | PlanCommand::Update { plan, .. }
        | PlanCommand::Archive { plan }
        | PlanCommand::Unarchive { plan }
        | PlanCommand::Delete { plan } => Some((Target::Plan, plan.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        PlanCommand::Create {
            title,
            goal,
            ticket,
            status,
            tags,
        } => {
            let input = NewPlan {
                title,
                goal,
                ticket,
                status: PlanStatus::parse(&status)?,
                tags,
            };
            output::plan(&folio.create_plan(&project, input)?);
        }
        PlanCommand::List {
            status,
            ticket,
            archive,
            deleted,
            page,
        } => {
            let project_record = folio.project_ref(&project)?;
            let filter = PlanFilter {
                statuses: status
                    .iter()
                    .map(|value| PlanStatus::parse(value))
                    .collect::<folio_domain::DomainResult<Vec<_>>>()?,
                ticket_id: match ticket.as_deref() {
                    Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                    None => None,
                },
                archived: archive.filter(),
                deleted,
            };
            output::plan_list(&paged(folio.list_plans(&project, &filter)?, &page));
        }
        PlanCommand::Restore { plan } => {
            output::plan(&folio.restore_plan(&project, &plan)?);
        }
        PlanCommand::Archive { plan } => {
            output::plan(&folio.set_plan_archived(&project, &plan, true)?);
        }
        PlanCommand::Unarchive { plan } => {
            output::plan(&folio.set_plan_archived(&project, &plan, false)?);
        }
        PlanCommand::Show { plan } => {
            output::plan(&folio.get_plan(&project, &plan)?);
        }
        PlanCommand::Update {
            plan,
            title,
            goal,
            status,
            ticket,
            tags,
        } => {
            let update = PlanUpdate {
                title,
                goal,
                ticket: ticket.map(reference_or_none),
                status: status.as_deref().map(PlanStatus::parse).transpose()?,
                tags,
            };
            refuse_empty(&update)?;
            output::plan(&folio.update_plan(&project, &plan, update)?);
        }
        PlanCommand::Delete { plan } => {
            output::removal(&folio.delete_plan(&project, &plan)?);
        }
    }
    Ok(())
}

fn entries(
    root: Option<PathBuf>,
    project: Option<String>,
    kind: EntryKind,
    command: EntryCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let reference = match &command {
        EntryCommand::Create { .. } | EntryCommand::List { .. } | EntryCommand::Restore { .. } => {
            None
        }
        EntryCommand::Show { entry }
        | EntryCommand::Append { entry, .. }
        | EntryCommand::Update { entry, .. }
        | EntryCommand::Archive { entry }
        | EntryCommand::Unarchive { entry }
        | EntryCommand::Delete { entry } => Some((Target::Entry(kind), entry.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        EntryCommand::Create {
            title,
            body,
            ticket,
            plan,
            slug,
            tags,
            branch,
            pr,
            external_ref,
            classify,
        } => {
            refuse_origin(kind, &[&branch, &pr, &external_ref])?;
            let origin = if kind == EntryKind::Journal {
                entry_origin(&root, branch, pr, external_ref)
            } else {
                EntryOrigin::default()
            };
            let input = NewEntry {
                origin,
                project,
                kind,
                ticket,
                plan,
                title: Some(title),
                slug,
                body: read_text(&body)?,
                tags,
                outcome: None,
                meta: classified(stamped_meta(&root), &classify)?,
            };
            output::entry(&folio.write_entry(input)?);
        }
        EntryCommand::List {
            ticket,
            query,
            plan,
            tags,
            branch,
            external_ref,
            since,
            until,
            archive,
            deleted,
            page,
        } => {
            let project_record = folio.project_ref(&project)?;
            let ticket_id = match ticket.as_deref() {
                Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                None => None,
            };
            let plan_id = match plan.as_deref() {
                Some(reference) => Some(folio.plan_ref(&project_record, reference)?.id),
                None => None,
            };
            let filter = EntryFilter {
                kind: Some(kind),
                ticket_id,
                plan_id,
                tags,
                query,
                branch,
                external_ref,
                since: since
                    .as_deref()
                    .map(|value| day_or_time(value, false))
                    .transpose()?,
                until: until
                    .as_deref()
                    .map(|value| day_or_time(value, true))
                    .transpose()?,
                archived: archive.filter(),
                deleted,
            };
            output::entry_list(&paged(folio.list_entries(&project, &filter)?, &page));
        }
        EntryCommand::Restore { entry } => {
            output::entry(&folio.restore_entry(&project, kind, &entry)?);
        }
        EntryCommand::Archive { entry } => {
            let found = folio.get_entry_of_kind(&project, kind, &entry)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), true)?);
        }
        EntryCommand::Unarchive { entry } => {
            let found = folio.get_entry_of_kind(&project, kind, &entry)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), false)?);
        }
        EntryCommand::Show { entry } => {
            let found = match folio.get_entry_of_kind(&project, kind, &entry) {
                Err(DomainError::NotFound(_)) => folio.get_entry(&project, &entry)?,
                other => other?,
            };
            output::entry(&found);
        }
        EntryCommand::Append {
            entry,
            section,
            section_flag,
        } => {
            let section = read_text(&section.or(section_flag).unwrap_or_default())?;
            output::entry(&folio.append_entry(&project, kind, &entry, &section)?);
        }
        EntryCommand::Update {
            entry,
            slug,
            title,
            body,
            ticket,
            tags,
            branch,
            pr,
            external_ref,
            classify,
        } => {
            refuse_origin(kind, &[&branch, &pr, &external_ref])?;
            let update = EntryUpdate {
                meta: classified(BTreeMap::new(), &classify)?,
                slug,
                title,
                body: read_optional(body)?,
                ticket: ticket.map(reference_or_none),
                tags,
                branch,
                pr,
                external_ref,
            };
            refuse_empty(&update)?;
            output::entry(&folio.update_entry(&project, kind, &entry, update)?);
        }
        EntryCommand::Delete { entry } => {
            output::removal(&folio.delete_entry(&project, kind, &entry)?);
        }
    }
    Ok(())
}

fn logs(root: Option<PathBuf>, project: Option<String>, command: LogCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let reference = match &command {
        LogCommand::Write { ticket, plan, .. } | LogCommand::List { ticket, plan, .. } => {
            ticket_or_plan(ticket.as_deref(), plan.as_deref())
        }
        LogCommand::Restore { .. } => None,
        LogCommand::Delete { log }
        | LogCommand::Archive { log }
        | LogCommand::Unarchive { log } => Some((Target::Entry(EntryKind::Log), log.as_str())),
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        LogCommand::Write {
            body,
            ticket,
            plan,
            tags,
        } => {
            if ticket.is_some() == plan.is_some() {
                bail!(Failure::rejected("pass exactly one of --ticket or --plan"));
            }
            let input = NewEntry {
                origin: Default::default(),
                project,
                kind: EntryKind::Log,
                ticket,
                plan,
                title: None,
                slug: None,
                body: read_text(&body)?,
                tags,
                outcome: None,
                meta: stamped_meta(&root),
            };
            output::entry(&folio.write_entry(input)?);
        }
        LogCommand::List {
            ticket,
            plan,
            query,
            archive,
            deleted,
            page,
        } => {
            let project_record = folio.project_ref(&project)?;
            let ticket_id = match ticket.as_deref() {
                Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                None => None,
            };
            let plan_id = match plan.as_deref() {
                Some(reference) => Some(folio.plan_ref(&project_record, reference)?.id),
                None => None,
            };
            let filter = EntryFilter {
                kind: Some(EntryKind::Log),
                ticket_id,
                plan_id,
                query,
                archived: archive.filter(),
                deleted,
                ..EntryFilter::default()
            };
            output::entry_list(&paged(folio.list_entries(&project, &filter)?, &page));
        }
        LogCommand::Restore { log } => {
            output::entry(&folio.restore_entry(&project, EntryKind::Log, &log)?);
        }
        LogCommand::Archive { log } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Log, &log)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), true)?);
        }
        LogCommand::Unarchive { log } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Log, &log)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), false)?);
        }
        LogCommand::Delete { log } => {
            output::removal(&folio.delete_entry(&project, EntryKind::Log, &log)?);
        }
    }
    Ok(())
}

fn handoffs(
    root: Option<PathBuf>,
    project: Option<String>,
    command: HandoffCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let reference = match &command {
        HandoffCommand::Write { ticket, .. } => Some((Target::Ticket, ticket.as_str())),
        HandoffCommand::List { ticket, .. } => {
            ticket.as_deref().map(|ticket| (Target::Ticket, ticket))
        }
        HandoffCommand::Archive { handoff } | HandoffCommand::Unarchive { handoff } => {
            Some((Target::Entry(EntryKind::Handoff), handoff.as_str()))
        }
    };
    let project = project_of(&root, project, reference)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    match command {
        HandoffCommand::Write {
            ticket,
            body,
            outcome,
            tags,
        } => {
            let input = NewEntry {
                origin: EntryOrigin {
                    branch: checkout_branch(&root).unwrap_or_default(),
                    ..Default::default()
                },
                project,
                kind: EntryKind::Handoff,
                ticket: Some(ticket),
                plan: None,
                title: None,
                slug: None,
                body: read_text(&body)?,
                tags,
                outcome: Some(HandoffOutcome::parse(&outcome)?),
                meta: stamped_meta(&root),
            };
            output::entry(&folio.write_entry(input)?);
        }
        HandoffCommand::List {
            ticket,
            all,
            archived,
            page,
        } => {
            let shown = Archived::from_flags(all, archived);
            let mut handoffs = match ticket {
                Some(ticket) => folio.entries_for_ticket(&project, &ticket, EntryKind::Handoff)?,
                None => folio.list_handoffs(&project, all || archived, shown)?,
            };
            handoffs.retain(|handoff| shown.keeps(&handoff.audit));
            output::entry_list(&paged(handoffs, &page));
        }
        HandoffCommand::Archive { handoff } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Handoff, &handoff)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), true)?);
        }
        HandoffCommand::Unarchive { handoff } => {
            let found = folio.get_entry_of_kind(&project, EntryKind::Handoff, &handoff)?;
            output::entry(&folio.set_entry_archived(&project, found.id.as_str(), false)?);
        }
    }
    Ok(())
}

fn backfill(root: Option<PathBuf>, dry_run: bool) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let tickets = runtime::build(root).backfill_audit(!dry_run)?;
    output::backfilled(tickets, dry_run);
    Ok(())
}

fn purge(
    root: Option<PathBuf>,
    project: Option<String>,
    older_than: Option<String>,
    yes: bool,
) -> anyhow::Result<()> {
    if !yes {
        bail!(Failure::rejected(
            "refusing to purge deleted records for good without --yes"
        ));
    }
    let root = workspace_root(root)?;
    let deleted_before = older_than
        .as_deref()
        .map(age)
        .transpose()?
        .map(|age| chrono::Utc::now() - age);
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    let filter = PurgeFilter {
        project,
        deleted_before,
    };
    let mut purged = folio.purge(&filter)?;
    let store = MarkdownStore::new(root);
    for project in ProjectStore::list(&store)? {
        for mut session in SessionStore::list(&store, &project.id)? {
            if session
                .ticket_id
                .as_ref()
                .is_some_and(|ticket| purged.tickets.contains(ticket))
            {
                session.detach(chrono::Utc::now());
                SessionStore::put(&store, &session)?;
                purged.detached += 1;
            }
        }
    }
    output::purged(&purged);
    Ok(())
}

fn age(value: &str) -> anyhow::Result<chrono::Duration> {
    let value = value.trim();
    let split = value.len().saturating_sub(1);
    let (amount, unit) = value.split_at(split);
    let amount: i64 = amount
        .parse()
        .map_err(|_| Failure::rejected(format!("age {value} is not like 12h, 30d or 2w")))?;
    match unit {
        "h" => Ok(chrono::Duration::hours(amount)),
        "d" => Ok(chrono::Duration::days(amount)),
        "w" => Ok(chrono::Duration::weeks(amount)),
        _ => bail!(Failure::rejected(format!(
            "age {value} is not like 12h, 30d or 2w"
        ))),
    }
}

fn resume(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: String,
    compact: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = project_of(&root, project, Some((Target::Ticket, &ticket)))?;
    let folio = runtime::build(root.clone());
    let resume = folio.resume(&project, &ticket)?;
    let text = if compact && !output::is_json() {
        Some(output::resume_compact(&resume))
    } else {
        output::resume(&resume);
        None
    };
    usage::resumed(&root, resume.ticket.id.as_str(), text.as_deref());
    Ok(())
}

fn paged<T>(mut rows: Vec<T>, page: &Page) -> Vec<T> {
    let total = rows.len();
    let start = (page.offset as usize).min(total);
    rows.drain(..start);
    if let Some(limit) = page.limit {
        rows.truncate(limit as usize);
    }
    let end = start + rows.len();
    if end < total {
        eprintln!(
            "folio: {} of {total} rows; for the next page pass --offset {end}",
            rows.len()
        );
    }
    rows
}

fn day_or_time(value: &str, end_of_day: bool) -> anyhow::Result<DateTime<Utc>> {
    if let Ok(time) = DateTime::parse_from_rfc3339(value) {
        return Ok(time.to_utc());
    }
    let Ok(day) = value.parse::<NaiveDate>() else {
        bail!(Failure::rejected(format!(
            "{value} is not a date such as 2026-01-31 or an RFC 3339 time"
        )));
    };
    let start = day.and_time(NaiveTime::MIN).and_utc();
    Ok(if end_of_day {
        start + chrono::Duration::days(1) - chrono::Duration::nanoseconds(1)
    } else {
        start
    })
}

#[allow(clippy::too_many_arguments)]
fn search(
    root: Option<PathBuf>,
    query: String,
    project: Option<String>,
    all: bool,
    as_of: Option<String>,
    kind: Vec<String>,
    tags: Vec<String>,
    page: Page,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let index = SearchIndex::build(&folio, &root)?;
    let filter = SearchFilter {
        project: if all {
            None
        } else {
            scope::optional(&root, project)?
        },
        kinds: kind
            .iter()
            .map(|value| SearchKind::parse(value))
            .collect::<folio_domain::DomainResult<Vec<_>>>()?,
        tags,
        ..Default::default()
    };
    let filter = match as_of {
        Some(date) => as_of_filter(&root, &folio, filter, &date)?,
        None => filter,
    };
    let page = Page {
        limit: page.limit.or(Some(SEARCH_LIMIT)),
        offset: page.offset,
    };
    output::search_hits(&paged(index.query(&query, &filter, usize::MAX), &page));
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateFile {
    #[serde(rename = "type")]
    kind: String,
    title: String,
    body: String,
    #[serde(default)]
    attribution: String,
    unit_type: Option<String>,
    importance: Option<f64>,
}

fn distill(
    root: Option<PathBuf>,
    project: Option<String>,
    session: &str,
    candidates: &str,
    apply: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let text = if candidates == "-" {
        read_text(candidates)?
    } else {
        fs::read_to_string(candidates)
            .map_err(|error| Failure::rejected(format!("candidates {candidates}: {error}")))?
    };
    let parsed: Vec<CandidateFile> = serde_json::from_str(&text)
        .map_err(|error| Failure::rejected(format!("candidates: {error}")))?;
    let found = parsed
        .into_iter()
        .map(|item| {
            let kind = match item.kind.as_str() {
                "decision" => CandidateKind::Decision,
                "doc" => CandidateKind::Doc,
                "knowledge" => CandidateKind::Knowledge,
                other => bail!(Failure::rejected(format!(
                    "candidates: use type decision, doc or knowledge, got {other}"
                ))),
            };
            let importance = item.importance.map(|value| value.to_string());
            Ok(Candidate {
                kind,
                title: item.title,
                body: item.body,
                attribution: item.attribution,
                meta: classification(item.unit_type.as_deref(), importance.as_deref())?,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let _lock = runtime::lock(root.clone())?;
    let store = MarkdownStore::new(root.clone());
    let folio = runtime::build(root);
    let bound = resolve_project(&store, &project)?;
    let session = find_session(&store, &bound, session)?;
    let proposals = folio.distill(&project, &session.source_session_id, found, apply)?;
    output::proposals(&proposals, apply);
    Ok(())
}

fn crystal(
    root: Option<PathBuf>,
    project: Option<String>,
    command: CrystalCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    let found = match command {
        CrystalCommand::Propose {
            title,
            body,
            sources,
        } => vec![folio.propose_crystal(&project, &title, &read_text(&body)?, &sources)?],
        CrystalCommand::List => folio.crystals(&project)?,
        CrystalCommand::Confirm { crystal } => {
            vec![folio.judge_crystal(&project, &crystal, true)?]
        }
        CrystalCommand::Dismiss { crystal } => {
            vec![folio.judge_crystal(&project, &crystal, false)?]
        }
    };
    output::crystals(&found);
    Ok(())
}

fn as_of_filter(
    root: &Path,
    folio: &folio_application::Folio,
    mut filter: SearchFilter,
    date: &str,
) -> anyhow::Result<SearchFilter> {
    let at = day_or_time(date, true)?;
    let store = MarkdownStore::new(root.to_path_buf());
    for project in live_projects(&store)?.into_iter().filter(|project| {
        filter
            .project
            .as_deref()
            .is_none_or(|wanted| wanted == project.slug.as_str())
    }) {
        let replaced = folio
            .relations(project.slug.as_str(), &store)?
            .into_iter()
            .filter(|relation| {
                relation.kind == RelationKind::Replaces && relation.created_at <= at
            })
            .map(|relation| relation.to.to_string());
        filter.without.extend(replaced);
    }
    filter.created_until = Some(at.timestamp());
    Ok(filter)
}

fn link(
    root: Option<PathBuf>,
    project: Option<String>,
    command: LinkCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let store = MarkdownStore::new(root.clone());
    let folio = runtime::build(root);
    match command {
        LinkCommand::Add {
            from,
            kind,
            to,
            reason,
        } => {
            let kind = RelationKind::parse(&kind)?;
            output::links(&[folio.link(&project, &from, kind, &to, &reason, &store)?]);
        }
        LinkCommand::List { record } => {
            output::links(&folio.links_of(&project, &record, &store)?);
        }
    }
    Ok(())
}

fn classified(
    mut meta: BTreeMap<String, String>,
    classify: &Classify,
) -> anyhow::Result<BTreeMap<String, String>> {
    meta.extend(classification(
        classify.unit_type.as_deref(),
        classify.importance.as_deref(),
    )?);
    Ok(meta)
}

fn pin(
    root: Option<PathBuf>,
    project: Option<String>,
    reference: Option<String>,
    kind: Option<String>,
    pinned: bool,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match reference {
        Some(reference) => output::pins(&[folio.set_pinned(&project, &reference, kind.as_deref(), pinned)?]),
        None => output::pins(&folio.pinned(&project)?),
    }
    Ok(())
}

fn knowledge(root: Option<PathBuf>, command: KnowledgeCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        KnowledgeCommand::Create {
            title,
            slug,
            body,
            tags,
            fields,
            classify,
        } => {
            let input = NewKnowledge {
                title,
                slug,
                body: read_text(&body)?,
                tags,
                meta: classified(BTreeMap::new(), &classify)?,
                symptom: fields.symptom.unwrap_or_default(),
                errors: fields.errors.unwrap_or_default(),
                cause: fields.cause.unwrap_or_default(),
                fix: fields.fix.unwrap_or_default(),
                verification: fields.verification.unwrap_or_default(),
                source: fields.source.unwrap_or_default(),
            };
            output::knowledge(&folio.create_knowledge(input)?);
        }
        KnowledgeCommand::List {
            tags,
            query,
            archive,
            deleted,
            page,
        } => {
            let notes = folio.list_knowledge(&KnowledgeFilter {
                tags,
                query,
                archived: archive.filter(),
                deleted,
            })?;
            output::knowledge_list(&paged(notes, &page));
        }
        KnowledgeCommand::Restore { note } => {
            output::knowledge(&folio.restore_knowledge(&note)?);
        }
        KnowledgeCommand::Archive { note } => {
            output::knowledge(&folio.set_knowledge_archived(&note, true)?);
        }
        KnowledgeCommand::Unarchive { note } => {
            output::knowledge(&folio.set_knowledge_archived(&note, false)?);
        }
        KnowledgeCommand::Show { note } => {
            output::knowledge(&folio.get_knowledge(&note)?);
        }
        KnowledgeCommand::Update {
            note,
            slug,
            title,
            body,
            tags,
            fields,
            classify,
        } => {
            let update = KnowledgeUpdate {
                meta: classified(BTreeMap::new(), &classify)?,
                slug,
                title,
                body: read_optional(body)?,
                tags,
                symptom: fields.symptom,
                errors: fields.errors,
                cause: fields.cause,
                fix: fields.fix,
                verification: fields.verification,
                source: fields.source,
            };
            refuse_empty(&update)?;
            output::knowledge(&folio.update_knowledge(&note, update)?);
        }
        KnowledgeCommand::Delete { note } => {
            output::removal(&folio.delete_knowledge(&note)?);
        }
    }
    Ok(())
}

fn sync(root: Option<PathBuf>, command: SyncCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let git = GitSync::new(root.clone());
    match command {
        SyncCommand::Status => {
            output::sync_status(&git.status()?);
        }
        SyncCommand::Init => {
            output::sync_report(&git.init()?);
        }
        SyncCommand::Pull => {
            let _lock = runtime::lock(root)?;
            output::sync_report(&git.pull()?);
        }
        SyncCommand::Commit { message } => {
            let _lock = runtime::lock(root)?;
            output::sync_report(&git.commit(&message)?);
        }
        SyncCommand::Push => {
            let _lock = runtime::lock(root)?;
            output::sync_report(&git.push()?);
        }
        SyncCommand::Auto { message } => {
            let _lock = runtime::lock(root)?;
            let message =
                message.unwrap_or_else(|| format!("sync: {}", chrono::Utc::now().to_rfc3339()));
            output::sync_report(&git.auto(&message)?);
        }
    }
    Ok(())
}

fn workspace_root(root: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    if let Some(root) = root {
        return Ok(root);
    }
    let mut directory = env::current_dir().context("cannot read current directory")?;
    loop {
        if directory.join("folio.toml").exists() {
            return Ok(directory);
        }
        if !directory.pop() {
            break;
        }
    }
    bail!("no folio.toml found; run `folio init` or pass --root")
}

fn read_text(value: &str) -> anyhow::Result<String> {
    if value == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .context("cannot read stdin")?;
        Ok(text)
    } else {
        Ok(value.to_string())
    }
}

fn read_optional(value: Option<String>) -> anyhow::Result<Option<String>> {
    match value {
        Some(value) => Ok(Some(read_text(&value)?)),
        None => Ok(None),
    }
}

fn person(workspace: &Path, name: String) -> String {
    if name == "me" {
        GitSync::new(workspace).user()
    } else {
        name
    }
}

fn refuse_origin(kind: EntryKind, values: &[&Option<String>]) -> anyhow::Result<()> {
    if kind != EntryKind::Journal && values.iter().any(|value| value.is_some()) {
        bail!(Failure::rejected(
            "--branch, --pr and --external-ref belong to a journal entry"
        ));
    }
    Ok(())
}

fn entry_origin(
    workspace: &Path,
    branch: Option<String>,
    pr: Option<String>,
    external_ref: Option<String>,
) -> EntryOrigin {
    let checkout = checkout_branch(workspace);
    let pr = pr.unwrap_or_else(|| match checkout {
        Some(_) => open_pull_request().unwrap_or_default(),
        None => String::new(),
    });
    EntryOrigin {
        branch: branch.or(checkout).unwrap_or_default(),
        pr,
        external_ref: external_ref.unwrap_or_default(),
    }
}

fn in_other_checkout(workspace: &Path) -> bool {
    let Ok(top) = git_output(".", &["rev-parse", "--show-toplevel"]) else {
        return false;
    };
    match (fs::canonicalize(top), fs::canonicalize(workspace)) {
        (Ok(top), Ok(workspace)) => top != workspace,
        _ => false,
    }
}

fn checkout_branch(workspace: &Path) -> Option<String> {
    if !in_other_checkout(workspace) {
        return None;
    }
    git_output(".", &["rev-parse", "--abbrev-ref", "HEAD"])
        .ok()
        .filter(|branch| branch != "HEAD")
}

fn open_pull_request() -> Option<String> {
    let mut child = std::process::Command::new("gh")
        .args(["pr", "view", "--json", "url"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + PULL_REQUEST_TIMEOUT;
    while child.try_wait().ok()?.is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    let view: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    view["url"].as_str().map(str::to_string)
}

fn refuse_empty<T: Default + PartialEq>(update: &T) -> anyhow::Result<()> {
    if *update == T::default() {
        bail!(Failure::rejected(
            "nothing to update: pass at least one field"
        ));
    }
    Ok(())
}

fn archived_flag(archive: bool, unarchive: bool) -> anyhow::Result<Option<bool>> {
    match (archive, unarchive) {
        (true, true) => bail!(Failure::rejected(
            "--archive and --unarchive are mutually exclusive"
        )),
        (true, false) => Ok(Some(true)),
        (false, true) => Ok(Some(false)),
        (false, false) => Ok(None),
    }
}

fn reference_or_none(value: String) -> Option<String> {
    (!value.trim().is_empty()).then_some(value)
}

fn parse_due(
    value: Option<String>,
) -> anyhow::Result<Option<Option<chrono::DateTime<chrono::Utc>>>> {
    let Some(value) = value else { return Ok(None) };
    let value = value.trim();
    if value.is_empty() {
        return Ok(Some(None));
    }
    if let Ok(date) = value.parse::<chrono::NaiveDate>() {
        return Ok(Some(Some(date.and_time(chrono::NaiveTime::MIN).and_utc())));
    }
    let at = chrono::DateTime::parse_from_rfc3339(value)
        .context(Failure::rejected("--due must be YYYY-MM-DD or RFC 3339"))?;
    Ok(Some(Some(at.with_timezone(&chrono::Utc))))
}

fn parse_wayfinder(value: Option<String>) -> folio_domain::DomainResult<Option<Option<Wayfinder>>> {
    match value.as_deref().map(str::trim) {
        None => Ok(None),
        Some("") => Ok(Some(None)),
        Some(value) => Ok(Some(Some(Wayfinder::parse(value)?))),
    }
}

fn references(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .filter(|value| !value.trim().is_empty())
        .collect()
}

fn parse_size(value: Option<u8>) -> anyhow::Result<Option<Size>> {
    match value {
        Some(value) => Ok(Some(Size::parse(value)?)),
        None => Ok(None),
    }
}

fn capture(root: Option<PathBuf>, command: CaptureCommand) -> anyhow::Result<()> {
    match command {
        CaptureCommand::Import {
            path,
            source,
            project,
            since,
            dry_run,
            with_thinking,
            force: _,
        } => capture_import(root, source, path, project, since, dry_run, with_thinking),
        CaptureCommand::Watch {
            path,
            source,
            project,
            interval,
            once,
            with_thinking,
        } => capture_watch(root, source, path, project, interval, once, with_thinking),
        CaptureCommand::Hook {
            observed: Some(event),
            ..
        } => observe(root, &event),
        CaptureCommand::Hook { event, .. } => {
            run_hook(root, event.as_deref().unwrap_or_default())
        }
        CaptureCommand::Prune {
            before_days,
            dry_run,
        } => capture_prune(root, before_days, dry_run),
        CaptureCommand::Status => capture_status(root),
    }
}

fn capture_import(
    root: Option<PathBuf>,
    agent: Agent,
    path: Option<PathBuf>,
    project_ref: Option<String>,
    since: Option<u32>,
    dry_run: bool,
    with_thinking: bool,
) -> anyhow::Result<()> {
    let source = capture_source(agent);
    let origin = capture_origin(source, path.clone())?;
    let (root, store, project, references) = capture_context(root, source, path, project_ref)?;
    let _lock = runtime::lock(root.clone())?;
    if let Some(reason) = capture_refused(&project) {
        println!("{reason}");
        return Ok(());
    }
    consent::announce(consent::Notice {
        root: &root,
        source: &origin,
        policy: project.capture,
        thinking: with_thinking,
        dry_run,
    })?;
    let options = ParseOptions { with_thinking };
    let references = changed_within(references, since)?;
    let (imported, event_count) = import_references(
        &root,
        &store,
        &project,
        source,
        options,
        &references,
        if dry_run { Keep::Nothing } else { Keep::Imported },
    )?;
    if dry_run {
        println!(
            "would import {imported} sessions, {event_count} events into {}",
            project.slug
        );
    } else {
        println!(
            "imported {imported} sessions, {event_count} events into {}",
            project.slug
        );
    }
    Ok(())
}

fn capture_watch(
    root: Option<PathBuf>,
    agent: Agent,
    path: Option<PathBuf>,
    project_ref: Option<String>,
    interval: u64,
    once: bool,
    with_thinking: bool,
) -> anyhow::Result<()> {
    let source = capture_source(agent);
    let origin = capture_origin(source, path.clone())?;
    let (root, store, project, _) = capture_context(root, source, path.clone(), project_ref)?;
    if let Some(reason) = capture_refused(&project) {
        println!("{reason}");
        return Ok(());
    }
    consent::announce(consent::Notice {
        root: &root,
        source: &origin,
        policy: project.capture,
        thinking: with_thinking,
        dry_run: false,
    })?;
    let options = ParseOptions { with_thinking };
    let mut seen: std::collections::HashMap<PathBuf, (u64, u64)> = std::collections::HashMap::new();
    loop {
        let references = discover_sessions(source, path.clone())?;
        let project = ProjectStore::get(&store, &project.id)?;
        if project.capture == CapturePolicy::Off {
            println!("capture is off for {}", project.slug);
            break;
        }
        let mut changed = Vec::new();
        for reference in &references {
            let metadata = fs::metadata(&reference.path)?;
            let modified = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_nanos() as u64)
                .unwrap_or(0);
            let signature = (metadata.len(), modified);
            if seen.get(&reference.path).copied() != Some(signature) {
                changed.push((reference.clone(), signature));
            }
        }
        if !changed.is_empty() {
            let _lock = runtime::lock(root.clone())?;
            let refs = changed
                .iter()
                .map(|(reference, _)| reference.clone())
                .collect::<Vec<_>>();
            match import_references(&root, &store, &project, source, options, &refs, Keep::Live) {
                Ok((imported, events)) => {
                    for (reference, signature) in &changed {
                        if project.capture == CapturePolicy::Full
                            && let Ok(Some(mut session)) = SessionStore::by_source(
                                &store,
                                &project.id,
                                source.name(),
                                &reference.source_session_id,
                            )
                        {
                            let _ = git_snapshot_turn(&store, &mut session, TurnEnds::Confirmed);
                        }
                        seen.insert(reference.path.clone(), *signature);
                    }
                    println!("watched: imported {imported} sessions, {events} events");
                }
                Err(error) => eprintln!("capture watch: {error}"),
            }
        }
        reconcile_live_sessions(&store, &project, source.name(), &references)?;
        if once {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
    Ok(())
}

fn reconcile_live_sessions(
    store: &MarkdownStore,
    project: &folio_domain::Project,
    agent: &str,
    references: &[SessionRef],
) -> anyhow::Result<()> {
    let sessions = SessionStore::list(store, &project.id)?;
    for mut session in sessions {
        if session.status != SessionStatus::Live || session.agent != agent {
            continue;
        }
        let reference = references
            .iter()
            .find(|reference| reference.source_session_id == session.source_session_id);
        let live = reference
            .and_then(|reference| fs::metadata(&reference.path).ok())
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .map(|elapsed| elapsed.as_secs() < 60)
            .unwrap_or(false);
        if !live {
            let ended = SessionEventStore::list(store, &session)?
                .last()
                .map(|event| event.at)
                .or_else(|| {
                    let modified = fs::metadata(&reference?.path).ok()?.modified().ok()?;
                    Some(modified.into())
                })
                .unwrap_or_else(chrono::Utc::now);
            session.finish(SessionStatus::Ended, ended);
            SessionStore::put(store, &session)?;
        }
    }
    Ok(())
}

fn changed_within(
    references: Vec<SessionRef>,
    days: Option<u32>,
) -> anyhow::Result<Vec<SessionRef>> {
    let Some(days) = days else {
        return Ok(references);
    };
    let window = std::time::Duration::from_secs(u64::from(days) * 86_400);
    let cutoff = std::time::SystemTime::now()
        .checked_sub(window)
        .unwrap_or(std::time::UNIX_EPOCH);
    let mut recent = Vec::new();
    for reference in references {
        if fs::metadata(&reference.path)?.modified()? >= cutoff {
            recent.push(reference);
        }
    }
    Ok(recent)
}

fn capture_switched_off() -> bool {
    env::var("FOLIO_CAPTURE").ok().as_deref() == Some("0")
}

fn capture_refused(project: &folio_domain::Project) -> Option<String> {
    if capture_switched_off() {
        return Some("capture is off: FOLIO_CAPTURE=0".to_string());
    }
    (project.capture == CapturePolicy::Off).then(|| format!("capture is off for {}", project.slug))
}

fn capture_context(
    root: Option<PathBuf>,
    source: &dyn CaptureSource,
    path: Option<PathBuf>,
    project_ref: Option<String>,
) -> anyhow::Result<(
    PathBuf,
    MarkdownStore,
    folio_domain::Project,
    Vec<SessionRef>,
)> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let projects = live_projects(&store)?;
    if projects.is_empty() {
        bail!("no projects; create one with folio project create");
    }
    let project = match scope::optional(&root, project_ref)? {
        Some(reference) => {
            let slug = Slug::parse(&reference)?;
            ProjectStore::by_slug(&store, &slug)?
                .filter(|project| !project.audit.is_deleted())
                .ok_or_else(|| Failure::not_found(format!("project {reference} not found")))?
        }
        None if projects.len() == 1 => projects[0].clone(),
        None => bail!(Failure::rejected(
            "workspace has several projects; pass --project"
        )),
    };
    let references = discover_sessions(source, path)?;
    if references.is_empty() {
        bail!(Failure::not_found(format!(
            "no {} transcripts found",
            source.name()
        )));
    }
    Ok((root, store, project, references))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Keep {
    Nothing,
    Imported,
    Live,
}

fn import_references(
    root: &Path,
    store: &MarkdownStore,
    project: &folio_domain::Project,
    source: &dyn CaptureSource,
    options: ParseOptions,
    references: &[SessionRef],
    keep: Keep,
) -> anyhow::Result<(usize, usize)> {
    let mut imported = 0usize;
    let mut event_count = 0usize;
    for reference in references {
        let (events, _) = import_reference(
            root,
            store,
            project,
            source,
            options,
            reference,
            keep,
        )?;
        imported += 1;
        event_count += events;
    }
    Ok((imported, event_count))
}

fn import_reference(
    root: &Path,
    store: &MarkdownStore,
    project: &folio_domain::Project,
    source: &dyn CaptureSource,
    options: ParseOptions,
    reference: &SessionRef,
    keep: Keep,
) -> anyhow::Result<(usize, bool)> {
    let parsed = source.parse(reference, options)?;
    let existing =
        SessionStore::by_source(store, &project.id, parsed.agent, &parsed.source_session_id)?;
    let existed = existing.is_some();
    let mut session = match existing {
        Some(session) => session,
        None => Session::create(
            Id::new(ulid::Ulid::new().to_string()),
            project.id.clone(),
            parsed.agent,
            parsed.source_session_id.clone(),
            parsed.title.clone(),
            parsed.cwd.clone(),
            parsed.git_branch.clone(),
            parsed.git_base.clone(),
            parsed.model.clone(),
            parsed.started_at,
            parsed.status,
            parsed.meta.clone(),
        )?,
    };
    let ticket = match session.ticket_id.clone() {
        Some(ticket) => Some(ticket),
        None => imported_ticket(store, project, &parsed.git_branch)?,
    };
    session.title = parsed.title.clone();
    session.cwd = parsed.cwd.clone();
    session.git_branch = parsed.git_branch.clone();
    session.git_base = parsed.git_base.clone();
    session.model = parsed.model.clone();
    let live = fs::metadata(&reference.path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .map(|elapsed| elapsed.as_secs() < 60)
        .unwrap_or(false);
    session.started_at = parsed.started_at;
    session.ended_at = if live { None } else { parsed.ended_at };
    session.status = if live {
        SessionStatus::Live
    } else {
        parsed.status
    };
    let was_live = session.capture_level() == LIVE_CAPTURE;
    let previous_count = session.event_count as usize;
    session.meta = parsed.meta.clone();
    if let Some(ticket) = ticket {
        session.ticket_id = Some(ticket);
    }
    let metadata_only = project.capture == CapturePolicy::Metadata;
    if metadata_only {
        session.title = parsed.source_session_id.clone();
    }
    let existing_events = SessionEventStore::list(store, &session).unwrap_or_default();
    let mut snapshots = existing_events
        .into_iter()
        .filter(|event| event.kind == folio_domain::SessionEventKind::Snapshot)
        .collect::<Vec<_>>();
    for (index, snapshot) in snapshots.iter_mut().enumerate() {
        snapshot.seq = parsed.events.len() as u32 + index as u32 + 1;
    }
    if metadata_only {
        snapshots.clear();
    }
    let kept_live = was_live && parsed.events.len() + snapshots.len() >= previous_count;
    let captured = match project.capture {
        CapturePolicy::Metadata => CAPTURED_NOTHING,
        _ if (keep == Keep::Live && live) || kept_live => CAPTURED_LIVE,
        _ => CAPTURED_LATER,
    };
    session
        .meta
        .insert(CAPTURE.to_string(), captured.to_string());
    session.set_event_count(
        parsed.events.len() + snapshots.len(),
        parsed.ended_at.unwrap_or(parsed.started_at),
    );
    if keep != Keep::Nothing && metadata_only {
        SessionStore::put(store, &session)?;
        SessionEventStore::replace(store, &session, &[])?;
        SessionBlobStore::clear_blobs(store, &session)?;
        remove_raw_archive(root, &parsed.source_session_id)?;
    } else if keep != Keep::Nothing {
        SessionStore::put(store, &session)?;
        for blob in &parsed.blobs {
            SessionBlobStore::put_blob(store, &session, &blob.id, &blob.bytes)?;
        }
        let mut events = parsed.events.clone();
        events.extend(snapshots);
        SessionEventStore::replace(store, &session, &events)?;
        write_raw_archive(root, &parsed.source_session_id, &parsed.raw)?;
    }
    Ok((session.event_count as usize, existed))
}

fn answer(reply: serde_json::Value) {
    println!("{reply}");
}

fn observe(root: Option<PathBuf>, event: &str) -> anyhow::Result<()> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(observation::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let body = String::from_utf8_lossy(&bytes);
    let mut observation = match Observation::parse(&body, event) {
        Ok(observation) => observation,
        Err(reason) => {
            answer(serde_json::json!({"status": "rejected", "reason": reason}));
            bail!(Failure::rejected(reason));
        }
    };
    let skipped = |reason: &str| {
        answer(serde_json::json!({"status": "skipped", "reason": reason}));
        Ok(())
    };
    if ["FOLIO_HOOKS", "FOLIO_CAPTURE"]
        .iter()
        .any(|name| env::var(name).ok().as_deref() == Some("0"))
    {
        return skipped("capture disabled");
    }
    let root = match root.or_else(|| {
        observation
            .project
            .ancestors()
            .find(|folder| folder.join("folio.toml").exists())
            .map(Path::to_path_buf)
    }) {
        Some(root) => root,
        None => {
            let reason = "no workspace above project: pass --root";
            answer(serde_json::json!({"status": "rejected", "reason": reason}));
            bail!(Failure::rejected(reason));
        }
    };
    let store = MarkdownStore::new(root.clone());
    let Some(project) = hook_project(&root, &store, &observation.project)? else {
        return skipped("no project is bound to this folder");
    };
    if project.capture == CapturePolicy::Off {
        return skipped("capture is off for this project");
    }
    observation.bound_project = project.slug.to_string();
    observation.queued_at = Some(chrono::Utc::now());
    observation::enqueue(&root, &observation)?;
    observation::drain(&root, |waiting| capture_observation(&root, &store, waiting))?;
    answer(serde_json::json!({
        "status": "enqueued",
        "queued": observation::queued(&root).len(),
    }));
    Ok(())
}

fn capture_observation(
    root: &Path,
    store: &MarkdownStore,
    observation: &Observation,
) -> anyhow::Result<()> {
    let prompt = observation.is_prompt();
    let event = match observation.event.as_str() {
        "pre_compact" | "turn_end" if prompt => "pre-compact",
        _ if observation.ends_session() => "stop",
        _ => POST_TOOL,
    };
    let agent = match observation.source_app.as_str() {
        "codex" => Agent::Codex,
        _ => Agent::Claude,
    };
    if !observation.transcript_path.is_file() {
        bail!("the transcript is not there yet");
    }
    let project = resolve_project(store, &observation.bound_project)?;
    import_transcript(
        root.to_path_buf(),
        project,
        event,
        agent,
        &observation.transcript_path,
        HookTime {
            ended_at: observation.queued_at.unwrap_or_else(chrono::Utc::now),
            snapshot: prompt,
        },
    )
}

fn capture_status(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let projects = live_projects(&store)?;
    let mut sessions = 0usize;
    let mut events = 0usize;
    for project in &projects {
        for session in SessionStore::list(&store, &project.id)? {
            sessions += 1;
            events += session.event_count as usize;
        }
    }
    let mut raw_files = 0usize;
    let mut raw_bytes = 0u64;
    let raw = root.join(".folio/capture/raw");
    if raw.exists() {
        for entry in fs::read_dir(&raw).context("read capture archive")? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                raw_files += 1;
                raw_bytes += entry.metadata()?.len();
            }
        }
    }
    output::capture_status(&crate::present::CaptureStatusView {
        queued: observation::queued(&root).len(),
        failed: observation::given_up(&root),
        sessions,
        events,
        raw_files,
        raw_bytes,
    });
    Ok(())
}

fn sessions(
    root: Option<PathBuf>,
    project: Option<String>,
    command: SessionCommand,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let project = scope::optional(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let store = MarkdownStore::new(root.clone());
    let folio = runtime::build(root.clone());
    match command {
        SessionCommand::Start { ticket } => {
            let project = resolve_project(&store, &scope::needed(project)?)?;
            let checkout = checkout_of(&env::current_dir()?);
            let ticket = match resolve_session_ticket(&root, &store, &project, &checkout, ticket)? {
                Resolution::Found(ticket) => ticket,
                Resolution::Several(tickets) => bail!(Failure::rejected(format!(
                    "several tickets are in progress: {}; pass --ticket",
                    tickets
                        .iter()
                        .map(|ticket| ticket.slug.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))),
                Resolution::Nothing => bail!(Failure::not_found(
                    "no ticket for this checkout; pass --ticket"
                )),
            };
            marker::set(&root, &checkout, ticket.id.as_str())?;
            let resume = folio.resume(project.slug.as_str(), ticket.slug.as_str())?;
            let text = if output::is_json() {
                output::resume(&resume);
                None
            } else {
                Some(output::resume_compact(&resume))
            };
            usage::resumed(&root, resume.ticket.id.as_str(), text.as_deref());
        }
        SessionCommand::End => {
            let checkout = checkout_of(&env::current_dir()?);
            match marker::take(&root, &checkout)? {
                Some(id) => {
                    let name = TicketStore::get(&store, &Id::parse(&id)?)
                        .map_or(id, |ticket| ticket.slug.to_string());
                    println!("ended session on {name}");
                }
                None => println!("no active session"),
            }
        }
        SessionCommand::List { all, live } => {
            let projects = match project.filter(|_| !all) {
                Some(reference) => {
                    let slug = Slug::parse(&reference)?;
                    vec![
                        ProjectStore::by_slug(&store, &slug)?
                            .filter(|project| !project.audit.is_deleted())
                            .ok_or_else(|| {
                                Failure::not_found(format!("project {reference} not found"))
                            })?,
                    ]
                }
                None => live_projects(&store)?,
            };
            let mut sessions = Vec::new();
            for project in &projects {
                sessions.extend(SessionStore::list(&store, &project.id)?);
            }
            if live {
                sessions.retain(|session| session.status == SessionStatus::Live);
            }
            sessions.sort_by_key(|session| std::cmp::Reverse(session.started_at));
            output::session_list(&sessions);
        }
        SessionCommand::Show { session } => {
            let project = resolve_project(&store, &scope::needed(project)?)?;
            let session = find_session(&store, &project, &session)?;
            let events = SessionEventStore::list(&store, &session)?;
            output::session_detail(&session, &events);
        }
        SessionCommand::Attach { session, ticket } => {
            let project = resolve_project(&store, &scope::needed(project)?)?;
            let mut session = find_session(&store, &project, &session)?;
            let ticket = resolve_ticket(&store, &project, &ticket)?;
            session.attach(ticket.id, chrono::Utc::now());
            SessionStore::put(&store, &session)?;
            output::session(&session);
        }
        SessionCommand::Summarize {
            session,
            handoff,
            outcome,
        } => {
            let project = resolve_project(&store, &scope::needed(project)?)?;
            let session = find_session(&store, &project, &session)?;
            let ticket_id = session.ticket_id.clone().ok_or_else(|| {
                Failure::rejected("session has no ticket; run folio session attach")
            })?;
            let kind = if handoff {
                EntryKind::Handoff
            } else {
                EntryKind::Log
            };
            let outcome = if handoff {
                Some(HandoffOutcome::parse(
                    outcome.as_deref().unwrap_or("succeeded"),
                )?)
            } else {
                None
            };
            let ticket = TicketStore::get(&store, &ticket_id)?;
            let events = SessionEventStore::list(&store, &session)?;
            let entry = folio
                .record_session_summary(&project, &ticket, &session, &events, kind, outcome)?;
            output::entry(&entry);
        }
        SessionCommand::Blob { session, blob } => {
            let project = resolve_project(&store, &scope::needed(project)?)?;
            let session = find_session(&store, &project, &session)?;
            let bytes = SessionBlobStore::get_blob(&store, &session, &blob)?;
            std::io::stdout().write_all(&bytes)?;
        }
        SessionCommand::Snapshot { session } => {
            let project = resolve_project(&store, &scope::needed(project)?)?;
            let mut session = find_session(&store, &project, &session)?;
            if project.capture != CapturePolicy::Full {
                bail!(Failure::rejected("snapshots need the full capture policy"));
            }
            if git_snapshot(&store, &mut session, None)?.is_none() {
                bail!("session working directory is not a usable git repository");
            }
            let events = SessionEventStore::list(&store, &session)?;
            output::session_detail(&session, &events);
        }
    }
    Ok(())
}

fn git_snapshot(
    store: &MarkdownStore,
    session: &mut Session,
    turn: Option<u32>,
) -> anyhow::Result<Option<folio_domain::SessionEvent>> {
    if session.cwd.is_empty() {
        return Ok(None);
    }
    let base = git_output(&session.cwd, &["rev-parse", "HEAD"]).unwrap_or_default();
    let Ok(status) = git_output(&session.cwd, &["status", "--porcelain=v1"]) else {
        return Ok(None);
    };
    let files = status
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    let events = SessionEventStore::list(store, session)?;
    let seq = events.last().map(|event| event.seq).unwrap_or(0) + 1;
    let turn_seq = turn.or_else(|| {
        events
            .iter()
            .rev()
            .find(|event| event.kind == folio_domain::SessionEventKind::TurnEnd)
            .map(|event| event.seq)
    });
    let now = chrono::Utc::now();
    let payload = serde_json::json!({
        "base_commit": base,
        "dirty": !files.is_empty(),
        "files": files,
        "turn_seq": turn_seq,
    });
    let event = folio_domain::SessionEvent::create(
        seq,
        folio_domain::SessionEventKind::Snapshot,
        folio_domain::SessionActor::Tool,
        now,
        payload.to_string(),
        format!("snapshot:{now}"),
        0,
        None,
        false,
        "derived",
        "",
    )?;
    SessionEventStore::append(store, session, std::slice::from_ref(&event))?;
    session.set_event_count(events.len() + 1, now);
    SessionStore::put(store, session)?;
    Ok(Some(event))
}

#[derive(Clone, Copy, PartialEq)]
enum TurnEnds {
    Confirmed,
    All,
}

fn git_snapshot_turn(
    store: &MarkdownStore,
    session: &mut Session,
    ends: TurnEnds,
) -> anyhow::Result<Option<folio_domain::SessionEvent>> {
    let events = SessionEventStore::list(store, session)?;
    let Some(turn) = events.iter().rev().find(|event| {
        event.kind == folio_domain::SessionEventKind::TurnEnd
            && !(ends == TurnEnds::Confirmed
                && payload_field(event, "status").as_deref() == Some("open"))
    }) else {
        return Ok(None);
    };
    let taken = events
        .iter()
        .filter(|event| event.kind == folio_domain::SessionEventKind::Snapshot)
        .filter_map(|event| payload_field(event, "turn_seq")?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    let touched = events.iter().any(|event| {
        event.seq >= taken
            && event.seq < turn.seq
            && event.kind == folio_domain::SessionEventKind::ToolCall
            && payload_field(event, "name").is_some_and(|name| touches_files(&name))
    });
    if !touched {
        return Ok(None);
    }
    git_snapshot(store, session, Some(turn.seq))
}

fn payload_field(event: &folio_domain::SessionEvent, field: &str) -> Option<String> {
    let payload: serde_json::Value = serde_json::from_str(&event.payload).ok()?;
    match payload.get(field)? {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Null => None,
        other => Some(other.to_string()),
    }
}

fn touches_files(tool: &str) -> bool {
    matches!(
        tool,
        "Write"
            | "Edit"
            | "NotebookEdit"
            | "Bash"
            | "Agent"
            | "Task"
            | "exec"
            | "exec_command"
            | "apply_patch"
            | "shell"
    ) || tool.starts_with("mcp__")
}

pub(crate) fn git_output(cwd: &str, args: &[&str]) -> anyhow::Result<String> {
    let output = std::process::Command::new("git")
        .args(["-c", "safe.bareRepository=explicit", "-c", "core.fsmonitor=false"])
        .arg("-C")
        .arg(cwd)
        .args(args)
        .output()
        .context("run git")?;
    if !output.status.success() {
        bail!(
            "git failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn live_projects(store: &MarkdownStore) -> anyhow::Result<Vec<folio_domain::Project>> {
    let mut projects = ProjectStore::list(store)?;
    projects.retain(|project| !project.audit.is_deleted());
    Ok(projects)
}

fn resolve_project(
    store: &MarkdownStore,
    reference: &str,
) -> anyhow::Result<folio_domain::Project> {
    let slug = Slug::parse(&scope::short_name(store.root(), reference.to_string())?)?;
    ProjectStore::by_slug(store, &slug)?
        .filter(|project| !project.audit.is_deleted())
        .ok_or_else(|| Failure::not_found(format!("project {reference} not found")).into())
}

fn find_session(
    store: &MarkdownStore,
    project: &folio_domain::Project,
    reference: &str,
) -> anyhow::Result<Session> {
    let sessions = SessionStore::list(store, &project.id)?;
    sessions
        .into_iter()
        .find(|session| session.source_session_id == reference || session.id.as_str() == reference)
        .ok_or_else(|| Failure::not_found(format!("session {reference} not found")).into())
}

enum Resolution {
    Found(Box<folio_domain::Ticket>),
    Several(Vec<folio_domain::Ticket>),
    Nothing,
}

fn checkout_of(directory: &Path) -> PathBuf {
    directory
        .to_str()
        .and_then(|directory| git_output(directory, &["rev-parse", "--show-toplevel"]).ok())
        .map_or_else(|| directory.to_path_buf(), PathBuf::from)
}

fn resolve_session_ticket(
    root: &Path,
    store: &MarkdownStore,
    project: &folio_domain::Project,
    checkout: &Path,
    explicit: Option<String>,
) -> anyhow::Result<Resolution> {
    let explicit = explicit.or_else(|| env::var("FOLIO_TICKET").ok());
    if let Some(reference) = explicit {
        let ticket = resolve_ticket(store, project, &reference)?;
        return Ok(Resolution::Found(Box::new(ticket)));
    }
    let tickets = live_tickets(store, project)?;
    if let Some(id) = marker::get(root, checkout)?
        && let Some(ticket) = tickets.iter().find(|ticket| {
            ticket.id.as_str() == id && !matches!(ticket.status, Status::Done | Status::Cancelled)
        })
    {
        return Ok(Resolution::Found(Box::new(ticket.clone())));
    }
    let branch = git_output(
        checkout.to_str().unwrap_or_default(),
        &["rev-parse", "--abbrev-ref", "HEAD"],
    )
    .unwrap_or_default();
    Ok(guess_ticket(tickets, &branch))
}

fn imported_ticket(
    store: &MarkdownStore,
    project: &folio_domain::Project,
    branch: &str,
) -> anyhow::Result<Option<Id>> {
    if let Ok(reference) = env::var("FOLIO_TICKET") {
        return Ok(Some(resolve_ticket(store, project, &reference)?.id));
    }
    Ok(match guess_ticket(live_tickets(store, project)?, branch) {
        Resolution::Found(ticket) => Some(ticket.id),
        Resolution::Several(_) | Resolution::Nothing => None,
    })
}

fn live_tickets(
    store: &MarkdownStore,
    project: &folio_domain::Project,
) -> anyhow::Result<Vec<folio_domain::Ticket>> {
    let mut tickets = TicketStore::list(store, &project.id)?;
    tickets.retain(|ticket| !ticket.audit.is_deleted());
    Ok(tickets)
}

fn guess_ticket(tickets: Vec<folio_domain::Ticket>, branch: &str) -> Resolution {
    let candidate = branch
        .strip_prefix("feat/")
        .or_else(|| branch.split('/').next())
        .unwrap_or(branch);
    if let Some(ticket) = tickets
        .iter()
        .find(|ticket| ticket.slug.to_string() == candidate)
    {
        return Resolution::Found(Box::new(ticket.clone()));
    }
    let mut in_progress: Vec<_> = tickets
        .into_iter()
        .filter(|ticket| ticket.status == Status::InProgress)
        .collect();
    match in_progress.len() {
        0 => Resolution::Nothing,
        1 => Resolution::Found(Box::new(in_progress.remove(0))),
        _ => Resolution::Several(in_progress),
    }
}

fn resolve_ticket(
    store: &MarkdownStore,
    project: &folio_domain::Project,
    reference: &str,
) -> anyhow::Result<folio_domain::Ticket> {
    if let Ok(slug) = Slug::parse(reference)
        && let Some(ticket) = TicketStore::by_slug(store, &project.id, &slug)?
            .filter(|ticket| !ticket.audit.is_deleted())
    {
        return Ok(ticket);
    }
    let ticket = TicketStore::get(store, &Id::parse(reference)?)?;
    if ticket.audit.is_deleted() {
        bail!(Failure::not_found(format!("ticket {reference} not found")));
    }
    if ticket.project_id != project.id {
        bail!(Failure::not_found(format!(
            "ticket {reference} is not in {}",
            project.slug
        )));
    }
    Ok(ticket)
}

fn capture_source(agent: Agent) -> &'static dyn CaptureSource {
    match agent {
        Agent::Claude => &ClaudeSource,
        Agent::Codex => &CodexSource,
    }
}

fn capture_origin(source: &dyn CaptureSource, path: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    match path {
        Some(path) => Ok(path),
        None => source
            .default_roots()?
            .into_iter()
            .next()
            .context("no capture root"),
    }
}

fn discover_sessions(
    source: &dyn CaptureSource,
    path: Option<PathBuf>,
) -> anyhow::Result<Vec<SessionRef>> {
    Ok(source.discover(&[capture_origin(source, path)?])?)
}

fn raw_archive_path(root: &Path, source_id: &str) -> PathBuf {
    root.join(".folio/capture/raw")
        .join(format!("{}.jsonl.gz", sanitize_component(source_id)))
}

fn remove_raw_archive(root: &Path, source_id: &str) -> anyhow::Result<()> {
    match fs::remove_file(raw_archive_path(root, source_id)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

fn write_raw_archive(root: &Path, source_id: &str, raw: &[u8]) -> anyhow::Result<()> {
    fs::create_dir_all(root.join(".folio/capture/raw"))?;
    let path = raw_archive_path(root, source_id);
    let file = fs::File::create(path)?;
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder.write_all(raw)?;
    encoder.finish()?;
    Ok(())
}

fn sanitize_component(value: &str) -> String {
    let sanitized: String = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    if sanitized.is_empty() {
        "session".to_string()
    } else {
        sanitized
    }
}

fn stats(root: Option<PathBuf>, since: Option<u32>) -> anyhow::Result<()> {
    let now = Utc::now();
    let window = since.map(|days| now - chrono::Duration::days(days.into()));
    let mut loops = crate::metrics::Loop::default();
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let projects = live_projects(&store)?;
    let mut view = crate::present::StatsView {
        projects: projects.len(),
        tickets: 0,
        sessions: 0,
        events: 0,
        logs: 0,
        handoffs: 0,
        docs: 0,
        journals: 0,
        decisions: 0,
        interviews: 0,
        feedback: 0,
        knowledge: KnowledgeStore::list(&store)?
            .iter()
            .filter(|note| !note.audit.is_deleted())
            .count(),
        since_days: since,
        loop_sessions: 0,
        sessions_with_written_handoff: 0,
        sessions_with_draft_handoff: 0,
        stale_tickets: Vec::new(),
        median_minutes_to_first_log: None,
        resumes: None,
        resumes_per_day: None,
        median_resume_tokens: None,
        claim_conflicts: None,
    };
    for project in &projects {
        let mut tickets = TicketStore::list(&store, &project.id)?;
        tickets.retain(|ticket| !ticket.audit.is_deleted());
        view.tickets += tickets.len();
        let sessions = SessionStore::list(&store, &project.id)?;
        for session in &sessions {
            view.sessions += 1;
            view.events += session.event_count as usize;
        }
        let mut entries = EntryStore::list(&store, &project.id)?;
        entries.retain(|entry| !entry.audit.is_deleted());
        loops.add(&tickets, &entries, &sessions, window, now);
        for entry in &entries {
            match entry.kind {
                EntryKind::Log => view.logs += 1,
                EntryKind::Handoff => view.handoffs += 1,
                EntryKind::Doc => view.docs += 1,
                EntryKind::Journal => view.journals += 1,
                EntryKind::Resolution => {}
            }
        }
        view.decisions += DecisionStore::list(&store, &project.id)?.len();
        view.interviews += InterviewStore::list(&store, &project.id)?.len();
        view.feedback += FeedbackStore::list(&store, &project.id)?.len();
    }
    view.loop_sessions = loops.sessions;
    view.sessions_with_written_handoff = loops.written;
    view.sessions_with_draft_handoff = loops.drafted;
    view.median_minutes_to_first_log = loops.median_minutes_to_first_log();
    view.stale_tickets = loops.stale;
    if let Some(events) = usage::read(&root)? {
        let recorded = crate::metrics::usage(&events, since, now);
        view.resumes = Some(recorded.resumes);
        view.resumes_per_day = Some(recorded.resumes_per_day);
        view.median_resume_tokens = recorded.median_resume_tokens;
        view.claim_conflicts = Some(recorded.claim_conflicts);
    }
    output::stats(&view);
    Ok(())
}

fn doctor(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let info = WorkspaceStore::info(&store)?;
    let projects = live_projects(&store)?;
    let mut sessions = 0usize;
    for project in &projects {
        sessions += SessionStore::list(&store, &project.id)?.len();
    }
    let (raw_files, raw_bytes) = raw_archive_stats(&root)?;
    let sync = GitSync::new(root.clone()).status()?;
    let current = fs::canonicalize(env::current_dir()?)?;
    let folder = if current.starts_with(fs::canonicalize(&root)?) {
        root.clone()
    } else {
        current
    };
    let project = scope::select(&root, &folder)?.map(|selection| selection.project);
    let last_handoff = last_written_handoff(&store, &projects, project.as_deref())?;
    output::doctor(&crate::present::DoctorView {
        workspace: info.name,
        root: root.display().to_string(),
        projects: projects.len(),
        git_repo: sync.is_repo,
        git_branch: sync.branch,
        git_dirty: sync.dirty,
        git_ahead: sync.ahead,
        git_behind: sync.behind,
        claude_block: has_agent_block(&folder.join("CLAUDE.md")),
        codex_block: has_agent_block(&folder.join("AGENTS.md")),
        hooks: installed_hooks(&folder)?,
        last_handoff,
        folder: folder.display().to_string(),
        project,
        sessions,
        raw_files,
        raw_bytes,
        thread_save: integrations::registry()?
            .iter()
            .map(|host| format!("{} {}", host.id, host.thread_save.as_str()))
            .collect(),
    });
    Ok(())
}

fn has_agent_block(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| text.contains(BLOCK_START))
}

fn installed_hooks(folder: &Path) -> anyhow::Result<Vec<String>> {
    let executable = env::current_exe()?;
    let settings: Vec<serde_json::Value> = ["settings.json", "settings.local.json"]
        .iter()
        .filter_map(|file| fs::read_to_string(folder.join(".claude").join(file)).ok())
        .filter_map(|text| serde_json::from_str(&text).ok())
        .collect();
    let mut installed: Vec<String> = CLAUDE_HOOKS
        .iter()
        .filter(|(event, action)| {
            settings
                .iter()
                .filter_map(|value| value["hooks"][event].as_array())
                .flatten()
                .filter_map(|entry| entry["hooks"].as_array())
                .flatten()
                .filter_map(|item| item["command"].as_str())
                .any(|command| is_folio_hook(command, &executable, action))
        })
        .map(|(_, action)| action.to_string())
        .collect();
    let directory = folder.display().to_string();
    if let Ok(hooks) = git_output(&directory, &["rev-parse", "--git-path", "hooks"])
        && fs::read_to_string(folder.join(hooks).join("post-commit"))
            .is_ok_and(|text| text.contains(GIT_HOOK))
    {
        installed.push("post-commit".to_string());
    }
    Ok(installed)
}

fn last_written_handoff(
    store: &MarkdownStore,
    projects: &[folio_domain::Project],
    selected: Option<&str>,
) -> anyhow::Result<Option<DateTime<Utc>>> {
    let mut latest = None;
    for project in projects {
        if selected.is_some_and(|slug| project.slug.as_str() != slug) {
            continue;
        }
        let written = EntryStore::list(store, &project.id)?
            .into_iter()
            .filter(|entry| {
                entry.kind == EntryKind::Handoff && !entry.is_draft() && !entry.audit.archived
            })
            .map(|entry| entry.created_at)
            .max();
        latest = latest.max(written);
    }
    Ok(latest)
}

fn run_hook(root: Option<PathBuf>, event: &str) -> anyhow::Result<()> {
    let switched_off = ["FOLIO_HOOKS", "FOLIO_CAPTURE"]
        .iter()
        .any(|name| env::var(name).ok().as_deref() == Some("0"));
    if switched_off {
        return Ok(());
    }
    if let Err(error) = hook_inner(root, event)
        && env::var("FOLIO_DEBUG").is_ok()
    {
        eprintln!("folio hook: {error}");
    }
    Ok(())
}

fn hook_inner(root: Option<PathBuf>, event: &str) -> anyhow::Result<()> {
    if event == "post-commit" {
        return record_commit(root);
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let payload: serde_json::Value = serde_json::from_str(&input)?;
    if event == "session-start" {
        return session_start_context(root, &payload);
    }
    let tool = payload.get("tool_name").and_then(serde_json::Value::as_str);
    if event == POST_TOOL && !tool.is_some_and(touches_files) {
        return Ok(());
    }
    let imported = import_hook_transcript(root.clone(), event, &payload);
    match event {
        "stop" => draft_hook_handoff(root, &payload)?,
        "pre-compact" => write_hook_checkpoint(root, &payload)?,
        _ => {}
    }
    imported
}

fn import_hook_transcript(
    root: Option<PathBuf>,
    event: &str,
    payload: &serde_json::Value,
) -> anyhow::Result<()> {
    let transcript = payload
        .get("transcript_path")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("hook payload has no transcript_path"))?;
    let cwd = payload
        .get("cwd")
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from);
    let root = workspace_root(root.or(cwd.clone()))?;
    let store = MarkdownStore::new(root.clone());
    let projects = live_projects(&store)?;
    if projects.is_empty() {
        bail!("no projects");
    }
    let directory = match cwd.clone() {
        Some(cwd) => cwd,
        None => env::current_dir()?,
    };
    let project = match scope::select(&root, &directory)?.map(|selection| selection.project) {
        Some(reference) => {
            let slug = Slug::parse(&reference)?;
            ProjectStore::by_slug(&store, &slug)?
                .filter(|project| !project.audit.is_deleted())
                .ok_or_else(|| Failure::not_found(format!("project {reference} not found")))?
        }
        None if projects.len() == 1 => projects[0].clone(),
        None => bail!(Failure::rejected(
            "no default project; run `folio use PROJECT --here` in this folder"
        )),
    };
    let now = HookTime {
        ended_at: chrono::Utc::now(),
        snapshot: true,
    };
    import_transcript(
        root,
        project,
        event,
        Agent::Claude,
        Path::new(transcript),
        now,
    )
}

struct HookTime {
    ended_at: DateTime<Utc>,
    snapshot: bool,
}

fn import_transcript(
    root: PathBuf,
    project: folio_domain::Project,
    event: &str,
    agent: Agent,
    transcript: &Path,
    time: HookTime,
) -> anyhow::Result<()> {
    if project.capture == CapturePolicy::Off {
        return Ok(());
    }
    let source = capture_source(agent);
    let (root, store, project, references) = capture_context(
        Some(root),
        source,
        Some(transcript.to_path_buf()),
        Some(project.slug.to_string()),
    )?;
    let _lock = if event == POST_TOOL {
        runtime::lock_within(root.clone(), std::time::Duration::from_secs(1))?
    } else {
        runtime::lock(root.clone())?
    };
    import_references(
        &root,
        &store,
        &project,
        source,
        ParseOptions::default(),
        &references,
        Keep::Live,
    )?;
    if event != POST_TOOL
        && let Some(reference) = references.first()
        && let Some(mut session) = SessionStore::by_source(
            &store,
            &project.id,
            source.name(),
            &reference.source_session_id,
        )?
    {
        let full = project.capture == CapturePolicy::Full;
        if event == "stop" {
            session.finish(SessionStatus::Ended, time.ended_at);
            SessionStore::put(&store, &session)?;
            if full && time.snapshot {
                let _ = git_snapshot_turn(&store, &mut session, TurnEnds::All);
            }
        } else if full {
            let _ = git_snapshot(&store, &mut session, None);
        }
    }
    Ok(())
}

fn hook_project(
    root: &Path,
    store: &MarkdownStore,
    directory: &Path,
) -> anyhow::Result<Option<folio_domain::Project>> {
    let projects = live_projects(store)?;
    let Some(selection) = scope::select(root, directory)? else {
        return Ok((projects.len() == 1).then(|| projects[0].clone()));
    };
    let reference = selection.project;
    let slug = Slug::parse(&reference)?;
    let project = ProjectStore::by_slug(store, &slug)?
        .filter(|project| !project.audit.is_deleted())
        .ok_or_else(|| Failure::not_found(format!("project {reference} not found")))?;
    Ok(Some(project))
}

struct HookTarget {
    root: PathBuf,
    project: folio_domain::Project,
    ticket: folio_domain::Ticket,
    session: String,
}

fn hook_target(
    root: Option<PathBuf>,
    payload: &serde_json::Value,
) -> anyhow::Result<Option<HookTarget>> {
    let text = |key: &str| payload.get(key).and_then(serde_json::Value::as_str);
    let (Some(session), Some(cwd)) = (text("session_id"), text("cwd")) else {
        return Ok(None);
    };
    let root = fs::canonicalize(workspace_root(root.or_else(|| Some(cwd.into())))?)?;
    let store = MarkdownStore::new(root.clone());
    let directory = PathBuf::from(cwd);
    let Some(project) = hook_project(&root, &store, &directory)? else {
        return Ok(None);
    };
    let checkout = checkout_of(&directory);
    let Resolution::Found(ticket) =
        resolve_session_ticket(&root, &store, &project, &checkout, None)?
    else {
        return Ok(None);
    };
    env::set_current_dir(&directory)?;
    Ok(Some(HookTarget {
        root,
        project,
        ticket: *ticket,
        session: session.to_string(),
    }))
}

fn draft_hook_handoff(root: Option<PathBuf>, payload: &serde_json::Value) -> anyhow::Result<()> {
    let Some(target) = hook_target(root, payload)? else {
        return Ok(());
    };
    let quotable = target.project.capture == CapturePolicy::Full;
    let from = payload
        .get("transcript_path")
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from)
        .filter(|path| quotable && path.is_file());
    hand_off(Stop {
        root: target.root,
        project: target.project.slug.to_string(),
        ticket: target.ticket.id.to_string(),
        note: None,
        drafting: Drafting {
            draft: false,
            auto: true,
            yes: false,
            from,
        },
        outcome: HandoffOutcome::parse("succeeded")?,
        allow_dirty: false,
        hook_session: Some(target.session),
    })?;
    Ok(())
}

fn write_hook_checkpoint(root: Option<PathBuf>, payload: &serde_json::Value) -> anyhow::Result<()> {
    let Some(target) = hook_target(root, payload)? else {
        return Ok(());
    };
    let checkout = current_checkout(&target.root)?;
    let _lock = runtime::lock(target.root.clone())?;
    let folio = runtime::build(target.root.clone());
    let project = target.project.slug.to_string();
    let resume = folio.resume(&project, target.ticket.id.as_str())?;
    let questions = resume
        .interviews
        .iter()
        .flat_map(|interview| {
            interview
                .questions
                .iter()
                .filter(|question| question.status == QuestionStatus::Open)
                .map(|question| format!("{} {}: {}", interview.slug, question.id, question.title))
        })
        .collect();
    let previous = resume.written_handoff.as_ref().or(resume
        .handoff
        .as_ref()
        .filter(|handoff| !handoff.is_draft()));
    let body = draft::checkpoint(
        &draft::Evidence {
            checkout: checkout.as_ref(),
            previous,
            open_children: &resume.open_children,
            verify_run: resume.verify_run.as_ref(),
            last_message: None,
        },
        questions,
    );
    let last = resume.logs.iter().find(|log| {
        log.meta
            .get("source")
            .is_some_and(|source| source == "hook")
            && log.meta.get("session") == Some(&target.session)
    });
    if last.is_some_and(|log| log.body.trim_end() == body.trim_end()) {
        return Ok(());
    }
    let mut meta = provenance_meta();
    meta.insert("source".to_string(), "hook".to_string());
    meta.insert("session".to_string(), target.session);
    stamp_model(&target.root, &mut meta);
    if let Some(checkout) = &checkout {
        meta.insert("commit".to_string(), checkout.head.clone());
    }
    folio.write_entry(NewEntry {
        origin: EntryOrigin {
            branch: checkout
                .and_then(|checkout| checkout.branch)
                .unwrap_or_default(),
            pr: String::new(),
            external_ref: String::new(),
        },
        project,
        kind: EntryKind::Log,
        ticket: Some(resume.ticket.id.to_string()),
        plan: None,
        title: None,
        slug: None,
        body,
        tags: Vec::new(),
        outcome: None,
        meta,
    })?;
    Ok(())
}

fn print_session_context(text: &str) {
    println!(
        "{}",
        serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "SessionStart",
                "additionalContext": text,
            }
        })
    );
}

fn unbound_hint(
    root: &Path,
    directory: &Path,
    tickets: &[folio_domain::Ticket],
) -> anyhow::Result<String> {
    let root = fs::canonicalize(root)?;
    let workspace = if fs::canonicalize(directory)?.starts_with(&root) {
        String::new()
    } else {
        format!(" --root \"{}\"", root.display())
    };
    let mut hint =
        format!("folio: no ticket bound, run `folio{workspace} session start --ticket <slug>`");
    if !tickets.is_empty() {
        let slugs: Vec<String> = tickets
            .iter()
            .take(HINTED)
            .map(|ticket| ticket.slug.to_string())
            .collect();
        hint.push_str(&format!("; in progress: {}", slugs.join(", ")));
    }
    Ok(hint)
}

const HINTED: usize = 5;

fn session_start_context(root: Option<PathBuf>, payload: &serde_json::Value) -> anyhow::Result<()> {
    let cwd = payload
        .get("cwd")
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from);
    let root = workspace_root(root.or(cwd.clone()))?;
    let store = MarkdownStore::new(root.clone());
    let directory = match cwd.clone() {
        Some(cwd) => cwd,
        None => env::current_dir()?,
    };
    let Some(project) = hook_project(&root, &store, &directory)? else {
        return Ok(());
    };
    let (text, resumed) = session_context(&root, &store, &project, &directory, None, &[])?;
    if let Some(ticket) = resumed {
        usage::resumed(&root, &ticket, None);
    }
    print_session_context(&text.text);
    Ok(())
}

fn session_context(
    root: &Path,
    store: &MarkdownStore,
    project: &folio_domain::Project,
    directory: &Path,
    explicit: Option<String>,
    flags: &[String],
) -> anyhow::Result<(context::Rendered, Option<String>)> {
    with_session_context(root, store, project, directory, explicit, flags, |bundle| {
        let resumed = match &bundle.focus {
            context::Focus::Ticket(resume) => Some(resume.ticket.id.to_string()),
            context::Focus::Unbound(_) => None,
        };
        (bundle.render(), resumed)
    })
}

fn with_session_context<T>(
    root: &Path,
    store: &MarkdownStore,
    project: &folio_domain::Project,
    directory: &Path,
    explicit: Option<String>,
    flags: &[String],
    read: impl FnOnce(&context::Context) -> T,
) -> anyhow::Result<T> {
    let folio = runtime::build(root.to_path_buf());
    let slug = project.slug.as_str();
    let checkout = checkout_of(directory);
    let (ticket, hint) =
        match resolve_session_ticket(root, store, project, &checkout, explicit)? {
            Resolution::Found(ticket) => (Some(ticket), String::new()),
            Resolution::Several(tickets) => (None, unbound_hint(root, directory, &tickets)?),
            Resolution::Nothing => (None, unbound_hint(root, directory, &[])?),
        };
    let resume = ticket
        .as_ref()
        .map(|ticket| folio.resume(slug, ticket.slug.as_str()))
        .transpose()?;
    let bundle = context::Context {
        project: slug,
        focus: match &resume {
            Some(resume) => context::Focus::Ticket(resume),
            None => context::Focus::Unbound(hint),
        },
        rules: Vec::new(),
        pinned: Vec::new(),
        unread: false,
    };
    let mut bundle = bundle;
    match folio.standing_rules(slug, ticket.as_deref(), flags) {
        Ok(rules) => bundle.rules = rules,
        Err(_) => bundle.unread = true,
    }
    match folio.pinned(slug) {
        Ok(pinned) => bundle.pinned = pinned,
        Err(_) => bundle.unread = true,
    }
    Ok(read(&bundle))
}

fn list_flags(
    root: Option<PathBuf>,
    project: Option<String>,
    stale_days: i64,
    orphan_days: i64,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let project = resolve_project(&store, &scope::require(&root, project)?)?;
    let folio = runtime::build(root.clone());
    let sessions = SessionStore::list(&store, &project.id)?;
    let limits = FlagLimits {
        stale_days,
        orphan_days,
        ..Default::default()
    };
    let mut found = folio.flags(project.slug.as_str(), &sessions, limits)?;
    found.extend(drift(&root, &folio, &project)?);
    output::flags(&found);
    Ok(())
}

fn drift(
    root: &Path,
    folio: &folio_application::Folio,
    project: &folio_domain::Project,
) -> anyhow::Result<Vec<Flag>> {
    let directory = env::current_dir()?;
    let bound = scope::select(root, &directory)?
        .map(|selection| scope::short_name(root, selection.project))
        .transpose()?
        .is_some_and(|selected| selected == project.slug.as_str());
    let checkout = checkout_of(&directory);
    let workspace = checkout_of(root);
    let Some(current) = checkout
        .to_str()
        .filter(|_| bound && fs::canonicalize(&checkout).ok() != fs::canonicalize(&workspace).ok())
        .and_then(|path| git_output(path, &["branch", "--show-current"]).ok())
        .filter(|branch| !branch.is_empty())
    else {
        return Ok(Vec::new());
    };
    let filter = TicketFilter {
        statuses: vec![folio_domain::Status::InProgress],
        ..Default::default()
    };
    let mut found = Vec::new();
    for ticket in folio.list_tickets(project.slug.as_str(), &filter)? {
        let resume = folio.resume(project.slug.as_str(), ticket.slug.as_str())?;
        let Some(handoff) = resume.handoff else {
            continue;
        };
        if !handoff.branch.is_empty() && handoff.branch != current {
            let branch = &handoff.branch;
            found.push(Flag {
                kind: FlagKind::Drift,
                record: "ticket",
                id: ticket.id.to_string(),
                slug: ticket.slug.to_string(),
                title: ticket.title.clone(),
                reason: format!("handoff was written on {branch}, this checkout is on {current}"),
                at: handoff.created_at,
            });
        }
    }
    Ok(found)
}

fn context(
    root: Option<PathBuf>,
    project: Option<String>,
    ticket: Option<String>,
    rules: Vec<String>,
) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let store = MarkdownStore::new(root.clone());
    let directory = env::current_dir()?;
    let project = match project {
        Some(reference) => resolve_project(&store, &reference)?,
        None => hook_project(&root, &store, &directory)?.ok_or_else(|| {
            Failure::usage("no project: pass --project, or run `folio use PROJECT --here`")
        })?,
    };
    with_session_context(
        &root,
        &store,
        &project,
        &directory,
        ticket,
        &rules,
        |bundle| {
            if output::is_json() {
                println!("{}", bundle.json());
            } else {
                println!("{}", bundle.render().text);
            }
        },
    )
}

fn capture_prune(root: Option<PathBuf>, before_days: u64, dry_run: bool) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let directory = root.join(".folio/capture/raw");
    if !directory.exists() {
        println!("no raw capture archive");
        return Ok(());
    }
    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(
            before_days.saturating_mul(86_400),
        ))
        .unwrap_or(std::time::UNIX_EPOCH);
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.modified()? >= cutoff {
            continue;
        }
        files += 1;
        bytes += metadata.len();
        if !dry_run {
            fs::remove_file(entry.path())?;
        }
    }
    if dry_run {
        println!("would prune {files} raw files ({bytes} bytes)");
    } else {
        println!("pruned {files} raw files ({bytes} bytes)");
    }
    Ok(())
}

fn raw_archive_stats(root: &Path) -> anyhow::Result<(usize, u64)> {
    let directory = root.join(".folio/capture/raw");
    if !directory.exists() {
        return Ok((0, 0));
    }
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            files += 1;
            bytes += entry.metadata()?.len();
        }
    }
    Ok((files, bytes))
}
