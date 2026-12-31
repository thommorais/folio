use folio_application::Folio;
use folio_application::input::{DecisionFilter, EntryUpdate, FeedbackFilter, SearchQuery};
use folio_domain::{
    Decision, DecisionStatus, DomainResult, Entry, EntryFilter, EntryKind, Feedback,
    FeedbackStatus, Knowledge, Plan, SearchHit, SearchKind, TicketEvent,
};

pub fn list_plans(folio: &Folio, project: &str) -> DomainResult<Vec<Plan>> {
    folio.list_plans(project, &Default::default())
}

pub fn show_plan(folio: &Folio, project: &str, plan: &str) -> DomainResult<Plan> {
    folio.get_plan(project, plan)
}

pub fn list_entries(
    folio: &Folio,
    project_ref: &str,
    ticket: Option<&str>,
    plan: Option<&str>,
    kind: Option<&str>,
) -> DomainResult<Vec<Entry>> {
    let entry_kind = kind.map(EntryKind::parse).transpose()?;
    let project = folio.project_ref(project_ref)?;
    let ticket_id = match ticket {
        Some(reference) => Some(folio.ticket_ref(&project, reference)?.id),
        None => None,
    };
    let plan_id = match plan {
        Some(reference) => Some(folio.plan_ref(&project, reference)?.id),
        None => None,
    };
    folio.list_entries(
        project_ref,
        &EntryFilter {
            kind: entry_kind,
            ticket_id,
            plan_id,
            ..EntryFilter::default()
        },
    )
}

pub fn show_entry(folio: &Folio, project: &str, reference: &str) -> DomainResult<Entry> {
    folio.get_entry(project, reference)
}

pub fn save_entry(
    folio: &Folio,
    project: &str,
    reference: &str,
    body: String,
) -> DomainResult<Entry> {
    let current = folio.get_entry(project, reference)?;
    folio.update_entry(
        project,
        current.kind,
        current.id.as_str(),
        EntryUpdate {
            body: Some(body),
            ..EntryUpdate::default()
        },
    )
}

pub fn ticket_events(folio: &Folio, project: &str, ticket: &str) -> DomainResult<Vec<TicketEvent>> {
    folio.ticket_events(project, ticket)
}

pub fn list_decisions(
    folio: &Folio,
    project: &str,
    status: Option<&str>,
) -> DomainResult<Vec<Decision>> {
    let status = status.map(DecisionStatus::parse).transpose()?;
    folio.list_decisions(project, &DecisionFilter { status, ..DecisionFilter::default() })
}

pub fn resolve_ticket(
    folio: &Folio,
    project: &str,
    ticket: &str,
    answer: &str,
    detail: Option<&str>,
) -> DomainResult<folio_domain::Ticket> {
    folio.resolve_ticket(project, ticket, answer, detail)
}

pub fn show_decision(folio: &Folio, project: &str, number: u32) -> DomainResult<Decision> {
    folio.get_decision(project, number)
}

pub fn decision_versions(
    folio: &Folio,
    project: &str,
    number: u32,
) -> DomainResult<Vec<Decision>> {
    folio.decision_versions(project, number)
}

pub fn list_knowledge(folio: &Folio) -> DomainResult<Vec<Knowledge>> {
    folio.list_knowledge(&Default::default())
}

pub fn show_knowledge(folio: &Folio, reference: &str) -> DomainResult<Knowledge> {
    folio.get_knowledge(reference)
}

pub fn search(
    folio: &Folio,
    text: &str,
    project: Option<&str>,
    kind: Option<&str>,
) -> DomainResult<Vec<SearchHit>> {
    folio.search(&SearchQuery {
        text: text.to_string(),
        project: project.map(ToString::to_string),
        kind: kind.map(SearchKind::parse).transpose()?,
    })
}

pub fn list_feedback(
    folio: &Folio,
    project: &str,
    status: Option<&str>,
) -> DomainResult<Vec<Feedback>> {
    let status = status.map(FeedbackStatus::parse).transpose()?;
    folio.list_feedback(project, &FeedbackFilter { status, ..Default::default() })
}

pub fn show_feedback(folio: &Folio, project: &str, feedback: &str) -> DomainResult<Feedback> {
    folio.get_feedback(project, feedback)
}

#[cfg(test)]
mod tests {
    use folio_application::input::{NewEntry, NewKnowledge, NewPlan};
    use folio_domain::{DomainError, PlanStatus};

    use super::{
        decision_versions, list_decisions, list_entries, list_feedback, list_knowledge, list_plans,
        resolve_ticket, save_entry,
        search, show_decision, show_entry, show_knowledge, ticket_events,
    };
    use crate::state;

    struct Workspace {
        _folder: tempfile::TempDir,
        folio: folio_application::Folio,
    }

