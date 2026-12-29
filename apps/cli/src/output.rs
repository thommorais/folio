use crate::present::PurgedView;
use folio_application::Purged;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use folio_application::ports::{SyncReport, SyncStatus, WorkspaceInfo};
use folio_application::{FinishedInterview, PendingInterview, Removal, Resume, TagCount};
use folio_domain::{
    Claim, Decision, Entry, Feedback, Interview, InterviewEvent, Knowledge, Plan, Project,
    SearchHit, Session, SessionEvent, Ticket, TicketEvent,
};
use serde::Serialize;

use crate::present::{
    CaptureStatusView, ClaimView, DecisionView, DoctorView, EntryView, FeedbackView,
    FinishedInterviewView, InterviewEventView, InterviewView, KnowledgeView, MigrationView,
    PendingInterviewView, PlanView, ProjectSummaryView, ProjectView, RemovalView, ResumeView,
    SearchHitView, SyncReportView, SyncStatusView, TagCountView, TicketView, WorkspaceStatusView,
    WorkspaceView,
};
use crate::scope::Selection;

static JSON: AtomicBool = AtomicBool::new(false);

pub fn set_json(enabled: bool) {
    JSON.store(enabled, Ordering::Relaxed);
}

pub fn is_json() -> bool {
    JSON.load(Ordering::Relaxed)
}

fn emit<T: Serialize>(value: &T) {
    let text = serde_json::to_string_pretty(value).expect("serialize output");
    println!("{text}");
}

pub fn removal(removal: &Removal) {
    if is_json() {
        emit(&RemovalView::from(removal));
        return;
    }
    println!("deleted {}", removal.id);
    if removal.detached > 0 {
        println!("  records detached: {}", removal.detached);
    }
    if removal.deleted > 0 {
        println!("  linked records deleted: {}", removal.deleted);
    }
}

pub fn backfilled(tickets: usize, dry_run: bool) {
    if is_json() {
        emit(&serde_json::json!({ "tickets": tickets, "dry_run": dry_run }));
        return;
    }
    if dry_run {
        println!("{tickets} tickets would get times from their history");
    } else {
        println!("filled times on {tickets} tickets from their history");
    }
}

pub fn purged(purged: &Purged) {
    if is_json() {
        emit(&PurgedView::from(purged));
        return;
    }
    println!(
        "purged {} projects, {} tickets, {} plans, {} entries, {} knowledge notes",
        purged.projects,
        purged.tickets.len(),
        purged.plans,
        purged.entries,
        purged.knowledge
    );
    if purged.detached > 0 {
        println!("  records detached: {}", purged.detached);
    }
}

pub fn project(project: &Project) {
    if is_json() {
        emit(&ProjectView::from(project));
        return;
    }
    println!("{}  {}", project.slug, project.name);
    if !project.description.is_empty() {
        println!("  {}", project.description);
    }
    if project.audit.archived {
        println!("  archived");
    }
    println!("  id: {}", project.id);
}

pub fn project_list(projects: &[Project]) {
    if is_json() {
        let views: Vec<ProjectView> = projects.iter().map(ProjectView::from).collect();
        emit(&views);
        return;
    }
    if projects.is_empty() {
        println!("no projects");
        return;
    }
    for project in projects {
        println!("{:<28} {}", project.slug.as_str(), project.name);
    }
}

pub fn ticket(ticket: &Ticket) {
    if is_json() {
        emit(&TicketView::from(ticket));
        return;
    }
    println!("{}  {}", ticket.slug, ticket.title);
    print!("  {}  {}", ticket.status.as_str(), ticket.priority.as_str());
    if let Some(size) = ticket.size {
        print!("  size {}", size.points());
    }
    if !ticket.tags.is_empty() {
        print!("  {}", ticket.tags.join(","));
    }
    println!();
    if !ticket.note.is_empty() {
        println!("  note: {}", ticket.note);
    }
    if !ticket.resolution.is_empty() {
        println!("  resolution: {}", ticket.resolution);
    }
    if !ticket.assignee.is_empty() {
        println!("  assignee: {}", ticket.assignee);
    }
    if let Some(due) = ticket.due_date {
        println!("  due: {}", due.format("%Y-%m-%d"));
    }
    if !ticket.external_ref.is_empty() {
        println!("  external ref: {}", ticket.external_ref);
    }
    if let Some(wayfinder) = ticket.wayfinder {
        println!("  wayfinder: {}", wayfinder.as_str());
    }
    if !ticket.depends_on.is_empty() {
        let ids: Vec<&str> = ticket.depends_on.iter().map(|id| id.as_str()).collect();
        println!("  depends on: {}", ids.join(", "));
    }
    println!("  id: {}", ticket.id);
    for (label, at) in [("started", ticket.started_at), ("closed", ticket.closed_at)] {
        if let Some(at) = at {
            println!("  {label}: {}", at.format("%Y-%m-%d %H:%M"));
        }
    }
    audit_lines(ticket.updated_at, &ticket.audit);
    if !ticket.body.is_empty() {
        println!();
        println!("{}", ticket.body);
    }
}

