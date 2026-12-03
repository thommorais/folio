use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::{
    EntryStore, KnowledgeStore, ProjectStore, TicketStore, WorkspaceStore,
};
use folio_domain::{Entry, EntryKind, HandoffOutcome, Id, Knowledge, Project, Slug, Ticket};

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

    let ticket = Ticket::create(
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
    TicketStore::put(&store, &ticket).unwrap();
    let loaded = TicketStore::by_slug(&store, &project.id, &ticket.slug)
        .unwrap()
        .unwrap();
    assert_eq!(loaded.title, "OAuth callback");
    assert_eq!(loaded.body, "Body");
    assert_eq!(loaded.note, "state");

    let doc = Entry::create(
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

    let knowledge = Knowledge::create(
        Id::new("k1"),
        Slug::parse("provider-quirks").unwrap(),
        "Provider quirks",
        "Some providers replay",
        vec!["oauth".to_string()],
        BTreeMap::new(),
        now(),
    )
    .unwrap();
    KnowledgeStore::put(&store, &knowledge).unwrap();
    let loaded_knowledge = KnowledgeStore::by_slug(&store, &knowledge.slug)
        .unwrap()
        .unwrap();
    assert_eq!(loaded_knowledge.title, "Provider quirks");

    let entries = EntryStore::list(&store, &project.id).unwrap();
    assert_eq!(entries.len(), 2);
}
