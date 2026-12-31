use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::{
    ClaimStore, DecisionStore, EntryStore, FeedbackStore, InterviewEventStore, InterviewStore,
    KnowledgeStore, ProjectStore, SessionEventStore, SessionStore, TicketEventStore, TicketStore,
    WorkspaceStore,
};
use folio_domain::{
    Claim, Decision, DecisionContent, DecisionOption, DecisionStatus, Entry, EntryKind, Feedback,
    FeedbackAnchor, FeedbackKind, FeedbackStatus, HandoffOutcome, Id, Interview, InterviewAction,
    InterviewAnswer, InterviewEvent, InterviewOption, InterviewStatus, Knowledge, Project,
    QuestionStatus, Session, SessionActor, SessionEvent, SessionEventKind, SessionStatus, Slug,
    Ticket, TicketEvent, TicketEventKind, Wayfinder,
};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap()
}

#[test]
fn roundtrips_records_to_markdown() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    let info = store.init("test").unwrap();
    assert_eq!(info.name, "test");
    assert!(directory.path().join("folio.toml").exists());

    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    assert!(
        directory
            .path()
            .join("projects/acme-web/project.md")
            .exists()
    );

    let mut ticket = Ticket::create(
        Id::new("t1"),
        project.id.clone(),
        Slug::parse("oauth-callback").unwrap(),
        "OAuth callback",
        "Body",
        folio_domain::Priority::High,
        Some(folio_domain::Size::Three),
        None,
        None,
        vec!["bug".to_string()],
        "state",
        now(),
    )
    .unwrap();
    ticket.assignee = "ana@example.com".to_string();
    ticket.external_ref = "X-1".to_string();
    ticket.wayfinder = Some(Wayfinder::Map);
    ticket.position = 4;
    ticket.related_to = vec![Id::new("t2")];
    ticket.created_by = "thom@example.com".to_string();
    ticket.due_date = Some(now());
    TicketStore::put(&store, &ticket).unwrap();
    let event = TicketEvent::create(
        Id::new("te1"),
        project.id.clone(),
        ticket.id.clone(),
        TicketEventKind::Created,
        "",
        ticket.slug.as_str(),
        "tester",
        "cli",
        "",
        now(),
        BTreeMap::new(),
    );
    TicketEventStore::append(&store, &event).unwrap();
    let events = TicketEventStore::list(&store, &project.id, &ticket.id).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, TicketEventKind::Created);

    let loaded = TicketStore::by_slug(&store, &project.id, &ticket.slug)
        .unwrap()
        .unwrap();
    assert_eq!(loaded.title, "OAuth callback");
    assert_eq!(loaded.body, "Body");
    assert_eq!(loaded.note, "state");
    assert_eq!(loaded.assignee, "ana@example.com");
    assert_eq!(loaded.external_ref, "X-1");
    assert_eq!(loaded.wayfinder, Some(Wayfinder::Map));
    assert_eq!(loaded.position, 4);
    assert_eq!(loaded.related_to[0].as_str(), "t2");
    assert_eq!(loaded.created_by, "thom@example.com");
    assert_eq!(loaded.due_date, Some(now()));

    let mut doc = Entry::create(
        Id::new("e1"),
        project.id.clone(),
        Some(ticket.id.clone()),
        None,
        EntryKind::Doc,
        Some(Slug::parse("quirks").unwrap()),
        "Quirks",
        "Providers replay",
        Vec::new(),
        BTreeMap::new(),
        now(),
    )
    .unwrap();
    doc.branch = "feat/x".to_string();
    doc.pr = "https://example.com/pr/1".to_string();
    doc.external_ref = "X-1".to_string();
    doc.created_by = "thom@example.com".to_string();
    EntryStore::put(&store, &doc).unwrap();
    let loaded_doc = EntryStore::by_slug(
        &store,
        &project.id,
        EntryKind::Doc,
        &doc.slug.clone().unwrap(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(loaded_doc.body, "Providers replay");
    assert_eq!(loaded_doc.branch, "feat/x");
    assert_eq!(loaded_doc.pr, "https://example.com/pr/1");
    assert_eq!(loaded_doc.created_by, "thom@example.com");

    let mut meta = BTreeMap::new();
    meta.insert(
        "outcome".to_string(),
        HandoffOutcome::Succeeded.as_str().to_string(),
    );
    let handoff = Entry::create(
        Id::new("e2"),
        project.id.clone(),
        Some(ticket.id.clone()),
        None,
        EntryKind::Handoff,
        None,
        "",
        "Next",
        Vec::new(),
        meta,
        now(),
    )
    .unwrap();
    EntryStore::put(&store, &handoff).unwrap();
    let loaded_handoff = EntryStore::get(&store, &handoff.id).unwrap();
    assert_eq!(loaded_handoff.outcome(), Some(HandoffOutcome::Succeeded));

    let mut knowledge = Knowledge::create(
        Id::new("k1"),
        Slug::parse("provider-quirks").unwrap(),
        "Provider quirks",
        "Some providers replay",
        vec!["oauth".to_string()],
        BTreeMap::new(),
        now(),
    )
    .unwrap();
    knowledge.symptom = "Replay".to_string();
    knowledge.errors = vec!["error one".to_string()];
    knowledge.fix = "Store state".to_string();
    knowledge.created_by = "thom@example.com".to_string();
    KnowledgeStore::put(&store, &knowledge).unwrap();
    let loaded_knowledge = KnowledgeStore::by_slug(&store, &knowledge.slug)
        .unwrap()
        .unwrap();
    assert_eq!(loaded_knowledge.title, "Provider quirks");
    assert_eq!(loaded_knowledge.symptom, "Replay");
    assert_eq!(loaded_knowledge.errors, vec!["error one"]);
    assert_eq!(loaded_knowledge.fix, "Store state");
    assert_eq!(loaded_knowledge.created_by, "thom@example.com");

    let entries = EntryStore::list(&store, &project.id).unwrap();
    assert_eq!(entries.len(), 2);
}

#[test]
fn roundtrips_decisions_to_markdown() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let content = DecisionContent::create(
        "Use Markdown",
        "State must survive a database",
        vec!["Git".to_string()],
        vec![
            DecisionOption::create("md", "Markdown", vec!["diffable".to_string()], vec![]).unwrap(),
            DecisionOption::create("db", "Database", vec![], vec!["opaque".to_string()]).unwrap(),
        ],
        "md",
        "Files stay portable",
        "A file is the smallest sync unit",
        vec!["reviewable".to_string()],
        vec!["no query engine".to_string()],
        vec!["https://example.com/adr".to_string()],
    )
    .unwrap();
    let mut decision = Decision::create(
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
        now(),
    )
    .unwrap();
    DecisionStore::put(&store, &decision).unwrap();
    let loaded = DecisionStore::by_number(&store, &project.id, 1)
        .unwrap()
        .unwrap();
    assert_eq!(loaded.reference(), "ADR-0001");
    assert_eq!(loaded.content.title, "Use Markdown");
    assert_eq!(loaded.content.options[0].key, "md");
    assert_eq!(loaded.content.chosen, "md");
    assert_eq!(loaded.content.links, vec!["https://example.com/adr"]);

    decision.accept(now()).unwrap();
    DecisionStore::put(&store, &decision).unwrap();
    let accepted = DecisionStore::get(&store, &decision.id).unwrap();
    assert_eq!(accepted.status, DecisionStatus::Accepted);
    assert_eq!(DecisionStore::list(&store, &project.id).unwrap().len(), 1);
}