fn audit_lines(updated_at: chrono::DateTime<chrono::Utc>, audit: &folio_domain::audit::Audit) {
    let when = |at: Option<chrono::DateTime<chrono::Utc>>| {
        at.map(|at| at.format("%Y-%m-%d %H:%M").to_string())
    };
    let line = |label: &str, at: Option<String>, by: &str| {
        let mut text = format!("  {label}:");
        if let Some(at) = at {
            text.push_str(&format!(" {at}"));
        }
        if !by.is_empty() {
            text.push_str(&format!(" by {by}"));
        }
        println!("{text}");
    };
    line("updated", when(Some(updated_at)), &audit.updated_by);
    if audit.archived {
        line("archived", when(audit.archived_at), &audit.archived_by);
    }
    if audit.is_deleted() {
        line("deleted", when(audit.deleted_at), &audit.deleted_by);
    }
}

pub fn brief(
    record: &Ticket,
    children: &[Ticket],
    plans: &[Plan],
    docs: &[Entry],
    journal: &[Entry],
) {
    if is_json() {
        emit(&serde_json::json!({
            "ticket": TicketView::from(record),
            "children": children.iter().map(TicketView::from).collect::<Vec<_>>(),
            "plans": plans.iter().map(PlanView::from).collect::<Vec<_>>(),
            "docs": docs.iter().map(EntryView::from).collect::<Vec<_>>(),
            "journal": journal.iter().map(EntryView::from).collect::<Vec<_>>(),
        }));
        return;
    }
    ticket(record);
    if !children.is_empty() {
        println!("\nchildren:");
        ticket_list(children);
    }
    if !plans.is_empty() {
        println!("\nplans:");
        plan_list(plans);
    }
    if !docs.is_empty() {
        println!("\ndocs:");
        entry_list(docs);
    }
    if !journal.is_empty() {
        println!("\njournal:");
        entry_list(journal);
    }
}

pub fn ticket_list(tickets: &[Ticket]) {
    if is_json() {
        let views: Vec<TicketView> = tickets.iter().map(TicketView::from).collect();
        emit(&views);
        return;
    }
    if tickets.is_empty() {
        println!("no tickets");
        return;
    }
    for ticket in tickets {
        println!(
            "{:<12} {:<6} {:<28} {}",
            ticket.status.as_str(),
            ticket.priority.as_str(),
            ticket.slug.as_str(),
            ticket.title
        );
    }
}

pub fn plan(plan: &Plan) {
    if is_json() {
        emit(&PlanView::from(plan));
        return;
    }
    println!("{}  {}", plan.slug, plan.title);
    println!("  {}  id: {}", plan.status.as_str(), plan.id);
    if !plan.goal.is_empty() {
        println!();
        println!("{}", plan.goal);
    }
}

pub fn plan_list(plans: &[Plan]) {
    if is_json() {
        let views: Vec<PlanView> = plans.iter().map(PlanView::from).collect();
        emit(&views);
        return;
    }
    if plans.is_empty() {
        println!("no plans");
        return;
    }
    for plan in plans {
        println!(
            "{:<10} {:<28} {}",
            plan.status.as_str(),
            plan.slug.as_str(),
            plan.title
        );
    }
}

pub fn entry(entry: &Entry) {
    if is_json() {
        emit(&EntryView::from(entry));
        return;
    }
    let label = entry
        .slug
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_else(|| entry.id.to_string());
    if entry.title.is_empty() {
        println!("{}  {}", entry.kind.as_str(), label);
    } else {
        println!("{}  {}  {}", entry.kind.as_str(), label, entry.title);
    }
    println!(
        "  {}  id: {}",
        entry.created_at.format("%Y-%m-%d %H:%M"),
        entry.id
    );
    for (label, value) in [
        ("branch", &entry.branch),
        ("pr", &entry.pr),
        ("external ref", &entry.external_ref),
    ] {
        if !value.is_empty() {
            println!("  {label}: {value}");
        }
    }
    audit_lines(entry.updated_at, &entry.audit);
    if !entry.body.is_empty() {
        println!();
        println!("{}", entry.body);
    }
}

