mod dto;
mod edits;
mod feed;
mod flags;
mod interviews;
mod reads;
mod sessions;
mod shell_path;
mod state;
mod verify;

use dto::{
    DecisionDto, EntryDto, FeedbackDto, FinishedInterviewDto, InterviewDto, KnowledgeDto, PlanDto, ProjectDto,
    SearchHitDto, SyncReportDto, SyncStatusDto, TicketDto, TicketEventDto, VerifyRunDto,
    WaitingReviewDto, WorkspaceDto,
};
use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::SyncPort;
use folio_domain::{SearchKind, TicketFilter};
use folio_search::{SearchFilter, SearchIndex};
use sessions::{SessionDetailDto, SessionDto};
use state::{AppState, WorkspaceState};
use tauri::menu::{Menu, PredefinedMenuItem, Submenu};
use tauri::{Emitter, Manager, State};

fn with_workspace<T>(
    state: &State<'_, AppState>,
    read: impl FnOnce(&WorkspaceState) -> folio_domain::DomainResult<T>,
) -> Result<T, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    read(workspace).map_err(|error| error.to_string())
}

#[tauri::command]
fn open_workspace(path: String, state: State<'_, AppState>) -> Result<WorkspaceDto, String> {
    let workspace = state::open(&path).map_err(|error| error.to_string())?;
    let dto = workspace_dto(&workspace).map_err(|error| error.to_string())?;
    *state.workspace.lock().map_err(|error| error.to_string())? = Some(workspace);
    *state.index.lock().map_err(|error| error.to_string())? = None;
    *state.verify.lock().map_err(|error| error.to_string())? = None;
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
    *state.index.lock().map_err(|error| error.to_string())? = None;
    *state.verify.lock().map_err(|error| error.to_string())? = None;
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
    let mut runs = workspace
        .folio
        .latest_verify_runs(&project)
        .map_err(|error| error.to_string())?;
    Ok(tickets
        .iter()
        .map(|ticket| TicketDto {
            verify: runs.remove(&ticket.id).map(Into::into),
            ..TicketDto::from(ticket)
        })
        .collect())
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

#[tauri::command(async)]
fn create_project(name: String, state: State<'_, AppState>) -> Result<ProjectDto, String> {
    state
        .write(|workspace| edits::create_project(&workspace.folio, &name))
        .map(|project| ProjectDto::from(&project))
}

#[tauri::command(async)]
fn rename_project(
    project: String,
    name: String,
    state: State<'_, AppState>,
) -> Result<ProjectDto, String> {
    state.write(|workspace| {
        edits::rename_project(&workspace.folio, &project, &name)
    })
    .map(|project| ProjectDto::from(&project))
}

#[tauri::command(async)]
fn describe_project(
    project: String,
    description: String,
    state: State<'_, AppState>,
) -> Result<ProjectDto, String> {
    state.write(|workspace| {
        edits::describe_project(&workspace.folio, &project, &description)
    })
    .map(|project| ProjectDto::from(&project))
}

#[tauri::command(async)]
fn archive_project(
    project: String,
    archived: bool,
    state: State<'_, AppState>,
) -> Result<ProjectDto, String> {
    state.write(|workspace| {
        edits::archive_project(&workspace.folio, &project, archived)
    })
    .map(|project| ProjectDto::from(&project))
}

#[tauri::command(async)]
fn create_ticket(
    project: String,
    draft: edits::TicketDraft,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    state
        .write(|workspace| edits::create_ticket(&workspace.folio, &project, draft))
        .map(|ticket| TicketDto::from(&ticket))
}

#[tauri::command(async)]
fn edit_ticket(
    project: String,
    ticket: String,
    edit: edits::TicketEdit,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    state
        .write(|workspace| edits::edit_ticket(&workspace.folio, &project, &ticket, edit))
        .map(|ticket| TicketDto::from(&ticket))
}

#[tauri::command(async)]
fn set_ticket_status(
    project: String,
    ticket: String,
    status: String,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    state
        .write(|workspace| edits::set_status(&workspace.folio, &project, &ticket, &status))
        .map(|ticket| TicketDto::from(&ticket))
}

#[tauri::command(async)]
fn resolve_ticket(
    project: String,
    ticket: String,
    answer: String,
    detail: Option<String>,
    state: State<'_, AppState>,
) -> Result<TicketDto, String> {
    state.write(|workspace| {
        reads::resolve_ticket(
            &workspace.folio,
            &project,
            &ticket,
            &answer,
            detail.as_deref(),
        )
    })
    .map(|ticket| TicketDto::from(&ticket))
}

#[tauri::command]
fn list_entries(
    project: String,
    ticket: Option<String>,
    plan: Option<String>,
    kind: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<EntryDto>, String> {
    let entries = with_workspace(&state, |workspace| {
        reads::list_entries(
            &workspace.folio,
            &project,
            ticket.as_deref(),
            plan.as_deref(),
            kind.as_deref(),
        )
    })?;
    Ok(entries.iter().map(EntryDto::from).collect())
}

#[tauri::command]
fn show_entry(
    project: String,
    entry: String,
    state: State<'_, AppState>,
) -> Result<EntryDto, String> {
    with_workspace(&state, |workspace| {
        reads::show_entry(&workspace.folio, &project, &entry)
    })
    .map(|entry| EntryDto::from(&entry))
}

#[tauri::command(async)]
fn create_entry(
    project: String,
    draft: edits::EntryDraft,
    state: State<'_, AppState>,
) -> Result<EntryDto, String> {
    state.write(|workspace| {
        edits::create_entry(&workspace.folio, &project, draft)
    })
    .map(|entry| EntryDto::from(&entry))
}

#[tauri::command(async)]
fn save_entry(
    project: String,
    entry: String,
    body: String,
    state: State<'_, AppState>,
) -> Result<EntryDto, String> {
    state.write(|workspace| {
        reads::save_entry(&workspace.folio, &project, &entry, body)
    })
    .map(|entry| EntryDto::from(&entry))
}

#[tauri::command]
fn list_plans(project: String, state: State<'_, AppState>) -> Result<Vec<PlanDto>, String> {
    let plans = with_workspace(&state, |workspace| {
        reads::list_plans(&workspace.folio, &project)
    })?;
    Ok(plans.iter().map(PlanDto::from).collect())
}

#[tauri::command]
fn show_plan(project: String, plan: String, state: State<'_, AppState>) -> Result<PlanDto, String> {
    with_workspace(&state, |workspace| {
        reads::show_plan(&workspace.folio, &project, &plan)
    })
    .map(|plan| PlanDto::from(&plan))
}

#[tauri::command(async)]
fn verify_available() -> bool {
    verify::find_binary().is_some()
}

#[tauri::command]
fn list_runs(state: State<'_, AppState>) -> Result<Vec<VerifyRunDto>, String> {
    let reported = state.verify.lock().map_err(|error| error.to_string())?;
    let runs = verify::with_reported(state.feed.runs(), reported.clone());
    Ok(runs.iter().map(VerifyRunDto::from).collect())
}

#[tauri::command]
fn waiting_reviews(state: State<'_, AppState>) -> Vec<WaitingReviewDto> {
    state
        .feed
        .reviews()
        .iter()
        .map(WaitingReviewDto::from)
        .collect()
}

fn listen_for_checks(app: &tauri::AppHandle) {
    let feed = app.state::<AppState>().feed.clone();
    let handle = app.clone();
    let started = verify_events::socket_path()
        .map_err(|error| error.to_string())
        .and_then(|path| {
            feed::listen(&path, feed, move || {
                let _ = handle.emit("checks-changed", ());
            })
            .map_err(|error| error.to_string())
        });
    if let Err(error) = started {
        eprintln!("folio: live checks are off: {error}");
    }
}

#[tauri::command]
async fn run_verify(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<VerifyRunDto, String> {
    let root = {
        let guard = state.workspace.lock().map_err(|error| error.to_string())?;
        guard
            .as_ref()
            .ok_or_else(|| "open a workspace first".to_string())?
            .root
            .clone()
    };
    let run = tauri::async_runtime::spawn_blocking(move || verify::run(&root))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    *state.verify.lock().map_err(|error| error.to_string())? = Some(run.clone());
    let _ = app.emit("checks-changed", ());
    Ok(VerifyRunDto::from(&run))
}

fn locked_sync(state: &State<'_, AppState>) -> Result<state::LockedSync, String> {
    with_workspace(state, |workspace| Ok(workspace.sync()))
}

fn workspace_git(state: &State<'_, AppState>) -> Result<folio_adapter_git::GitSync, String> {
    let guard = state.workspace.lock().map_err(|error| error.to_string())?;
    let workspace = guard
        .as_ref()
        .ok_or_else(|| "open a workspace first".to_string())?;
    Ok(workspace.git.clone())
}

#[tauri::command]
async fn sync_status(state: State<'_, AppState>) -> Result<SyncStatusDto, String> {
    let git = workspace_git(&state)?;
    tauri::async_runtime::spawn_blocking(move || git.status())
        .await
        .map_err(|error| error.to_string())?
        .map(|status| SyncStatusDto::from(&status))
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn sync_init(state: State<'_, AppState>) -> Result<SyncReportDto, String> {
    let git = workspace_git(&state)?;
    tauri::async_runtime::spawn_blocking(move || git.init())
        .await
        .map_err(|error| error.to_string())?
        .map(SyncReportDto::from)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn sync_pull(state: State<'_, AppState>) -> Result<SyncReportDto, String> {
    let sync = locked_sync(&state)?;
    tauri::async_runtime::spawn_blocking(move || sync.run(|git| git.pull()))
        .await
        .map_err(|error| error.to_string())?
        .map(SyncReportDto::from)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn sync_commit(message: String, state: State<'_, AppState>) -> Result<SyncReportDto, String> {
    let sync = locked_sync(&state)?;
    tauri::async_runtime::spawn_blocking(move || sync.run(|git| git.commit(&message)))
        .await
        .map_err(|error| error.to_string())?
        .map(SyncReportDto::from)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn sync_push(state: State<'_, AppState>) -> Result<SyncReportDto, String> {
    let sync = locked_sync(&state)?;
    tauri::async_runtime::spawn_blocking(move || sync.run(|git| git.push()))
        .await
        .map_err(|error| error.to_string())?
        .map(SyncReportDto::from)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn sync_auto(message: String, state: State<'_, AppState>) -> Result<SyncReportDto, String> {
    let sync = locked_sync(&state)?;
    tauri::async_runtime::spawn_blocking(move || sync.run(|git| git.auto(&message)))
        .await
        .map_err(|error| error.to_string())?
        .map(SyncReportDto::from)
        .map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn create_plan(
    project: String,
    draft: edits::PlanDraft,
    state: State<'_, AppState>,
) -> Result<PlanDto, String> {
    state.write(|workspace| {
        edits::create_plan(&workspace.folio, &project, draft)
    })
    .map(|plan| PlanDto::from(&plan))
}

#[tauri::command(async)]
fn update_plan(
    project: String,
    plan: String,
    draft: edits::PlanDraft,
    state: State<'_, AppState>,
) -> Result<PlanDto, String> {
    state.write(|workspace| {
        edits::update_plan(&workspace.folio, &project, &plan, draft)
    })
    .map(|plan| PlanDto::from(&plan))
}

#[tauri::command(async)]
fn create_knowledge(
    draft: edits::KnowledgeDraft,
    state: State<'_, AppState>,
) -> Result<KnowledgeDto, String> {
    state.write(|workspace| {
        edits::create_knowledge(&workspace.folio, draft)
    })
    .map(|note| KnowledgeDto::from(&note))
}

#[tauri::command(async)]
fn update_knowledge(
    reference: String,
    draft: edits::KnowledgeDraft,
    state: State<'_, AppState>,
) -> Result<KnowledgeDto, String> {
    state.write(|workspace| {
        edits::update_knowledge(&workspace.folio, &reference, draft)
    })
    .map(|note| KnowledgeDto::from(&note))
}

#[tauri::command(async)]
fn revise_decision(
    project: String,
    number: u32,
    draft: edits::DecisionDraft,
    state: State<'_, AppState>,
) -> Result<DecisionDto, String> {
    state.write(|workspace| {
        edits::revise_decision(&workspace.folio, &project, number, draft)
    })
    .map(|decision| DecisionDto::from(&decision))
}

#[tauri::command(async)]
fn set_decision_status(
    project: String,
    number: u32,
    action: String,
    state: State<'_, AppState>,
) -> Result<DecisionDto, String> {
    state.write(|workspace| {
        edits::set_decision_status(&workspace.folio, &project, number, &action)
    })
    .map(|decision| DecisionDto::from(&decision))
}

#[tauri::command]
fn list_ticket_events(
    project: String,
    ticket: String,
    state: State<'_, AppState>,
) -> Result<Vec<TicketEventDto>, String> {
    let events = with_workspace(&state, |workspace| {
        reads::ticket_events(&workspace.folio, &project, &ticket)
    })?;
    Ok(events.iter().map(TicketEventDto::from).collect())
}

#[tauri::command]
fn list_interviews(
    project: String,
    status: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<InterviewDto>, String> {
    let interviews = with_workspace(&state, |workspace| {
        interviews::list_interviews(&workspace.folio, &project, status.as_deref())
    })?;
    Ok(interviews.iter().map(InterviewDto::from).collect())
}

#[tauri::command]
fn show_interview(
    project: String,
    interview: String,
    state: State<'_, AppState>,
) -> Result<InterviewDto, String> {
    with_workspace(&state, |workspace| {
        interviews::show_interview(&workspace.folio, &project, &interview)
    })
    .map(|interview| InterviewDto::from(&interview))
}

#[tauri::command(async)]
fn answer_interview_question(
    project: String,
    interview: String,
    question: String,
    option: Option<String>,
    text: Option<String>,
    state: State<'_, AppState>,
) -> Result<InterviewDto, String> {
    state.write(|workspace| {
        interviews::answer_question(
            &workspace.folio,
            &project,
            &interview,
            &question,
            option,
            text,
        )
    })
    .map(|interview| InterviewDto::from(&interview))
}

#[tauri::command(async)]
fn skip_interview_question(
    project: String,
    interview: String,
    question: String,
    state: State<'_, AppState>,
) -> Result<InterviewDto, String> {
    state.write(|workspace| {
        interviews::skip_question(&workspace.folio, &project, &interview, &question)
    })
    .map(|interview| InterviewDto::from(&interview))
}

#[tauri::command(async)]
fn complete_interview(
    project: String,
    interview: String,
    state: State<'_, AppState>,
) -> Result<InterviewDto, String> {
    state.write(|workspace| {
        interviews::complete_interview(&workspace.folio, &project, &interview)
    })
    .map(|interview| InterviewDto::from(&interview))
}

#[tauri::command(async)]
fn finish_interview(
    project: String,
    interview: String,
    answer: String,
    doc: String,
    state: State<'_, AppState>,
) -> Result<FinishedInterviewDto, String> {
    state.write(|workspace| {
        interviews::finish_interview(
            &workspace.folio,
            &project,
            &interview,
            &answer,
            &doc,
            &workspace.git.user(),
        )
    })
    .map(|finished| FinishedInterviewDto::from(&finished))
}

#[tauri::command]
fn list_decisions(
    project: String,
    status: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<DecisionDto>, String> {
    let decisions = with_workspace(&state, |workspace| {
        reads::list_decisions(&workspace.folio, &project, status.as_deref())
    })?;
    Ok(decisions.iter().map(DecisionDto::from).collect())
}

#[tauri::command]
fn show_decision(
    project: String,
    number: u32,
    state: State<'_, AppState>,
) -> Result<DecisionDto, String> {
    with_workspace(&state, |workspace| {
        reads::show_decision(&workspace.folio, &project, number)
    })
    .map(|decision| DecisionDto::from(&decision))
}

#[tauri::command]
fn decision_versions(
    project: String,
    number: u32,
    state: State<'_, AppState>,
) -> Result<Vec<DecisionDto>, String> {
    let versions = with_workspace(&state, |workspace| {
        reads::decision_versions(&workspace.folio, &project, number)
    })?;
    Ok(versions.iter().map(DecisionDto::from).collect())
}

#[tauri::command]
fn list_knowledge(state: State<'_, AppState>) -> Result<Vec<KnowledgeDto>, String> {
    let notes = with_workspace(&state, |workspace| reads::list_knowledge(&workspace.folio))?;
    Ok(notes.iter().map(KnowledgeDto::from).collect())
}

#[tauri::command]
fn show_knowledge(reference: String, state: State<'_, AppState>) -> Result<KnowledgeDto, String> {
    with_workspace(&state, |workspace| {
        reads::show_knowledge(&workspace.folio, &reference)
    })
    .map(|note| KnowledgeDto::from(&note))
}

#[tauri::command]
fn search(
    text: String,
    project: Option<String>,
    kind: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<SearchHitDto>, String> {
    let hits = with_workspace(&state, |workspace| {
        let mut cached = state
            .index
            .lock()
            .map_err(|error| folio_domain::DomainError::Storage(error.to_string()))?;
        let rebuild = match cached.as_mut() {
            Some(index) => index.needs_rebuild(&workspace.root),
            None => true,
        };
        if rebuild {
            *cached = Some(SearchIndex::build(&workspace.folio, &workspace.root)?);
        }
        match cached.as_ref() {
            Some(index) => {
                let filter = SearchFilter {
                    project: project.clone(),
                    kinds: kind
                        .as_deref()
                        .map(SearchKind::parse)
                        .transpose()?
                        .into_iter()
                        .collect(),
                    tags: Vec::new(),
                    ..Default::default()
                };
                Ok(index.query(&text, &filter, 50))
            }
            None => reads::search(&workspace.folio, &text, project.as_deref(), kind.as_deref()),
        }
    })?;
    Ok(hits.iter().map(SearchHitDto::from).collect())
}

#[tauri::command]
fn list_feedback(
    project: String,
    status: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<FeedbackDto>, String> {
    let items = with_workspace(&state, |workspace| {
        reads::list_feedback(&workspace.folio, &project, status.as_deref())
    })?;
    Ok(items.iter().map(FeedbackDto::from).collect())
}

#[tauri::command(async)]
fn link_feedback(
    project: String,
    feedback: String,
    ticket: Option<String>,
    state: State<'_, AppState>,
) -> Result<FeedbackDto, String> {
    state.write(|workspace| {
        workspace
            .folio
            .link_feedback(&project, &feedback, ticket.as_deref())
    })
    .map(|item| FeedbackDto::from(&item))
}

#[tauri::command(async)]
fn resolve_feedback(
    project: String,
    feedback: String,
    state: State<'_, AppState>,
) -> Result<FeedbackDto, String> {
    state.write(|workspace| {
        workspace.folio.resolve_feedback(&project, &feedback)
    })
    .map(|item| FeedbackDto::from(&item))
}

#[tauri::command(async)]
fn dismiss_feedback(
    project: String,
    feedback: String,
    state: State<'_, AppState>,
) -> Result<FeedbackDto, String> {
    state.write(|workspace| {
        workspace.folio.dismiss_feedback(&project, &feedback)
    })
    .map(|item| FeedbackDto::from(&item))
}

#[tauri::command(async)]
fn reopen_feedback(
    project: String,
    feedback: String,
    state: State<'_, AppState>,
) -> Result<FeedbackDto, String> {
    state.write(|workspace| {
        workspace.folio.reopen_feedback(&project, &feedback)
    })
    .map(|item| FeedbackDto::from(&item))
}

#[tauri::command]
fn show_feedback(
    project: String,
    feedback: String,
    state: State<'_, AppState>,
) -> Result<FeedbackDto, String> {
    with_workspace(&state, |workspace| {
        reads::show_feedback(&workspace.folio, &project, &feedback)
    })
    .map(|item| FeedbackDto::from(&item))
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
        user: workspace.git.user(),
    })
}

const SHOW_FALLBACK: std::time::Duration = std::time::Duration::from_secs(3);

fn show_window_eventually(handle: tauri::AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(SHOW_FALLBACK);
        if let Some(window) = handle.get_webview_window("main") {
            let _ = window.show();
        }
    });
}

fn session_store(workspace: &WorkspaceState) -> MarkdownStore {
    MarkdownStore::new(workspace.root.clone())
}

#[tauri::command]
fn list_sessions(project: String, state: State<'_, AppState>) -> Result<Vec<SessionDto>, String> {
    with_workspace(&state, |workspace| {
        sessions::list_sessions(&workspace.folio, &session_store(workspace), &project)
    })
}

#[tauri::command]
fn show_session(
    project: String,
    reference: String,
    state: State<'_, AppState>,
) -> Result<SessionDetailDto, String> {
    with_workspace(&state, |workspace| {
        sessions::show_session(
            &workspace.folio,
            &session_store(workspace),
            &project,
            &reference,
        )
    })
}

#[tauri::command]
fn attach_session(
    project: String,
    reference: String,
    ticket: String,
    state: State<'_, AppState>,
) -> Result<SessionDto, String> {
    state.write(|workspace| {
        sessions::attach_session(
            &workspace.folio,
            &session_store(workspace),
            &project,
            &reference,
            &ticket,
        )
    })
}

#[tauri::command]
fn summarize_session(
    project: String,
    reference: String,
    state: State<'_, AppState>,
) -> Result<EntryDto, String> {
    state
        .write(|workspace| {
            sessions::summarize_session(
                &workspace.folio,
                &session_store(workspace),
                &project,
                &reference,
            )
        })
        .map(|entry| EntryDto::from(&entry))
}

#[tauri::command]
fn list_flags(project: String, state: State<'_, AppState>) -> Result<Vec<flags::FlagDto>, String> {
    with_workspace(&state, |workspace| {
        flags::list_flags(&workspace.folio, &session_store(workspace), &project)
    })
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle();
            let app_menu = Submenu::with_items(
                handle,
                "Folio",
                true,
                &[
                    &PredefinedMenuItem::about(handle, None, None)?,
                    &PredefinedMenuItem::separator(handle)?,
                    &PredefinedMenuItem::hide(handle, None)?,
                    &PredefinedMenuItem::hide_others(handle, None)?,
                    &PredefinedMenuItem::separator(handle)?,
                    &PredefinedMenuItem::quit(handle, None)?,
                ],
            )?;
            let edit_menu = Submenu::with_items(
                handle,
                "Edit",
                true,
                &[
                    &PredefinedMenuItem::undo(handle, None)?,
                    &PredefinedMenuItem::redo(handle, None)?,
                    &PredefinedMenuItem::separator(handle)?,
                    &PredefinedMenuItem::cut(handle, None)?,
                    &PredefinedMenuItem::copy(handle, None)?,
                    &PredefinedMenuItem::paste(handle, None)?,
                    &PredefinedMenuItem::select_all(handle, None)?,
                ],
            )?;
            let window_menu = Submenu::with_items(
                handle,
                "Window",
                true,
                &[
                    &PredefinedMenuItem::minimize(handle, None)?,
                    &PredefinedMenuItem::close_window(handle, None)?,
                ],
            )?;
            app.set_menu(Menu::with_items(
                handle,
                &[&app_menu, &edit_menu, &window_menu],
            )?)?;
            std::thread::spawn(verify::search_path);
            show_window_eventually(handle.clone());
            listen_for_checks(handle);
            Ok(())
        })
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            open_workspace,
            create_workspace,
            workspace_status,
            list_projects,
            create_project,
            rename_project,
            describe_project,
            archive_project,
            list_tickets,
            show_ticket,
            create_ticket,
            edit_ticket,
            set_ticket_status,
            resolve_ticket,
            list_entries,
            show_entry,
            create_entry,
            save_entry,
            list_plans,
            show_plan,
            list_ticket_events,
            list_interviews,
            show_interview,
            answer_interview_question,
            skip_interview_question,
            complete_interview,
            finish_interview,
            verify_available,
            list_runs,
            waiting_reviews,
            run_verify,
            sync_status,
            sync_init,
            sync_pull,
            sync_commit,
            sync_push,
            sync_auto,
            create_plan,
            update_plan,
            create_knowledge,
            update_knowledge,
            set_decision_status,
            revise_decision,
            list_decisions,
            show_decision,
            decision_versions,
            list_knowledge,
            show_knowledge,
            search,
            list_feedback,
            show_feedback,
            list_flags,
            list_sessions,
            show_session,
            attach_session,
            summarize_session,
            resolve_feedback,
            link_feedback,
            reopen_feedback,
            dismiss_feedback
        ])
        .run(tauri::generate_context!())
        .expect("error while running folio");
}
