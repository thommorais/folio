use std::collections::BTreeMap;
use std::env;
use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, bail};
use folio_adapter_git::GitSync;
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::{SyncPort, WorkspaceStore};
use folio_application::{NewEntry, NewKnowledge, NewPlan, NewTicket, SearchQuery, TicketUpdate};
use folio_domain::{
    EntryFilter, EntryKind, HandoffOutcome, PlanStatus, Priority, Size, Status, TicketFilter,
};

use crate::cli::{
    Cli, Command, EntryCommand, HandoffCommand, KnowledgeCommand, LogCommand, PlanCommand,
    ProjectCommand, SyncCommand, TicketCommand,
};
use crate::output;
use crate::runtime;

pub fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::Init { name, path } => init(cli.root, name, path),
        Command::Status => status(cli.root),
        Command::Project { command } => project(cli.root, command),
        Command::Ticket { command } => ticket(cli.root, command),
        Command::Plan { command } => plan(cli.root, command),
        Command::Doc { command } => entries(cli.root, EntryKind::Doc, command),
        Command::Journal { command } => entries(cli.root, EntryKind::Journal, command),
        Command::Log { command } => logs(cli.root, command),
        Command::Handoff { command } => handoffs(cli.root, command),
        Command::Resume { project, ticket } => resume(cli.root, project, ticket),
        Command::Search { query, project } => search(cli.root, query, project),
        Command::Knowledge { command } => knowledge(cli.root, command),
        Command::Sync { command } => sync(cli.root, command),
    }
}

fn init(root: Option<PathBuf>, name: Option<String>, path: Option<PathBuf>) -> anyhow::Result<()> {
    let root = path
        .or(root)
        .map(Ok)
        .unwrap_or_else(env::current_dir)
        .context("cannot resolve workspace path")?;
    std::fs::create_dir_all(&root).context("cannot create workspace directory")?;
    let store = MarkdownStore::new(root.clone());
    let info = store.init(name.as_deref().unwrap_or("folio"))?;
    println!("workspace {} at {}", info.name, root.display());
    Ok(())
}

fn status(root: Option<PathBuf>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let info = folio.workspace_info()?;
    println!("workspace {} at {}", info.name, root.display());
    let projects = folio.list_projects()?;
    println!("projects: {}", projects.len());
    for project in &projects {
        let filter = TicketFilter {
            include_archived: true,
            ..TicketFilter::default()
        };
        let tickets = folio.list_tickets(project.slug.as_str(), &filter)?;
        let plans = folio.list_plans(project.slug.as_str())?;
        println!(
            "  {:<28} {} tickets  {} plans",
            project.slug.as_str(),
            tickets.len(),
            plans.len()
        );
    }
    let notes = folio.list_knowledge()?;
    println!("knowledge: {}", notes.len());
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
        ProjectCommand::List => {
            output::project_list(&folio.list_projects()?);
        }
        ProjectCommand::Show { project } => {
            output::project(&folio.get_project(&project)?);
        }
        ProjectCommand::Rename { project, name } => {
            output::project(&folio.rename_project(&project, &name)?);
        }
    }
    Ok(())
}

fn ticket(root: Option<PathBuf>, command: TicketCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        TicketCommand::Create {
            title,
            project,
            body,
            priority,
            size,
            parent,
            plan,
            tags,
            note,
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
            };
            output::ticket(&folio.create_ticket(&project, input)?);
        }
        TicketCommand::List {
            project,
            status,
            parent,
            plan,
            tags,
            query,
            all,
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
                include_archived: all,
            };
            output::ticket_list(&folio.list_tickets(&project, &filter)?);
        }
        TicketCommand::Show { project, ticket } => {
            output::ticket(&folio.get_ticket(&project, &ticket)?);
        }
        TicketCommand::Update {
            project,
            ticket,
            title,
            body,
            status,
            priority,
            size,
            note,
            expect_updated_at,
            tags,
            parent,
            plan,
            clear_parent,
            clear_plan,
            archive,
            unarchive,
        } => {
            if archive && unarchive {
                bail!("--archive and --unarchive are mutually exclusive");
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
                            .context("--expect-updated-at must be RFC 3339")?
                            .with_timezone(&chrono::Utc),
                    ),
                    None => None,
                },
                tags,
                parent,
                plan,
                archived: if archive {
                    Some(true)
                } else if unarchive {
                    Some(false)
                } else {
                    None
                },
            };
            let updated = folio.update_ticket(&project, &ticket, update)?;
            match status {
                Some(value) => output::ticket(&folio.set_ticket_status(
                    &project,
                    &ticket,
                    Status::parse(&value)?,
                )?),
                None => output::ticket(&updated),
            }
        }
        TicketCommand::Resolve {
            project,
            ticket,
            answer,
            detail,
        } => {
            let detail = read_optional(detail)?;
            output::ticket(&folio.resolve_ticket(&project, &ticket, &answer, detail.as_deref())?);
        }
        TicketCommand::Children {
            project,
            ticket,
            all,
        } => {
            output::ticket_list(&folio.ticket_children(&project, &ticket, all)?);
        }
    }
    Ok(())
}