pub fn entry_list(entries: &[Entry]) {
    if is_json() {
        let views: Vec<EntryView> = entries.iter().map(EntryView::from).collect();
        emit(&views);
        return;
    }
    if entries.is_empty() {
        println!("no entries");
        return;
    }
    for entry in entries {
        let label = entry
            .slug
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| entry.id.to_string());
        let title = if entry.title.is_empty() {
            entry.body.lines().next().unwrap_or_default()
        } else {
            entry.title.as_str()
        };
        println!(
            "{:<10} {:<18} {:<24} {}",
            entry.kind.as_str(),
            label,
            entry.created_at.format("%Y-%m-%d %H:%M"),
            title
        );
    }
}

pub fn knowledge(note: &Knowledge) {
    if is_json() {
        emit(&KnowledgeView::from(note));
        return;
    }
    println!("{}  {}", note.slug, note.title);
    println!("  id: {}", note.id);
    if !note.symptom.is_empty() {
        println!("  symptom: {}", note.symptom);
    }
    for error in &note.errors {
        println!("  error: {error}");
    }
    for (label, value) in [
        ("cause", &note.cause),
        ("fix", &note.fix),
        ("verify", &note.verification),
        ("source", &note.source),
    ] {
        if !value.is_empty() {
            println!("  {label}: {value}");
        }
    }
    if !note.body.is_empty() {
        println!();
        println!("{}", note.body);
    }
}

pub fn knowledge_list(notes: &[Knowledge]) {
    if is_json() {
        let views: Vec<KnowledgeView> = notes.iter().map(KnowledgeView::from).collect();
        emit(&views);
        return;
    }
    if notes.is_empty() {
        println!("no knowledge");
        return;
    }
    for note in notes {
        println!("{:<28} {}", note.slug.as_str(), note.title);
    }
}

pub fn search_hits(hits: &[SearchHit]) {
    if is_json() {
        let views: Vec<SearchHitView> = hits.iter().map(SearchHitView::from).collect();
        emit(&views);
        return;
    }
    if hits.is_empty() {
        println!("no matches");
        return;
    }
    for hit in hits {
        let where_ = hit
            .project_slug
            .as_deref()
            .map(|project| format!("{project}/"))
            .unwrap_or_default();
        let slug = hit.slug.as_deref().unwrap_or("");
        let archived = if hit.archived { "  (archived)" } else { "" };
        println!(
            "{:<10} {}{}  {}{}",
            hit.kind.as_str(),
            where_,
            slug,
            hit.title,
            archived
        );
        if !hit.snippet.is_empty() {
            println!("  {}", hit.snippet);
        }
    }
}

const FINDINGS: usize = 5;

fn outcome_name(handoff: &folio_domain::Entry) -> &'static str {
    handoff
        .outcome()
        .map(folio_domain::HandoffOutcome::as_str)
        .unwrap_or("unknown")
}

fn full_handoff(label: &str, handoff: &folio_domain::Entry) {
    println!(
        "{label} ({}) {}",
        outcome_name(handoff),
        handoff.created_at.format("%Y-%m-%d %H:%M")
    );
    println!("{}", handoff.body);
}

fn compact_handoff(label: &str, handoff: &folio_domain::Entry) {
    println!(
        "{label}: {} · {}",
        outcome_name(handoff),
        handoff.created_at.format("%Y-%m-%d %H:%M")
    );
    println!();
    if !handoff.body.starts_with('#') {
        println!("## State");
    }
    println!("{}", truncate_chars(&handoff.body, 1_800));
}