#[test]
fn roundtrips_interviews_to_markdown() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let mut interview = Interview::create(
        Id::new("i1"),
        project.id.clone(),
        Slug::from_title("Storage approach").unwrap(),
        "Storage approach",
        None,
        "thom@example.com",
        now(),
    )
    .unwrap();
    interview
        .add_question(
            "Where does state live?",
            "Pick a source of truth.",
            vec![
                InterviewOption::create("md", "Markdown").unwrap(),
                InterviewOption::create("db", "Database").unwrap(),
            ],
            Vec::new(),
            None,
            now(),
        )
        .unwrap();
    interview
        .answer("q1", InterviewAnswer::option("md"), now())
        .unwrap();
    interview.handled = 3;
    interview.questions[0].durable = true;
    InterviewStore::put(&store, &interview).unwrap();
    let loaded = InterviewStore::by_slug(&store, &project.id, &interview.slug)
        .unwrap()
        .unwrap();
    assert_eq!(loaded.handled, 3);
    assert!(loaded.questions[0].durable);
    assert_eq!(loaded.topic, "Storage approach");
    assert_eq!(loaded.questions.len(), 1);
    assert_eq!(loaded.questions[0].status, QuestionStatus::Answered);
    assert_eq!(
        loaded.questions[0]
            .answer
            .as_ref()
            .unwrap()
            .option
            .as_deref(),
        Some("md")
    );

    let mut loaded = loaded;
    loaded.complete(now()).unwrap();
    InterviewStore::put(&store, &loaded).unwrap();
    assert_eq!(
        InterviewStore::get(&store, &loaded.id).unwrap().status,
        InterviewStatus::Completed
    );
    assert_eq!(InterviewStore::list(&store, &project.id).unwrap().len(), 1);
}

