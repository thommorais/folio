use folio_application::Folio;
use folio_application::input::{NewTicket, TicketUpdate};
use folio_domain::{DomainResult, Priority, Project, Size, Status, Ticket};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct TicketEdit {
    pub title: Option<String>,
    pub priority: Option<String>,
    pub note: Option<String>,
    pub archived: Option<bool>,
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
            ..TicketUpdate::default()
        },
    )
}

pub fn set_status(folio: &Folio, project: &str, ticket: &str, status: &str) -> DomainResult<Ticket> {
    folio.set_ticket_status(project, ticket, Status::parse(status)?)
}

#[derive(Debug, Default, Deserialize)]
pub struct TicketDraft {
    pub title: String,
    pub body: String,
    pub priority: String,
    pub size: Option<u8>,
}

pub fn create_ticket(folio: &Folio, project: &str, draft: TicketDraft) -> DomainResult<Ticket> {
    folio.create_ticket(
        project,
        NewTicket {
            title: draft.title,
            body: draft.body,
            priority: Priority::parse(&draft.priority)?,
            size: draft.size.map(Size::parse).transpose()?,
            parent: None,
            plan: None,
            tags: Vec::new(),
            note: String::new(),
        },
    )
}

pub fn create_project(folio: &Folio, name: &str) -> DomainResult<Project> {
    folio.create_project(name.trim(), "")
}

pub fn rename_project(folio: &Folio, project: &str, name: &str) -> DomainResult<Project> {
    folio.rename_project(project, name.trim())
}

pub fn describe_project(
    folio: &Folio,
    project: &str,
    description: &str,
) -> DomainResult<Project> {
    folio.set_project_description(project, description)
}

pub fn archive_project(folio: &Folio, project: &str, archived: bool) -> DomainResult<Project> {
    folio.set_project_archived(project, archived)
}

#[cfg(test)]
mod tests {
    use folio_application::input::NewTicket;
    use folio_domain::{DomainError, Priority, Size, Status};

    use super::{
        TicketDraft, TicketEdit, archive_project, create_project, create_ticket, describe_project,
        edit_ticket, rename_project, set_status,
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
                },
            )
            .unwrap();
        Workspace {
            _folder: folder,
            folio,
        }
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

        assert!(ticket.archived);
    }

    #[test]
    fn sets_the_status() {
        let workspace = workspace();

        let ticket = set_status(&workspace.folio, "acme", "wire-the-callback", "in_progress").unwrap();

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
        assert!(archived.archived);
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
}