pub fn resume(resume: &Resume) {
    if is_json() {
        emit(&ResumeView::from(resume));
        return;
    }
    ticket(&resume.ticket);
    println!();
    match &resume.handoff {
        Some(handoff) => {
            let label = if handoff.is_draft() {
                "draft handoff"
            } else {
                "handoff"
            };
            full_handoff(label, handoff);
        }
        None => println!("handoff: none"),
    }
    if let Some(handoff) = &resume.written_handoff {
        println!();
        full_handoff("written handoff", handoff);
    }
    if !resume.decisions.is_empty() {
        println!();
        println!("decisions:");
        for decision in &resume.decisions {
            println!(
                "  {}  {}  {}",
                decision.reference(),
                decision.status.as_str(),
                decision.content.title
            );
        }
    }
    if !resume.interviews.is_empty() {
        println!();
        println!("interviews:");
        for interview in &resume.interviews {
            println!(
                "  {:<34} {} open  {}",
                interview.slug.as_str(),
                interview.open_questions(),
                interview.topic
            );
        }
    }
    if !resume.feedback.is_empty() {
        println!();
        println!("feedback:");
        for item in &resume.feedback {
            println!(
                "  {:<9} {:<20} {}",
                item.status.as_str(),
                item.page,
                first_line_text(&item.content)
            );
        }
    }
    if !resume.open_children.is_empty() {
        println!();
        println!("open children:");
        for child in &resume.open_children {
            println!(
                "  {:<12} {}  {}",
                child.status.as_str(),
                child.slug,
                child.title
            );
        }
    }
    if !resume.plans.is_empty() {
        println!();
        println!("plans:");
        for plan in &resume.plans {
            println!(
                "  {:<10} {}  {}",
                plan.status.as_str(),
                plan.slug,
                plan.title
            );
        }
    }
    if !resume.docs.is_empty() {
        println!();
        println!("docs:");
        for doc in &resume.docs {
            println!(
                "  {}  {}",
                doc.slug
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                doc.title
            );
        }
    }
    if !resume.logs.is_empty() {
        println!();
        println!("logs:");
        for log in &resume.logs {
            println!(
                "  {}  {}",
                log.created_at.format("%Y-%m-%d %H:%M"),
                log.body.lines().next().unwrap_or_default()
            );
        }
    }
}

pub fn workspace_info(info: &WorkspaceInfo) {
    if is_json() {
        emit(&WorkspaceView::from(info));
        return;
    }
    println!("workspace {}", info.name);
    println!("schema {}", info.schema);
}

pub fn workspace_status(status: &WorkspaceStatusView) {
    if is_json() {
        emit(status);
        return;
    }
    println!("workspace {} at {}", status.workspace.name, status.root);
    println!("projects: {}", status.projects.len());
    for project in &status.projects {
        println!(
            "  {:<28} {} tickets  {} plans",
            project.slug, project.tickets, project.plans
        );
    }
    println!("knowledge: {}", status.knowledge);
}

pub fn project_summary(slug: &str, name: &str, tickets: usize, plans: usize) -> ProjectSummaryView {
    ProjectSummaryView {
        slug: slug.to_string(),
        name: name.to_string(),
        tickets,
        plans,
    }
}

pub fn sync_status(status: &SyncStatus) {
    if is_json() {
        emit(&SyncStatusView::from(status));
        return;
    }
    if !status.is_repo {
        println!("not a git repository");
        return;
    }
    println!("branch: {}", status.branch.as_deref().unwrap_or("unborn"));
    println!("dirty: {}", status.dirty);
    println!("ahead: {}  behind: {}", status.ahead, status.behind);
    if !status.conflicts.is_empty() {
        println!("conflicts:");
        for conflict in &status.conflicts {
            println!("  {conflict}");
        }
    }
}

pub fn sync_report(report: &SyncReport) {
    if is_json() {
        emit(&SyncReportView::from(report));
        return;
    }
    println!("{}", report.message);
    if !report.conflicts.is_empty() {
        println!("conflicts:");
        for conflict in &report.conflicts {
            println!("  {conflict}");
        }
    }
}

pub fn workspace_status_view(
    info: &WorkspaceInfo,
    root: &Path,
    projects: Vec<ProjectSummaryView>,
    knowledge: usize,
) -> WorkspaceStatusView {
    WorkspaceStatusView {
        workspace: WorkspaceView::from(info),
        root: root.display().to_string(),
        projects,
        knowledge,
    }
}

pub fn migration(view: &MigrationView) {
    if is_json() {
        emit(view);
        return;
    }
    println!(
        "migrated {} projects, {} tickets, {} plans, {} entries, {} decisions, {} interviews, {} feedback, {} events, {} knowledge",
        view.projects,
        view.tickets,
        view.plans,
        view.entries,
        view.decisions,
        view.interviews,
        view.feedback,
        view.interview_events,
        view.knowledge
    );
    if !view.skipped.is_empty() {
        println!("skipped:");
        for (reason, count) in &view.skipped {
            println!("  {reason}: {count}");
        }
    }
}

pub fn migration_view(snapshot: &folio_adapter_pocketbase::MigrationSnapshot) -> MigrationView {
    MigrationView {
        projects: snapshot.projects.len(),
        tickets: snapshot.tickets.len(),
        plans: snapshot.plans.len(),
        entries: snapshot.entries.len(),
        decisions: snapshot.decisions.len(),
        interviews: snapshot.interviews.len(),
        feedback: snapshot.feedback.len(),
        interview_events: snapshot.interview_events.len(),
        knowledge: snapshot.knowledge.len(),
        skipped: snapshot.skipped.clone(),
    }
}

