mod dto;
mod edits;
mod state;

use dto::{EntryDto, ProjectDto, TicketDto, WorkspaceDto};
use folio_domain::{EntryFilter, TicketFilter};
use state::{AppState, WorkspaceState};
use tauri::State;

#[tauri::command]
fn open_workspace(path: String, state: State<'_, AppState>) -> Result<WorkspaceDto, String> {
    let workspace = state::open(&path).map_err(|error| error.to_string())?;
    let dto = workspace_dto(&workspace).map_err(|error| error.to_string())?;
    *state.workspace.lock().map_err(|error| error.to_string())? = Some(workspace);
    Ok(dto)
}

#[tauri::command]
fn create_workspace(
    path: String,
    name: String,
    state: State<'_, AppState>,
) -> Result<WorkspaceDto, String> {
    let workspace = state::create(&path, &name).map_err(|error| error.to_string())?;
    let dto = workspace_dto(&workspace).map_err(|error| error.to_string())?;
    *state.workspace.lock().map_err(|error| error.to_string())? = Some(workspace);
    Ok(dto)
}

#[tauri::command]
fn workspace_status(state: State<'_, AppState>) -> Result<WorkspaceDto, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    workspace_dto(workspace).map_err(|error| error.to_string())
}

#[tauri::command]
fn list_projects(state: State<'_, AppState>) -> Result<Vec<ProjectDto>, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    let projects = workspace
        .folio
        .list_projects()
        .map_err(|error| error.to_string())?;
    Ok(projects.iter().map(ProjectDto::from).collect())
}

#[tauri::command]
fn list_tickets(
    project: String,
    include_archived: bool,
    state: State<'_, AppState>,
) -> Result<Vec<TicketDto>, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    let tickets = workspace
        .folio
        .list_tickets(
            &project,
            &TicketFilter {
                include_archived,
                ..TicketFilter::default()
            },
        )
        .map_err(|error| error.to_string())?;
    Ok(tickets.iter().map(TicketDto::from).collect())
}

#[tauri::command]
fn show_ticket(
    project: String,
    ticket: String,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    workspace
        .folio
        .get_ticket(&project, &ticket)
        .map(|ticket| TicketDto::from(&ticket))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn create_project(name: String, state: State<'_, AppState>) -> Result<ProjectDto, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    edits::create_project(&workspace.folio, &name)
        .map(|project| ProjectDto::from(&project))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn create_ticket(
    project: String,
    draft: edits::TicketDraft,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    edits::create_ticket(&workspace.folio, &project, draft)
        .map(|ticket| TicketDto::from(&ticket))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn edit_ticket(
    project: String,
    ticket: String,
    edit: edits::TicketEdit,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    edits::edit_ticket(&workspace.folio, &project, &ticket, edit)
        .map(|ticket| TicketDto::from(&ticket))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn set_ticket_status(
    project: String,
    ticket: String,
    status: String,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    edits::set_status(&workspace.folio, &project, &ticket, &status)
        .map(|ticket| TicketDto::from(&ticket))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn list_entries(
    project: String,
    ticket: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<EntryDto>, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    let ticket_id = match ticket {
        Some(reference) => Some(
            workspace
                .folio
                .get_ticket(&project, &reference)
                .map_err(|error| error.to_string())?
                .id,
        ),
        None => None,
    };
    let entries = workspace
        .folio
        .list_entries(
            &project,
            &EntryFilter {
                ticket_id,
                ..EntryFilter::default()
            },
        )
        .map_err(|error| error.to_string())?;
    Ok(entries.iter().map(EntryDto::from).collect())
}

fn workspace_dto(workspace: &WorkspaceState) -> folio_domain::DomainResult<WorkspaceDto> {
    let info = workspace.folio.workspace_info()?;
    let projects = workspace.folio.list_projects()?;
    let mut tickets = 0usize;
    for project in &projects {
        tickets += workspace
            .folio
            .list_tickets(project.slug.as_str(), &TicketFilter::default())?
            .len();
    }
    Ok(WorkspaceDto {
        name: info.name,
        root: workspace.root.display().to_string(),
        projects: projects.len(),
        tickets,
    })
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            open_workspace,
            create_workspace,
            workspace_status,
            list_projects,
            create_project,
            list_tickets,
            show_ticket,
            create_ticket,
            edit_ticket,
            set_ticket_status,
            list_entries
        ])
        .run(tauri::generate_context!())
        .expect("error while running folio");
}
