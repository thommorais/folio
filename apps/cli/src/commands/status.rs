use std::path::PathBuf;
use std::{env, fs};

use chrono::{DateTime, Utc};
use folio_adapter_git::GitSync;
use folio_application::ports::SyncPort;
use folio_application::{DecisionFilter, FeedbackFilter, Folio, InterviewFilter, KnowledgeFilter};
use folio_domain::audit::Archived;
use folio_domain::{EntryFilter, EntryKind, TicketFilter};

use super::setup::{has_agent_block, installed_hooks};
use crate::{integrations, output, runtime, scope, usage};

pub(super) fn status(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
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

pub(super) fn stats(root: Option<PathBuf>, since: Option<u32>) -> anyhow::Result<()> {
    let now = Utc::now();
    let window = since.map(|days| now - chrono::Duration::days(days.into()));
    let mut loops = crate::metrics::Loop::default();
    let root = scope::workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let projects = folio.list_projects()?;
    let archived = Archived::Include;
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
        knowledge: folio
            .list_knowledge(&KnowledgeFilter {
                archived,
                ..KnowledgeFilter::default()
            })?
            .len(),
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
        let slug = project.slug.as_str();
        let tickets = folio.list_tickets(
            slug,
            &TicketFilter {
                include_archived: true,
                ..TicketFilter::default()
            },
        )?;
        view.tickets += tickets.len();
        let sessions = folio.list_sessions(project)?;
        for session in &sessions {
            view.sessions += 1;
            view.events += session.event_count as usize;
        }
        let entries = folio.list_entries(
            slug,
            &EntryFilter {
                archived,
                ..EntryFilter::default()
            },
        )?;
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
        view.decisions += folio
            .list_decisions(
                slug,
                &DecisionFilter {
                    archived,
                    ..DecisionFilter::default()
                },
            )?
            .len();
        view.interviews += folio
            .list_interviews(
                slug,
                &InterviewFilter {
                    archived,
                    ..InterviewFilter::default()
                },
            )?
            .len();
        view.feedback += folio
            .list_feedback(
                slug,
                &FeedbackFilter {
                    archived,
                    ..FeedbackFilter::default()
                },
            )?
            .len();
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

pub(super) fn doctor(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let info = folio.workspace_info()?;
    let projects = folio.list_projects()?;
    let mut sessions = 0usize;
    for project in &projects {
        sessions += folio.list_sessions(project)?.len();
    }
    let (raw_files, raw_bytes) = crate::capture::raw_archive_stats(&root)?;
    let sync = GitSync::new(root.clone()).status()?;
    let current = fs::canonicalize(env::current_dir()?)?;
    let folder = if current.starts_with(fs::canonicalize(&root)?) {
        root.clone()
    } else {
        current
    };
    let project = scope::select(&root, &folder)?.map(|selection| selection.project);
    let last_handoff = last_written_handoff(&folio, &projects, project.as_deref())?;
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

fn last_written_handoff(
    folio: &Folio,
    projects: &[folio_domain::Project],
    selected: Option<&str>,
) -> anyhow::Result<Option<DateTime<Utc>>> {
    let mut latest = None;
    for project in projects {
        if selected.is_some_and(|slug| project.slug.as_str() != slug) {
            continue;
        }
        let written = folio
            .list_handoffs(project.slug.as_str(), true, Archived::default())?
            .into_iter()
            .filter(|handoff| !handoff.is_draft())
            .map(|entry| entry.created_at)
            .max();
        latest = latest.max(written);
    }
    Ok(latest)
}