pub fn selection(selection: Option<&Selection>) {
    if is_json() {
        emit(&serde_json::json!({
            "project": selection.map(|current| &current.project),
            "source": selection.map(|current| &current.source),
        }));
        return;
    }
    match selection {
        Some(current) => eprintln!("current project: {} ({})", current.project, current.source),
        None => eprintln!("no project selected"),
    }
}

pub fn tag_counts(counts: &[TagCount]) {
    if is_json() {
        let views: Vec<TagCountView> = counts.iter().map(TagCountView::from).collect();
        emit(&views);
        return;
    }
    if counts.is_empty() {
        println!("no tags");
        return;
    }
    println!(
        "{:<20} {:>6} {:>8} {:>6} {:>8} {:>5}",
        "tag", "total", "tickets", "plans", "journal", "docs"
    );
    for count in counts {
        println!(
            "{:<20} {:>6} {:>8} {:>6} {:>8} {:>5}",
            count.tag,
            count.total(),
            count.tickets,
            count.plans,
            count.journal,
            count.docs
        );
    }
}

pub fn decision_versions(versions: &[Decision]) {
    if is_json() {
        let views: Vec<DecisionView> = versions.iter().map(DecisionView::from).collect();
        emit(&views);
        return;
    }
    for version in versions {
        println!(
            "v{:<4} {:<12} {}  {}",
            version.version,
            version.status.as_str(),
            version.updated_at.format("%Y-%m-%d %H:%M"),
            version.content.title
        );
    }
}

pub fn decision_export(folder: &Path, files: &[String]) {
    if is_json() {
        emit(&serde_json::json!({ "folder": folder, "files": files }));
        return;
    }
    if files.is_empty() {
        println!("no decisions to export");
        return;
    }
    println!("wrote {} files to {}", files.len(), folder.display());
}

pub fn decision(decision: &Decision) {
    if is_json() {
        emit(&DecisionView::from(decision));
        return;
    }
    println!(
        "{}  {}  [{}]",
        decision.reference(),
        decision.content.title,
        decision.status.as_str()
    );
    println!(
        "  slug: {}  version: {}  id: {}",
        decision.slug, decision.version, decision.id
    );
    if !decision.content.context.is_empty() {
        println!();
        println!("{}", decision.content.context);
    }
    if !decision.content.drivers.is_empty() {
        println!();
        println!("drivers:");
        for driver in &decision.content.drivers {
            println!("  - {driver}");
        }
    }
    if !decision.content.options.is_empty() {
        println!();
        println!("options:");
        for option in &decision.content.options {
            let marker = if option.key == decision.content.chosen {
                "*"
            } else {
                " "
            };
            println!("  {marker} {}  {}", option.key, option.text);
            for pro in &option.pros {
                println!("      + {pro}");
            }
            for con in &option.cons {
                println!("      - {con}");
            }
        }
    }
    if !decision.content.outcome.is_empty() {
        println!();
        println!("outcome: {}", decision.content.outcome);
    }
    if !decision.content.why.is_empty() {
        println!();
        println!("why: {}", decision.content.why);
    }
    if !decision.content.links.is_empty() {
        println!();
        println!("links: {}", decision.content.links.join(", "));
    }
    if let Some(by) = &decision.superseded_by {
        println!("superseded by: {by}");
    }
    if let Some(interview) = &decision.interview_id {
        println!("from interview: {} / {}", interview, decision.question_id);
    }
}

pub fn decision_list(decisions: &[Decision]) {
    if is_json() {
        let views: Vec<DecisionView> = decisions.iter().map(DecisionView::from).collect();
        emit(&views);
        return;
    }
    if decisions.is_empty() {
        println!("no decisions");
        return;
    }
    for decision in decisions {
        println!(
            "{:<9} {:<10} {:<30} {}",
            decision.reference(),
            decision.status.as_str(),
            decision.slug.as_str(),
            decision.content.title
        );
    }
}