fn plan(root: Option<PathBuf>, command: PlanCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        PlanCommand::Create {
            title,
            project,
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
        PlanCommand::List { project } => {
            output::plan_list(&folio.list_plans(&project)?);
        }
        PlanCommand::Show { project, plan } => {
            output::plan(&folio.get_plan(&project, &plan)?);
        }
    }
    Ok(())
}

fn entries(root: Option<PathBuf>, kind: EntryKind, command: EntryCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        EntryCommand::Create {
            title,
            project,
            body,
            ticket,
            slug,
            tags,
        } => {
            let input = NewEntry {
                project,
                kind,
                ticket,
                plan: None,
                title: Some(title),
                slug,
                body: read_text(&body)?,
                tags,
                outcome: None,
                meta: BTreeMap::new(),
            };
            output::entry(&folio.write_entry(input)?);
        }
        EntryCommand::List {
            project,
            ticket,
            query,
        } => {
            let project_record = folio.project_ref(&project)?;
            let ticket_id = match ticket.as_deref() {
                Some(reference) => Some(folio.ticket_ref(&project_record, reference)?.id),
                None => None,
            };
            let filter = EntryFilter {
                kind: Some(kind),
                ticket_id,
                plan_id: None,
                tags: Vec::new(),
                query,
            };
            output::entry_list(&folio.list_entries(&project, &filter)?);
        }
        EntryCommand::Show { project, entry } => {
            output::entry(&folio.get_entry(&project, &entry)?);
        }
        EntryCommand::Append {
            project,
            entry,
            section,
        } => {
            output::entry(&folio.append_entry(&project, &entry, &section)?);
        }
    }
    Ok(())
}

fn logs(root: Option<PathBuf>, command: LogCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        LogCommand::Write {
            body,
            project,
            ticket,
            plan,
            tags,
        } => {
            if ticket.is_some() == plan.is_some() {
                bail!("pass exactly one of --ticket or --plan");
            }
            let input = NewEntry {
                project,
                kind: EntryKind::Log,
                ticket,
                plan,
                title: None,
                slug: None,
                body: read_text(&body)?,
                tags,
                outcome: None,
                meta: BTreeMap::new(),
            };
            output::entry(&folio.write_entry(input)?);
        }
        LogCommand::List {
            project,
            ticket,
            plan,
            query,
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
                tags: Vec::new(),
                query,
            };
            output::entry_list(&folio.list_entries(&project, &filter)?);
        }
    }
    Ok(())
}

fn handoffs(root: Option<PathBuf>, command: HandoffCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        HandoffCommand::Write {
            project,
            ticket,
            body,
            outcome,
            tags,
        } => {
            let input = NewEntry {
                project,
                kind: EntryKind::Handoff,
                ticket: Some(ticket),
                plan: None,
                title: None,
                slug: None,
                body: read_text(&body)?,
                tags,
                outcome: Some(HandoffOutcome::parse(&outcome)?),
                meta: BTreeMap::new(),
            };
            output::entry(&folio.write_entry(input)?);
        }
        HandoffCommand::List { project, ticket } => {
            output::entry_list(&folio.entries_for_ticket(&project, &ticket, EntryKind::Handoff)?);
        }
    }
    Ok(())
}

fn resume(root: Option<PathBuf>, project: String, ticket: String) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let folio = runtime::build(root);
    let resume = folio.resume(&project, &ticket)?;
    output::ticket(&resume.ticket);
    println!();
    match &resume.handoff {
        Some(handoff) => {
            let outcome = handoff
                .outcome()
                .map(HandoffOutcome::as_str)
                .unwrap_or("unknown");
            println!(
                "handoff ({outcome}) {}",
                handoff.created_at.format("%Y-%m-%d %H:%M")
            );
            println!("{}", handoff.body);
        }
        None => println!("handoff: none"),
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
    Ok(())
}

fn search(root: Option<PathBuf>, query: String, project: Option<String>) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let folio = runtime::build(root);
    let hits = folio.search(&SearchQuery {
        text: query,
        project,
        kind: None,
    })?;
    output::search_hits(&hits);
    Ok(())
}

fn knowledge(root: Option<PathBuf>, command: KnowledgeCommand) -> anyhow::Result<()> {
    let root = workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    match command {
        KnowledgeCommand::Create { title, body, tags } => {
            let input = NewKnowledge {
                title,
                body: read_text(&body)?,
                tags,
                meta: BTreeMap::new(),
            };
            output::knowledge(&folio.create_knowledge(input)?);
        }
        KnowledgeCommand::List => {
            output::knowledge_list(&folio.list_knowledge()?);
        }
        KnowledgeCommand::Show { note } => {
            output::knowledge(&folio.get_knowledge(&note)?);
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

fn parse_size(value: Option<u8>) -> anyhow::Result<Option<Size>> {
    match value {
        Some(value) => Ok(Some(Size::parse(value)?)),
        None => Ok(None),
    }
}
