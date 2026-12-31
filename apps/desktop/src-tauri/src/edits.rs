use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use folio_application::Folio;
use folio_application::input::{
    KnowledgeUpdate, NewEntry, NewKnowledge, NewPlan, NewTicket, PlanUpdate, TicketUpdate,
};
use folio_domain::{
    Decision, DecisionContent, DecisionOption, DomainError, DomainResult, Entry, EntryKind,
    Knowledge, Plan, PlanStatus, Priority, Project, Size, Status, Ticket,
};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketEdit {
    pub title: Option<String>,
    pub priority: Option<String>,
    pub note: Option<String>,
    pub archived: Option<bool>,
    pub assignee: Option<String>,
    pub due_date: Option<String>,
    pub depends_on: Option<Vec<String>>,
    pub related_to: Option<Vec<String>>,
}

fn parse_day(value: &str) -> DomainResult<Option<DateTime<Utc>>> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let day = value
        .parse::<NaiveDate>()
        .map_err(|_| DomainError::Invalid {
            field: "due date",
            reason: "must be YYYY-MM-DD".to_string(),
        })?;
    Ok(Some(day.and_time(NaiveTime::MIN).and_utc()))
}

pub fn edit_ticket(
    folio: &Folio,
    project: &str,
    ticket: &str,
    edit: TicketEdit,
) -> DomainResult<Ticket> {
    let priority = edit.priority.as_deref().map(Priority::parse).transpose()?;
    folio.update_ticket(
        project,
        ticket,
        TicketUpdate {
            title: edit.title,
            priority,
            note: edit.note,
            archived: edit.archived,
            assignee: edit.assignee,
            due_date: edit.due_date.as_deref().map(parse_day).transpose()?,
            depends_on: edit.depends_on,
            related_to: edit.related_to,
            ..TicketUpdate::default()
        },
    )
}