#[test]
fn roundtrips_feedback_to_markdown() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let mut feedback = Feedback::create(
        Id::new("f1"),
        project.id.clone(),
        None,
        FeedbackKind::Doc,
        "/",
        "localhost",
        "seed-d1",
        FeedbackAnchor {
            xpath: "/html/body/main/p[1]".to_string(),
            x: 0.1,
            y: 0.1,
        },
        "thom@example.com",
        "Shorten this paragraph.",
        now(),
    )
    .unwrap();
    feedback
        .add_message("m1", "reviewer@example.com", "Agreed.", now())
        .unwrap();
    feedback
        .add_correction("c1", "reviewer@example.com", "Shorter intro.", now())
        .unwrap();
    FeedbackStore::put(&store, &feedback).unwrap();
    let loaded = FeedbackStore::get(&store, &feedback.id).unwrap();
    assert_eq!(loaded.kind, FeedbackKind::Doc);
    assert_eq!(loaded.anchor.xpath, "/html/body/main/p[1]");
    assert_eq!(loaded.messages[0].content, "Agreed.");
    assert_eq!(loaded.corrections[0].content, "Shorter intro.");
    assert_eq!(loaded.status, FeedbackStatus::Open);

    let mut loaded = loaded;
    loaded.resolve(now()).unwrap();
    FeedbackStore::put(&store, &loaded).unwrap();
    assert_eq!(
        FeedbackStore::get(&store, &loaded.id).unwrap().status,
        FeedbackStatus::Resolved
    );
    assert_eq!(FeedbackStore::list(&store, &project.id).unwrap().len(), 1);
}

#[test]
fn roundtrips_interview_events_to_markdown() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let event = InterviewEvent::create(
        Id::new("e1"),
        project.id.clone(),
        Id::new("i1"),
        1,
        now(),
        vec![InterviewAction::answer(
            "q1",
            "option",
            Some("md".to_string()),
            None,
        )],
    )
    .unwrap();
    InterviewEventStore::put(&store, &event).unwrap();
    let loaded = InterviewEventStore::list(&store, &project.id, &Id::new("i1")).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].seq, 1);
    assert_eq!(loaded[0].actions[0].action, "answer");
    assert_eq!(loaded[0].actions[0].option.as_deref(), Some("md"));
}