pub fn interview(interview: &Interview) {
    if is_json() {
        emit(&InterviewView::from(interview));
        return;
    }
    println!(
        "{}  {}  [{}]",
        interview.slug,
        interview.topic,
        interview.status.as_str()
    );
    println!(
        "  id: {}  open questions: {}",
        interview.id,
        interview.open_questions()
    );
    if !interview.terms.is_empty() {
        println!();
        println!("terms:");
        for term in &interview.terms {
            println!("  {}  {}", term.term, term.definition);
        }
    }
    if interview.questions.is_empty() {
        println!();
        println!("no questions");
        return;
    }
    println!();
    for question in &interview.questions {
        println!(
            "{} [{}] {}",
            question.id,
            question.status.as_str(),
            question.title
        );
        if !question.body.is_empty() {
            println!("  {}", question.body);
        }
        for option in &question.options {
            let marker = if question
                .answer
                .as_ref()
                .and_then(|answer| answer.option.as_deref())
                == Some(option.key.as_str())
            {
                "*"
            } else {
                " "
            };
            println!("  {marker} {}  {}", option.key, option.text);
        }
        if let Some(answer) = &question.answer {
            if let Some(text) = &answer.text {
                println!("  answer: {text}");
            } else if let Some(option) = &answer.option {
                println!("  answer: {option}");
            }
        }
    }
}

pub fn interview_list(interviews: &[Interview]) {
    if is_json() {
        let views: Vec<InterviewView> = interviews.iter().map(InterviewView::from).collect();
        emit(&views);
        return;
    }
    if interviews.is_empty() {
        println!("no interviews");
        return;
    }
    for interview in interviews {
        println!(
            "{:<10} {:<32} {:<3} open  {}",
            interview.status.as_str(),
            interview.slug.as_str(),
            interview.open_questions(),
            interview.topic
        );
    }
}

pub fn feedback(feedback: &Feedback) {
    if is_json() {
        emit(&FeedbackView::from(feedback));
        return;
    }
    println!(
        "[{}] {}  {}  {}",
        feedback.status.as_str(),
        feedback.kind.as_str(),
        feedback.page,
        feedback.id
    );
    if !feedback.host.is_empty() {
        println!("  host: {}", feedback.host);
    }
    if !feedback.anchor.xpath.is_empty() {
        println!("  anchor: {}", feedback.anchor.xpath);
    }
    println!();
    println!("{}: {}", feedback.author, feedback.content);
    for message in &feedback.messages {
        println!();
        println!("{}: {}", message.author, message.content);
    }
    for correction in &feedback.corrections {
        println!();
        println!(
            "correction{} {}: {}",
            if correction.resolved {
                " (resolved)"
            } else {
                ""
            },
            correction.author,
            correction.content
        );
    }
}

pub fn feedback_list(feedback: &[Feedback]) {
    if is_json() {
        let views: Vec<FeedbackView> = feedback.iter().map(FeedbackView::from).collect();
        emit(&views);
        return;
    }
    if feedback.is_empty() {
        println!("no feedback");
        return;
    }
    for item in feedback {
        println!(
            "{:<9} {:<7} {:<20} {:<8} {}",
            item.status.as_str(),
            item.kind.as_str(),
            item.page,
            item.messages.len(),
            item.id
        );
    }
}

fn first_line_text(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_string()
}

pub fn interview_events(events: &[InterviewEvent]) {
    if is_json() {
        let views: Vec<InterviewEventView> = events.iter().map(InterviewEventView::from).collect();
        emit(&views);
        return;
    }
    if events.is_empty() {
        println!("no events");
        return;
    }
    print_interview_events(events);
}

fn print_interview_events(events: &[InterviewEvent]) {
    for event in events {
        println!("{:04}  {}", event.seq, event.at.to_rfc3339());
        for action in &event.actions {
            let question = action.question_id.as_deref().unwrap_or_default();
            let option = action.option.as_deref().unwrap_or_default();
            let text = action.text.as_deref().unwrap_or_default();
            let title = action.title.as_deref().unwrap_or_default();
            match action.action.as_str() {
                "answer" => println!("  answer {question}: {option}{text}"),
                "skip" => println!("  skip {question}"),
                "question" => println!("  question {question}: {title}"),
                "message" => println!("  message {question} from {title}: {text}"),
                other => println!("  {other}"),
            }
        }
    }
}

pub fn pending_interview(pending: &PendingInterview) {
    if is_json() {
        emit(&PendingInterviewView::from(pending));
        return;
    }
    let Some(last) = pending.events.last() else {
        println!("nothing new since handled {}", pending.handled);
        return;
    };
    print_interview_events(&pending.events);
    println!();
    println!(
        "after you act on these, patch {{\"agent\":{{\"handled\":{}}}}}",
        last.seq
    );
}