    fn workspace() -> Workspace {
        let folder = tempfile::tempdir().unwrap();
        let folio = state::build(folder.path().to_path_buf());
        folio.init_workspace("test").unwrap();
        folio.create_project("acme", "").unwrap();
        Workspace {
            _folder: folder,
            folio,
        }
    }

    fn draft(kind: folio_domain::EntryKind, title: &str, body: &str) -> NewEntry {
        NewEntry {
            origin: Default::default(),
            project: "acme".to_string(),
            kind,
            ticket: None,
            plan: None,
            title: Some(title.to_string()),
            slug: None,
            body: body.to_string(),
            tags: Vec::new(),
            outcome: None,
            meta: Default::default(),
        }
    }

    #[test]
    fn lists_plans_of_a_project() {
        let workspace = workspace();
        workspace
            .folio
            .create_plan(
                "acme",
                NewPlan {
                    title: "Ship the tree".to_string(),
                    goal: "Read the tree".to_string(),
                    ticket: None,
                    status: PlanStatus::Active,
                    tags: Vec::new(),
                },
            )
            .unwrap();

        let plans = list_plans(&workspace.folio, "acme").unwrap();

        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].title, "Ship the tree");
        assert_eq!(plans[0].status, PlanStatus::Active);
    }

    #[test]
    fn filters_entries_by_kind() {
        let workspace = workspace();
        workspace
            .folio
            .write_entry(draft(folio_domain::EntryKind::Doc, "Architecture", "Body"))
            .unwrap();
        workspace
            .folio
            .write_entry(draft(folio_domain::EntryKind::Journal, "Week 12", "Notes"))
            .unwrap();

        let docs = list_entries(&workspace.folio, "acme", None, None, Some("doc")).unwrap();
        let journal = list_entries(&workspace.folio, "acme", None, None, Some("journal")).unwrap();

        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].title, "Architecture");
        assert_eq!(journal.len(), 1);
        assert_eq!(journal[0].title, "Week 12");
    }

    #[test]
    fn refuses_an_unknown_entry_kind() {
        let workspace = workspace();

        let result = list_entries(&workspace.folio, "acme", None, None, Some("todo"));

        assert!(matches!(result, Err(DomainError::Invalid { .. })));
    }

    #[test]
    fn opens_an_entry_by_slug_or_id() {
        let workspace = workspace();
        let entry = workspace
            .folio
            .write_entry(draft(folio_domain::EntryKind::Doc, "Architecture", "Body"))
            .unwrap();

        let by_slug = show_entry(&workspace.folio, "acme", "architecture").unwrap();
        let by_id = show_entry(&workspace.folio, "acme", entry.id.as_str()).unwrap();

        assert_eq!(by_slug.id, entry.id);
        assert_eq!(by_id.title, "Architecture");
    }

    #[test]
    fn resolves_a_decision_ticket_with_an_answer() {
        let workspace = workspace();
        let ticket = workspace
            .folio
            .create_ticket(
                "acme",
                folio_application::input::NewTicket {
                    title: "How dense".to_string(),
                    body: String::new(),
                    priority: folio_domain::Priority::Medium,
                    size: None,
                    parent: None,
                    plan: None,
                    tags: Vec::new(),
                    note: String::new(),
                    ..Default::default()
                },
            )
            .unwrap();

        let resolved =
            resolve_ticket(&workspace.folio, "acme", ticket.slug.as_str(), "No layout library", None)
                .unwrap();

        assert_eq!(resolved.status, folio_domain::Status::Done);
        assert_eq!(resolved.resolution, "No layout library");
    }

    #[test]
    fn saves_a_new_entry_body_and_keeps_its_meta() {
        let workspace = workspace();
        let entry = workspace
            .folio
            .write_entry(draft(folio_domain::EntryKind::Doc, "Architecture", "Old body"))
            .unwrap();

        let saved = save_entry(
            &workspace.folio,
            "acme",
            "architecture",
            "New body".to_string(),
        )
        .unwrap();

        assert_eq!(saved.id, entry.id);
        assert_eq!(saved.body, "New body");
        assert_eq!(show_entry(&workspace.folio, "acme", "architecture").unwrap().body, "New body");
    }

    #[test]
    fn saving_an_edited_draft_ends_the_draft() {
        let workspace = workspace();
        let mut entry = draft(folio_domain::EntryKind::Doc, "Architecture", "Body");
        entry.meta.insert("draft".to_string(), "true".to_string());
        entry.meta.insert("session".to_string(), "abc".to_string());
        let entry = workspace.folio.write_entry(entry).unwrap();

        let saved = save_entry(
            &workspace.folio,
            "acme",
            entry.id.as_str(),
            "New body".to_string(),
        )
        .unwrap();

        assert!(!saved.is_draft());
        assert_eq!(saved.meta["session"], "abc");
    }

    #[test]
    fn lists_the_events_of_a_ticket() {
        let workspace = workspace();
        let ticket = workspace
            .folio
            .create_ticket(
                "acme",
                folio_application::input::NewTicket {
                    title: "Wire the callback".to_string(),
                    body: String::new(),
                    priority: folio_domain::Priority::Medium,
                    size: None,
                    parent: None,
                    plan: None,
                    tags: Vec::new(),
                    note: String::new(),
                    ..Default::default()
                },
            )
            .unwrap();
        workspace
            .folio
            .set_ticket_status(
                "acme",
                ticket.slug.as_str(),
                folio_domain::Status::InProgress,
            )
            .unwrap();

        let events = ticket_events(&workspace.folio, "acme", ticket.slug.as_str()).unwrap();

        assert!(
            events
                .iter()
                .any(|event| event.kind == folio_domain::TicketEventKind::Created)
        );
        assert!(
            events
                .iter()
                .any(|event| event.kind == folio_domain::TicketEventKind::Status)
        );
    }

    #[test]
    fn filters_decisions_by_status() {
        let workspace = workspace();
        let content = folio_domain::DecisionContent::create(
            "Use a socket".to_string(),
            "Context".to_string(),
            Vec::new(),
            Vec::new(),
            String::new(),
            String::new(),
            String::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        workspace
            .folio
            .create_decision(
                "acme",
                folio_application::input::NewDecision {
                    content,
                    issue: None,
                    interview_id: None,
                    question_id: String::new(),
                    supersedes: None,
                    created_by: "local".to_string(),
                    slug: None,
                },
            )
            .unwrap();

        let proposed = list_decisions(&workspace.folio, "acme", Some("proposed")).unwrap();
        let accepted = list_decisions(&workspace.folio, "acme", Some("accepted")).unwrap();

        assert_eq!(proposed.len(), 1);
        assert_eq!(proposed[0].reference(), "ADR-0001");
        assert!(accepted.is_empty());
    }

    #[test]
    fn keeps_the_previous_content_of_a_revised_decision() {
        let workspace = workspace();
        let content = |title: &str| {
            folio_domain::DecisionContent::create(
                title.to_string(),
                "Context".to_string(),
                Vec::new(),
                Vec::new(),
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            )
            .unwrap()
        };
        workspace
            .folio
            .create_decision(
                "acme",
                folio_application::input::NewDecision {
                    content: content("First title"),
                    issue: None,
                    interview_id: None,
                    question_id: String::new(),
                    supersedes: None,
                    created_by: "local".to_string(),
                    slug: None,
                },
            )
            .unwrap();
        workspace
            .folio
            .revise_decision("acme", 1, content("Second title"))
            .unwrap();

        let versions = decision_versions(&workspace.folio, "acme", 1).unwrap();
        let current = show_decision(&workspace.folio, "acme", 1).unwrap();

        assert_eq!(current.content.title, "Second title");
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].version, 1);
        assert_eq!(versions[0].content.title, "First title");
    }

    #[test]
    fn lists_and_opens_knowledge_notes() {
        let workspace = workspace();
        workspace
            .folio
            .create_knowledge(NewKnowledge {
                slug: None,
                title: "Lock contention".to_string(),
                body: "Body".to_string(),
                tags: vec!["bug".to_string()],
                ..Default::default()
            })
            .unwrap();

        let notes = list_knowledge(&workspace.folio).unwrap();
        let note = show_knowledge(&workspace.folio, "lock-contention").unwrap();

        assert_eq!(notes.len(), 1);
        assert_eq!(note.title, "Lock contention");
    }

    #[test]
    fn searches_titles_and_bodies() {
        let workspace = workspace();
        workspace
            .folio
            .write_entry(draft(
                folio_domain::EntryKind::Doc,
                "Architecture",
                "The socket lives here",
            ))
            .unwrap();

        let hits = search(&workspace.folio, "socket", None, None).unwrap();

        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, folio_domain::SearchKind::Doc);
        assert_eq!(hits[0].slug.as_deref(), Some("architecture"));
    }

    #[test]
    fn search_can_scope_to_one_kind() {
        let workspace = workspace();
        workspace
            .folio
            .write_entry(draft(
                folio_domain::EntryKind::Doc,
                "Architecture",
                "The socket lives here",
            ))
            .unwrap();

        let hits = search(&workspace.folio, "socket", None, Some("ticket")).unwrap();

        assert!(hits.is_empty());
    }

    #[test]
    fn lists_feedback_and_filters_by_status() {
        let workspace = workspace();

        let open = list_feedback(&workspace.folio, "acme", Some("open")).unwrap();
        let dismissed = list_feedback(&workspace.folio, "acme", Some("dismissed")).unwrap();

        assert!(open.is_empty());
        assert!(dismissed.is_empty());
    }
}