#[test]
fn roundtrips_sessions_and_events() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let mut session = Session::create(
        Id::new("s1"),
        project.id.clone(),
        "claude-code",
        "abc-123",
        "Callback work",
        "/tmp/acme",
        "feat/x",
        "",
        "claude-sonnet",
        now(),
        SessionStatus::Ended,
        BTreeMap::new(),
    )
    .unwrap();
    let events = vec![
        SessionEvent::create(
            1,
            SessionEventKind::SessionStart,
            SessionActor::System,
            now(),
            "{\"agent\":\"claude-code\"}",
            "start",
            0,
            None,
            false,
            "derived",
            "hash",
        )
        .unwrap(),
        SessionEvent::create(
            2,
            SessionEventKind::Message,
            SessionActor::User,
            now(),
            "{\"role\":\"user\",\"text\":\"hi\"}",
            "u1#0",
            0,
            None,
            false,
            "user",
            "hash",
        )
        .unwrap(),
    ];
    session.set_event_count(events.len(), now());
    SessionStore::put(&store, &session).unwrap();
    SessionEventStore::replace(&store, &session, &events).unwrap();
    let loaded = SessionStore::by_source(&store, &project.id, "claude-code", "abc-123")
        .unwrap()
        .unwrap();
    assert_eq!(loaded.title, "Callback work");
    assert_eq!(loaded.event_count, 2);
    let loaded_events = SessionEventStore::list(&store, &loaded).unwrap();
    assert_eq!(loaded_events.len(), 2);
    assert_eq!(loaded_events[1].kind, SessionEventKind::Message);

    SessionEventStore::append(&store, &loaded, &events[..1]).unwrap();
    assert_eq!(SessionEventStore::list(&store, &loaded).unwrap().len(), 3);
    assert_eq!(SessionStore::list(&store, &project.id).unwrap().len(), 1);
}

#[test]
fn roundtrips_claims() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let claim = Claim::create(
        project.id.clone(),
        Id::new("t1"),
        "ana",
        "session-a",
        now() + chrono::Duration::minutes(30),
        now(),
    )
    .unwrap();
    ClaimStore::put(&store, &claim).unwrap();
    assert_eq!(
        ClaimStore::get(&store, &Id::new("t1"))
            .unwrap()
            .unwrap()
            .actor,
        "ana"
    );
    assert_eq!(ClaimStore::list(&store, &project.id).unwrap().len(), 1);
    assert!(directory.path().join(".folio/claims.json").exists());
    ClaimStore::remove(&store, &Id::new("t1")).unwrap();
    assert!(ClaimStore::get(&store, &Id::new("t1")).unwrap().is_none());
}

#[test]
fn a_session_stored_under_a_bare_name_is_updated_in_place() {
    let directory = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(directory.path());
    store.init("test").unwrap();
    let project = Project::create(
        Id::new("p1"),
        Slug::parse("acme-web").unwrap(),
        "Acme Web",
        "Client",
        now(),
    )
    .unwrap();
    ProjectStore::put(&store, &project).unwrap();
    let mut session = Session::create(
        Id::new("s1"),
        project.id.clone(),
        "codex",
        "abc",
        "Old",
        "/tmp/acme",
        "",
        "",
        "",
        now(),
        SessionStatus::Ended,
        BTreeMap::new(),
    )
    .unwrap();
    SessionStore::put(&store, &session).unwrap();
    let sessions = directory.path().join("projects/acme-web/sessions");
    std::fs::rename(sessions.join("codex.abc.md"), sessions.join("abc.md")).unwrap();

    session.title = "New".to_string();
    SessionStore::put(&store, &session).unwrap();

    assert!(!sessions.join("codex.abc.md").exists());
    let found = SessionStore::by_source(&store, &project.id, "codex", "abc")
        .unwrap()
        .unwrap();
    assert_eq!(found.title, "New");
}
