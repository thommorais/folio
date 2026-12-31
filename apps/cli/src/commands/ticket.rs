use std::path::PathBuf;

use anyhow::Context;
use folio_application::{NewTicket, Target, TicketUpdate};
use folio_domain::{EntryKind, PlanFilter, Priority, Size, Status, TicketFilter, Wayfinder};

use super::input::{archived_flag, paged, person, project_of, read_optional, read_text};
use crate::cli::TicketCommand;
use crate::failure::Failure;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: TicketCommand,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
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
                status,
                force,
                assignee: assignee.map(|name| person(&root, name)),
                due_date: parse_due(due)?,
                external_ref,
                wayfinder: parse_wayfinder(wayfinder)?,
                depends_on: depends_on.map(references),
            };
            output::ticket(&folio.update_ticket(&project, &ticket, update)?);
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