pub fn finished_interview(finished: &FinishedInterview) {
    if is_json() {
        emit(&FinishedInterviewView::from(finished));
        return;
    }
    println!(
        "finished {}; ticket {} resolved: {}",
        finished.interview.slug, finished.ticket.slug, finished.ticket.resolution
    );
    for decision in &finished.decisions {
        println!(
            "{} {}: {}",
            decision.status.as_str(),
            decision.reference(),
            decision.content.title
        );
    }
}

pub fn session(session: &Session) {
    if is_json() {
        emit(&crate::present::SessionView::from(session));
        return;
    }
    println!(
        "{}  {}  [{}]",
        session.source_session_id,
        session.title,
        session.status.as_str()
    );
    println!(
        "  agent: {}  branch: {}  events: {}",
        session.agent, session.git_branch, session.event_count
    );
    if let Some(ticket) = &session.ticket_id {
        println!("  ticket: {ticket}");
    }
    if !session.cwd.is_empty() {
        println!("  cwd: {}", session.cwd);
    }
}

pub fn session_list(sessions: &[Session]) {
    if is_json() {
        let views: Vec<crate::present::SessionView> = sessions
            .iter()
            .map(crate::present::SessionView::from)
            .collect();
        emit(&views);
        return;
    }
    if sessions.is_empty() {
        println!("no sessions");
        return;
    }
    for session in sessions {
        println!(
            "{:<8} {:<20} {:<6} {}",
            session.status.as_str(),
            session.source_session_id,
            session.event_count,
            session.title
        );
    }
}

pub fn session_detail(record: &Session, events: &[SessionEvent]) {
    if is_json() {
        let view = crate::present::SessionDetailView {
            session: crate::present::SessionView::from(record),
            events: events
                .iter()
                .map(crate::present::SessionEventView::from)
                .collect(),
        };
        emit(&view);
        return;
    }
    session(record);
    println!();
    for event in events {
        let text = event
            .payload
            .chars()
            .take(160)
            .collect::<String>()
            .replace('\n', " ");
        println!(
            "{:04} {:<13} {:<6} {}",
            event.seq,
            event.kind.as_str(),
            event.actor.as_str(),
            text
        );
    }
}

pub fn capture_status(status: &CaptureStatusView) {
    if is_json() {
        emit(status);
        return;
    }
    println!(
        "sessions: {}  events: {}  raw files: {}  raw bytes: {}",
        status.sessions, status.events, status.raw_files, status.raw_bytes
    );
}

fn compact_evidence(resume: &folio_application::Resume) {
    println!("## Evidence");
    match &resume.verify_run {
        Some(run) => println!(
            "- verify: {} passed, {} failed · {} · run {}",
            run.passed,
            run.failed,
            run.at.format("%Y-%m-%d %H:%M"),
            run.id
        ),
        None => println!("- no verify run recorded"),
    }
    let findings: Vec<_> = resume.open_findings().collect();
    for finding in findings.iter().take(FINDINGS) {
        println!(
            "- finding: {} ({}, {})",
            truncate_chars(&finding.title, 120),
            finding.priority.as_str(),
            finding.slug
        );
    }
    if findings.len() > FINDINGS {
        println!("- {} more open findings", findings.len() - FINDINGS);
    }
    match (findings.is_empty(), resume.reviewed) {
        (true, true) => println!("- review: no open findings"),
        (true, false) => println!("- no review findings recorded"),
        (false, _) => {}
    }
}

