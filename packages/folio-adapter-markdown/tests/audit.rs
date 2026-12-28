use std::collections::BTreeMap;
use std::fmt::Debug;

use chrono::{DateTime, TimeZone, Utc};
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::{
    DecisionStore, EntryStore, FeedbackStore, InterviewStore, KnowledgeStore, PlanStore,
    ProjectStore, SessionStore, TicketStore, WorkspaceStore,
};
use folio_domain::audit::Audited;
use folio_domain::{
    Decision, DecisionContent, DecisionOption, Entry, EntryKind, Feedback, FeedbackAnchor,
    FeedbackKind, Id, Interview, Knowledge, Plan, PlanStatus, Priority, Project, Session,
    SessionStatus, Slug, Status, Ticket,
};

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 4, hour, 0, 0).unwrap()
}

fn stamp<T: Audited>(mut record: T) -> T {
    record.touched_by("ann@example.com", at(1));
    record.archive("ann@example.com", at(2)).unwrap();
    record.delete("bob@example.com", at(3)).unwrap();
    record
}

fn assert_same_audit<T: Audited + Debug>(stored: &T, loaded: &T) {
    assert_eq!(loaded.audit(), stored.audit());
    assert_eq!(loaded.audit().archived_by, "ann@example.com");
    assert_eq!(loaded.audit().archived_at, Some(at(2)));
    assert_eq!(loaded.audit().deleted_by, "bob@example.com");
    assert_eq!(loaded.audit().deleted_at, Some(at(3)));
    assert_eq!(loaded.audit().updated_by, "bob@example.com");
}

struct Workspace {
    directory: tempfile::TempDir,
    store: MarkdownStore,
    project: Project,
}

fn workspace() -> Workspace {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        at(0),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    Workspace {
        directory,
        store,
        project,
    }
}

fn ticket(project: &Project) -> Ticket {
    Ticket::create(
        Id::new("t1"),
        project.id.clone(),
        Slug::parse("oauth-callback").unwrap(),
        "OAuth callback",
        "Body",
        Priority::High,
        None,
        None,
        None,
        Vec::new(),
        "",
        at(0),
    )
    .unwrap()
}

#[test]
fn a_project_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let stored = stamp(project);
    ProjectStore::put(&store, &stored).unwrap();
    let loaded = ProjectStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn a_ticket_keeps_its_audit_and_lifecycle_times() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let mut stored = ticket(&project);
    stored.set_status(Status::InProgress, at(1)).unwrap();
    stored.set_status(Status::Done, at(2)).unwrap();
    let stored = stamp(stored);
    TicketStore::put(&store, &stored).unwrap();
    let loaded = TicketStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
    assert_eq!(loaded.started_at, Some(at(1)));
    assert_eq!(loaded.closed_at, Some(at(2)));
}

#[test]
fn a_plan_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let plan = Plan::create(
        Id::new("pl1"),
        project.id.clone(),
        None,
        Slug::parse("rollout").unwrap(),
        "Rollout",
        "",
        PlanStatus::Draft,
        Vec::new(),
        at(0),
    )
    .unwrap();
    let stored = stamp(plan);
    PlanStore::put(&store, &stored).unwrap();
    let loaded = PlanStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn an_entry_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let entry = Entry::create(
        Id::new("e1"),
        project.id.clone(),
        None,
        None,
        EntryKind::Journal,
        Some(Slug::parse("standup").unwrap()),
        "Standup",
        "Body",
        Vec::new(),
        BTreeMap::new(),
        at(0),
    )
    .unwrap();
    let stored = stamp(entry);
    EntryStore::put(&store, &stored).unwrap();
    let loaded = EntryStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn a_knowledge_note_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        ..
    } = workspace();
    let note = Knowledge::create(
        Id::new("k1"),
        Slug::parse("provider-quirks").unwrap(),
        "Provider quirks",
        "Body",
        Vec::new(),
        BTreeMap::new(),
        at(0),
    )
    .unwrap();
    let stored = stamp(note);
    KnowledgeStore::put(&store, &stored).unwrap();
    let loaded = KnowledgeStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn a_decision_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let content = DecisionContent::create(
        "Use Markdown",
        "Context",
        Vec::new(),
        vec![DecisionOption::create("md", "Markdown", Vec::new(), Vec::new()).unwrap()],
        "md",
        "Portable",
        "Why",
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let decision = Decision::create(
        Id::new("d1"),
        project.id.clone(),
        1,
        Slug::from_title("Use Markdown").unwrap(),
        content,
        None,
        None,
        "storage",
        None,
        "thom@example.com",
        at(0),
    )
    .unwrap();
    let stored = stamp(decision);
    DecisionStore::put(&store, &stored).unwrap();
    let loaded = DecisionStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn an_interview_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let interview = Interview::create(
        Id::new("i1"),
        project.id.clone(),
        Slug::from_title("Storage approach").unwrap(),
        "Storage approach",
        None,
        "thom@example.com",
        at(0),
    )
    .unwrap();
    let stored = stamp(interview);
    InterviewStore::put(&store, &stored).unwrap();
    let loaded = InterviewStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn feedback_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let feedback = Feedback::create(
        Id::new("f1"),
        project.id.clone(),
        None,
        FeedbackKind::Doc,
        "/",
        "localhost",
        "seed-d1",
        FeedbackAnchor {
            xpath: "/html/body".to_string(),
            x: 0.1,
            y: 0.1,
        },
        "thom@example.com",
        "Shorten this.",
        at(0),
    )
    .unwrap();
    let stored = stamp(feedback);
    FeedbackStore::put(&store, &stored).unwrap();
    let loaded = FeedbackStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn a_session_keeps_its_audit() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let session = Session::create(
        Id::new("s1"),
        project.id.clone(),
        "claude-code",
        "abc-123",
        "Callback work",
        "/tmp/acme",
        "feat/x",
        "",
        "claude-sonnet",
        at(0),
        SessionStatus::Ended,
        BTreeMap::new(),
    )
    .unwrap();
    let stored = stamp(session);
    SessionStore::put(&store, &stored).unwrap();
    let loaded = SessionStore::get(&store, &stored.id).unwrap();
    assert_same_audit(&stored, &loaded);
}

#[test]
fn an_untouched_record_writes_no_audit_keys() {
    let Workspace {
        directory,
        store,
        project,
    } = workspace();
    TicketStore::put(&store, &ticket(&project)).unwrap();
    let file = std::fs::read_to_string(
        directory
            .path()
            .join("projects/acme-web/tickets/oauth-callback.md"),
    )
    .unwrap();
    for key in [
        "updated_by",
        "archived_at",
        "archived_by",
        "deleted_at",
        "deleted_by",
        "started_at",
        "closed_at",
    ] {
        assert!(!file.contains(key), "{key} was written");
    }
}

#[test]
fn an_old_archive_with_no_time_still_reads_as_archived() {
    let Workspace {
        directory: _directory,
        store,
        project,
    } = workspace();
    let mut stored = project;
    stored.audit.archived = true;
    ProjectStore::put(&store, &stored).unwrap();
    let loaded = ProjectStore::get(&store, &stored.id).unwrap();
    assert!(loaded.audit.archived);
    assert_eq!(loaded.audit.archived_at, None);
}