pub fn set_status(
    folio: &Folio,
    project: &str,
    ticket: &str,
    status: &str,
) -> DomainResult<Ticket> {
    folio.set_ticket_status(project, ticket, Status::parse(status)?)
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketDraft {
    pub title: String,
    pub body: String,
    pub priority: String,
    pub size: Option<u8>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub assignee: String,
    #[serde(default)]
    pub due_date: String,
}

pub fn create_ticket(folio: &Folio, project: &str, draft: TicketDraft) -> DomainResult<Ticket> {
    folio.create_ticket(
        project,
        NewTicket {
            title: draft.title,
            body: draft.body,
            priority: Priority::parse(&draft.priority)?,
            size: draft.size.map(Size::parse).transpose()?,
            parent: draft.parent,
            plan: draft.plan,
            tags: draft.tags,
            note: draft.note,
            assignee: draft.assignee,
            due_date: parse_day(&draft.due_date)?,
            ..Default::default()
        },
    )
}

#[derive(Debug, Default, Deserialize)]
pub struct PlanDraft {
    pub title: String,
    pub goal: String,
    pub status: String,
    pub ticket: Option<String>,
}

pub fn create_plan(folio: &Folio, project: &str, draft: PlanDraft) -> DomainResult<Plan> {
    let status = if draft.status.trim().is_empty() {
        PlanStatus::Active
    } else {
        PlanStatus::parse(&draft.status)?
    };
    folio.create_plan(
        project,
        NewPlan {
            title: draft.title,
            goal: draft.goal,
            ticket: draft.ticket,
            status,
            tags: Vec::new(),
        },
    )
}

#[derive(Debug, Default, Deserialize)]
pub struct KnowledgeDraft {
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
}

pub fn update_plan(
    folio: &Folio,
    project: &str,
    reference: &str,
    draft: PlanDraft,
) -> DomainResult<Plan> {
    let status = if draft.status.trim().is_empty() {
        PlanStatus::Active
    } else {
        PlanStatus::parse(&draft.status)?
    };
    folio.update_plan(
        project,
        reference,
        PlanUpdate {
            title: Some(draft.title),
            goal: Some(draft.goal),
            status: Some(status),
            ..PlanUpdate::default()
        },
    )
}

pub fn create_knowledge(folio: &Folio, draft: KnowledgeDraft) -> DomainResult<Knowledge> {
    folio.create_knowledge(NewKnowledge {
        slug: None,
        title: draft.title,
        body: draft.body,
        tags: draft.tags,
        ..NewKnowledge::default()
    })
}

pub fn update_knowledge(
    folio: &Folio,
    reference: &str,
    draft: KnowledgeDraft,
) -> DomainResult<Knowledge> {
    folio.update_knowledge(
        reference,
        KnowledgeUpdate {
            title: Some(draft.title),
            body: Some(draft.body),
            tags: Some(draft.tags),
            ..KnowledgeUpdate::default()
        },
    )
}

pub fn set_decision_status(
    folio: &Folio,
    project: &str,
    number: u32,
    action: &str,
) -> DomainResult<Decision> {
    match action {
        "accept" => folio.accept_decision(project, number),
        "reject" => folio.reject_decision(project, number),
        "deprecate" => folio.deprecate_decision(project, number),
        other => Err(DomainError::Invalid {
            field: "decision_action",
            reason: format!("unknown decision action {other}"),
        }),
    }
}

pub fn create_project(folio: &Folio, name: &str) -> DomainResult<Project> {
    folio.create_project(name.trim(), "")
}

pub fn rename_project(folio: &Folio, project: &str, name: &str) -> DomainResult<Project> {
    folio.rename_project(project, name.trim())
}

pub fn describe_project(folio: &Folio, project: &str, description: &str) -> DomainResult<Project> {
    folio.set_project_description(project, description)
}

pub fn archive_project(folio: &Folio, project: &str, archived: bool) -> DomainResult<Project> {
    folio.set_project_archived(project, archived)
}

#[derive(Debug, Default, Deserialize)]
pub struct EntryDraft {
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub ticket: Option<String>,
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
}

pub fn create_entry(folio: &Folio, project: &str, draft: EntryDraft) -> DomainResult<Entry> {
    let title = draft.title.trim();
    folio.write_entry(NewEntry {
        origin: Default::default(),
        project: project.to_string(),
        kind: EntryKind::parse(&draft.kind)?,
        ticket: draft.ticket,
        plan: draft.plan,
        title: (!title.is_empty()).then(|| title.to_string()),
        slug: draft.slug,
        body: draft.body,
        tags: draft.tags,
        outcome: None,
        meta: std::collections::BTreeMap::new(),
    })
}

#[derive(Debug, Default, Deserialize)]
pub struct DecisionOptionDraft {
    pub key: String,
    pub text: String,
    #[serde(default)]
    pub pros: Vec<String>,
    #[serde(default)]
    pub cons: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct DecisionDraft {
    pub title: String,
    #[serde(default)]
    pub context: String,
    #[serde(default)]
    pub drivers: Vec<String>,
    #[serde(default)]
    pub options: Vec<DecisionOptionDraft>,
    #[serde(default)]
    pub chosen: String,
    #[serde(default)]
    pub outcome: String,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub positive: Vec<String>,
    #[serde(default)]
    pub negative: Vec<String>,
    #[serde(default)]
    pub links: Vec<String>,
}

pub fn revise_decision(
    folio: &Folio,
    project: &str,
    number: u32,
    draft: DecisionDraft,
) -> DomainResult<Decision> {
    let options = draft
        .options
        .into_iter()
        .map(|option| DecisionOption::create(option.key, option.text, option.pros, option.cons))
        .collect::<DomainResult<Vec<_>>>()?;
    let content = DecisionContent::create(
        draft.title,
        draft.context,
        draft.drivers,
        options,
        draft.chosen,
        draft.outcome,
        draft.why,
        draft.positive,
        draft.negative,
        draft.links,
    )?;
    folio.revise_decision(project, number, content)
}

#[cfg(test)]
mod tests {
    use folio_application::input::NewTicket;
    use folio_domain::{DomainError, Priority, Size, Status};

    use super::{
        KnowledgeDraft, PlanDraft, TicketDraft, TicketEdit, archive_project, create_knowledge,
        create_plan, create_project, create_ticket, describe_project, edit_ticket, rename_project,
        set_decision_status, set_status, update_plan,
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
        folio
            .create_ticket(
                "acme",
                NewTicket {
                    title: "Wire the callback".to_string(),
                    body: String::new(),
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
        Workspace {
            _folder: folder,
            folio,
        }
    }

    #[test]
    fn an_edit_records_the_desktop_app_as_its_source() {
        let workspace = workspace();

        set_status(&workspace.folio, "acme", "wire-the-callback", "in_progress").unwrap();

        let events = workspace.folio.ticket_events("acme", "wire-the-callback").unwrap();
        assert_eq!(events.last().unwrap().source, "desktop");
    }

    #[test]
    fn edits_the_relations_of_a_ticket() {
        let workspace = workspace();
        let draft = TicketDraft {
            title: "Read the session".to_string(),
            priority: "medium".to_string(),
            ..TicketDraft::default()
        };
        let other = create_ticket(&workspace.folio, "acme", draft).unwrap();
        let edit: TicketEdit = serde_json::from_value(serde_json::json!({
            "dependsOn": [other.id.as_str()],
            "relatedTo": [other.id.as_str()],
        }))
        .unwrap();

        let edited = edit_ticket(&workspace.folio, "acme", "wire-the-callback", edit).unwrap();

        assert_eq!(edited.depends_on, vec![other.id.clone()]);
        assert_eq!(edited.related_to, vec![other.id]);
    }

    #[test]
    fn renames_a_ticket_and_keeps_its_slug() {
        let workspace = workspace();

        let ticket = edit_ticket(
            &workspace.folio,
            "acme",
            "wire-the-callback",
            TicketEdit {
                title: Some("Wire the OAuth callback".to_string()),
                ..TicketEdit::default()
            },
        )
        .unwrap();

        assert_eq!(ticket.title, "Wire the OAuth callback");
        assert_eq!(ticket.slug.as_str(), "wire-the-callback");
    }

    #[test]
    fn changes_the_priority() {
        let workspace = workspace();

        let ticket = edit_ticket(
            &workspace.folio,
            "acme",
            "wire-the-callback",
            TicketEdit {
                priority: Some("high".to_string()),
                ..TicketEdit::default()
            },
        )
        .unwrap();

        assert_eq!(ticket.priority, Priority::High);
    }

    #[test]
    fn refuses_an_unknown_priority() {
        let workspace = workspace();

        let result = edit_ticket(
            &workspace.folio,
            "acme",
            "wire-the-callback",
            TicketEdit {
                priority: Some("urgent".to_string()),
                ..TicketEdit::default()
            },
        );

        assert!(matches!(result, Err(DomainError::Invalid { .. })));
    }

    #[test]
    fn archives_a_ticket() {
        let workspace = workspace();

        let ticket = edit_ticket(
            &workspace.folio,
            "acme",
            "wire-the-callback",
            TicketEdit {
                archived: Some(true),
                ..TicketEdit::default()
            },
        )
        .unwrap();

        assert!(ticket.audit.archived);
    }

    #[test]
    fn sets_the_status() {
        let workspace = workspace();

        let ticket =
            set_status(&workspace.folio, "acme", "wire-the-callback", "in_progress").unwrap();

        assert_eq!(ticket.status, Status::InProgress);
    }

    #[test]
    fn keeps_a_cancelled_ticket_cancelled() {
        let workspace = workspace();
        set_status(&workspace.folio, "acme", "wire-the-callback", "cancelled").unwrap();

        let result = set_status(&workspace.folio, "acme", "wire-the-callback", "open");

        assert!(matches!(result, Err(DomainError::Conflict(_))));
    }

    #[test]
    fn creates_a_project_with_a_free_slug() {
        let workspace = workspace();

        let project = create_project(&workspace.folio, "  Acme  ").unwrap();

        assert_eq!(project.name, "Acme");
        assert_eq!(project.slug.as_str(), "acme-2");
    }

    #[test]
    fn renames_describes_and_archives_a_project() {
        let workspace = workspace();

        let renamed = rename_project(&workspace.folio, "acme", "  Acme Web  ").unwrap();
        assert_eq!(renamed.name, "Acme Web");

        let described = describe_project(&workspace.folio, "acme", "The web client.").unwrap();
        assert_eq!(described.description, "The web client.");

        let archived = archive_project(&workspace.folio, "acme", true).unwrap();
        assert!(archived.audit.archived);
    }

    #[test]
    fn creates_a_plan_for_the_project() {
        let workspace = workspace();

        let plan = create_plan(
            &workspace.folio,
            "acme",
            PlanDraft {
                title: "Ship the app".to_string(),
                goal: "Everything reads".to_string(),
                status: "active".to_string(),
                ticket: None,
            },
        )
        .unwrap();

        assert_eq!(plan.title, "Ship the app");
        assert_eq!(plan.status, folio_domain::PlanStatus::Active);
    }

    #[test]
    fn editing_a_plan_keeps_its_tags() {
        let workspace = workspace();
        workspace
            .folio
            .create_plan(
                "acme",
                folio_application::NewPlan {
                    title: "Ship the app".to_string(),
                    goal: String::new(),
                    ticket: None,
                    status: folio_domain::PlanStatus::Draft,
                    tags: vec!["desktop".to_string()],
                },
            )
            .unwrap();

        let plan = update_plan(
            &workspace.folio,
            "acme",
            "ship-the-app",
            PlanDraft {
                title: "Ship it".to_string(),
                goal: "Everything reads".to_string(),
                status: "active".to_string(),
                ticket: None,
            },
        )
        .unwrap();

        assert_eq!(plan.title, "Ship it");
        assert_eq!(plan.tags, ["desktop"]);
    }

    #[test]
    fn creates_a_knowledge_note() {
        let workspace = workspace();

        let note = create_knowledge(
            &workspace.folio,
            KnowledgeDraft {
                title: "Lock contention".to_string(),
                body: "One writer.".to_string(),
                tags: vec!["bug".to_string()],
            },
        )
        .unwrap();

        assert_eq!(note.title, "Lock contention");
        assert_eq!(note.tags, vec!["bug".to_string()]);
    }

    #[test]
    fn accepts_and_rejects_decisions() {
        use folio_application::input::NewDecision;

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
                NewDecision {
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

        let rejected = set_decision_status(&workspace.folio, "acme", 1, "reject").unwrap();
        assert_eq!(rejected.status, folio_domain::DecisionStatus::Rejected);

        let result = set_decision_status(&workspace.folio, "acme", 1, "accept");
        assert!(matches!(result, Err(DomainError::Conflict(_))));
    }

    #[test]
    fn refuses_a_project_without_a_name() {
        let workspace = workspace();

        assert!(create_project(&workspace.folio, "   ").is_err());
    }

    #[test]
    fn creates_a_ticket_from_a_draft() {
        let workspace = workspace();

        let ticket = create_ticket(
            &workspace.folio,
            "acme",
            TicketDraft {
                title: "Rotate the API keys".to_string(),
                body: "Every **90** days.".to_string(),
                priority: "high".to_string(),
                size: Some(3),
                ..TicketDraft::default()
            },
        )
        .unwrap();

        assert_eq!(ticket.slug.as_str(), "rotate-the-api-keys");
        assert_eq!(ticket.body, "Every **90** days.");
        assert_eq!(ticket.priority, Priority::High);
        assert_eq!(ticket.size, Some(Size::Three));
        assert_eq!(ticket.status, Status::Open);
    }

    #[test]
    fn refuses_a_size_off_the_scale() {
        let workspace = workspace();

        let result = create_ticket(
            &workspace.folio,
            "acme",
            TicketDraft {
                title: "Rotate the API keys".to_string(),
                priority: "medium".to_string(),
                size: Some(4),
                ..TicketDraft::default()
            },
        );

        assert!(matches!(result, Err(DomainError::Invalid { .. })));
    }

    #[test]
    fn sets_and_clears_the_assignee_and_the_due_date() {
        let workspace = workspace();
        let edit =
            |edit: TicketEdit| edit_ticket(&workspace.folio, "acme", "wire-the-callback", edit);
        let parsed: TicketEdit =
            serde_json::from_str(r#"{"assignee":"sam","dueDate":"2026-12-24"}"#).unwrap();

        let ticket = edit(parsed).unwrap();
        assert_eq!(ticket.assignee, "sam");
        assert_eq!(
            ticket.due_date.unwrap().to_rfc3339(),
            "2026-12-24T00:00:00+00:00"
        );

        let untouched = edit(TicketEdit {
            note: Some("Waiting".to_string()),
            ..TicketEdit::default()
        })
        .unwrap();
        assert_eq!(untouched.assignee, "sam");
        assert!(untouched.due_date.is_some());

        let cleared = edit(TicketEdit {
            assignee: Some(String::new()),
            due_date: Some(String::new()),
            ..TicketEdit::default()
        })
        .unwrap();
        assert_eq!(cleared.assignee, "");
        assert_eq!(cleared.due_date, None);

        let refused = edit(TicketEdit {
            due_date: Some("tomorrow".to_string()),
            ..TicketEdit::default()
        });
        assert!(matches!(
            refused,
            Err(DomainError::Invalid {
                field: "due date",
                ..
            })
        ));
    }

    #[test]
    fn creates_a_ticket_with_an_assignee_and_a_due_date() {
        let workspace = workspace();
        let draft: TicketDraft = serde_json::from_str(
            r#"{"title":"Plan","body":"","priority":"low","assignee":"sam","dueDate":"2026-12-24"}"#,
        )
        .unwrap();

        let ticket = create_ticket(&workspace.folio, "acme", draft).unwrap();

        assert_eq!(ticket.assignee, "sam");
        assert!(ticket.due_date.is_some());
    }
}