pub fn resume_compact(resume: &folio_application::Resume) {
    let ticket = &resume.ticket;
    println!("ticket: {} · \"{}\"", ticket.slug, ticket.title);
    println!("project: {}", ticket.project_id);
    print!(
        "status: {} · {}",
        ticket.status.as_str(),
        ticket.priority.as_str()
    );
    if let Some(size) = ticket.size {
        print!(" · size {}", size.points());
    }
    if !ticket.tags.is_empty() {
        print!(" · {}", ticket.tags.join(","));
    }
    println!();
    if !ticket.note.is_empty() {
        println!("note: {}", truncate_chars(&ticket.note, 300));
    }
    println!(
        "progress: {} open children · {} plans · {} docs",
        resume.open_children.len(),
        resume.plans.len(),
        resume.docs.len()
    );
    match &resume.handoff {
        Some(handoff) => {
            let label = if handoff.is_draft() {
                "draft handoff"
            } else {
                "handoff"
            };
            compact_handoff(label, handoff);
        }
        None => println!("handoff: none"),
    }
    if let Some(handoff) = &resume.written_handoff {
        println!();
        compact_handoff("written handoff", handoff);
    }
    if resume.open_work().next().is_some() {
        println!();
        println!("## Open children");
        for child in resume.open_work().take(5) {
            println!(
                "- {} — {}, {}",
                child.slug,
                child.status.as_str(),
                child.priority.as_str()
            );
        }
    }
    if !resume.decisions.is_empty() {
        println!();
        println!("## Decisions");
        for decision in resume.decisions.iter().take(3) {
            println!("- {} — {}", decision.reference(), decision.content.title);
        }
    }
    if !resume.interviews.is_empty() {
        println!();
        println!("## Interviews");
        for interview in resume.interviews.iter().take(3) {
            println!("- {} — {} open", interview.slug, interview.open_questions());
        }
    }
    if !resume.feedback.is_empty() {
        println!();
        println!("## Feedback");
        for item in resume.feedback.iter().take(3) {
            println!("- {} — {}", item.page, truncate_chars(&item.content, 120));
        }
    }
    println!();
    compact_evidence(resume);
    if !resume.docs.is_empty() {
        println!();
        println!("## Pointers");
        for doc in resume.docs.iter().take(3) {
            println!(
                "- doc: {} ({})",
                doc.title,
                doc.slug
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            );
        }
    }
    if !resume.logs.is_empty() {
        println!();
        println!("## Recent logs");
        for log in resume.logs.iter().take(3) {
            println!(
                "- {} — {}",
                log.created_at.format("%Y-%m-%d %H:%M"),
                truncate_chars(log.body.lines().next().unwrap_or_default(), 120)
            );
        }
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        out.push('…');
    }
    out
}

pub fn stats(view: &crate::present::StatsView) {
    if is_json() {
        emit(view);
        return;
    }
    println!(
        "projects: {}  tickets: {}  sessions: {}  events: {}",
        view.projects, view.tickets, view.sessions, view.events
    );
    println!(
        "logs: {}  handoffs: {}  docs: {}  journals: {}",
        view.logs, view.handoffs, view.docs, view.journals
    );
    println!(
        "decisions: {}  interviews: {}  feedback: {}  knowledge: {}",
        view.decisions, view.interviews, view.feedback, view.knowledge
    );
}

pub fn doctor(view: &DoctorView) {
    if is_json() {
        emit(view);
        return;
    }
    println!("workspace: {} at {}", view.workspace, view.root);
    println!("projects: {}", view.projects);
    if view.git_repo {
        println!(
            "git: {}  dirty: {}  ahead: {}  behind: {}",
            view.git_branch.as_deref().unwrap_or("unborn"),
            view.git_dirty,
            view.git_ahead,
            view.git_behind
        );
    } else {
        println!("git: not a repository");
    }
    println!(
        "agent blocks: CLAUDE.md {}  AGENTS.md {}",
        if view.claude_block { "yes" } else { "no" },
        if view.codex_block { "yes" } else { "no" }
    );
    println!(
        "capture: {} sessions  {} raw files  {} bytes",
        view.sessions, view.raw_files, view.raw_bytes
    );
}

pub fn ticket_events(events: &[TicketEvent]) {
    if is_json() {
        let views: Vec<crate::present::TicketEventView> = events
            .iter()
            .map(crate::present::TicketEventView::from)
            .collect();
        emit(&views);
        return;
    }
    if events.is_empty() {
        println!("no ticket events");
        return;
    }
    for event in events {
        print!(
            "{}  {:<10} {}",
            event.at.format("%Y-%m-%d %H:%M"),
            event.kind.as_str(),
            event.actor
        );
        if !event.from.is_empty() || !event.to.is_empty() {
            print!("  {} → {}", event.from, event.to);
        }
        if let Some(fields) = event.meta.get("fields") {
            print!("  {fields}");
        }
        println!();
    }
}

pub fn claim(claim: &Claim) {
    if is_json() {
        emit(&ClaimView::from(claim));
        return;
    }
    println!(
        "claimed {} by {} until {}",
        claim.ticket_id,
        claim.actor,
        claim.until.to_rfc3339()
    );
}

pub fn claims(claims: &[Claim]) {
    if is_json() {
        let views: Vec<ClaimView> = claims.iter().map(ClaimView::from).collect();
        emit(&views);
        return;
    }
    if claims.is_empty() {
        println!("no live claims");
        return;
    }
    for claim in claims {
        println!(
            "{:<26} {:<16} until {}",
            claim.ticket_id,
            claim.actor,
            claim.until.format("%Y-%m-%d %H:%M")
        );
    }
}
