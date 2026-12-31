use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use folio_adapter_git::GitSync;
use folio_adapter_markdown::{FileLock, MarkdownStore};
use folio_application::Folio;
use folio_application::ports::{
    ClaimStore, Clock, DecisionStore, EntryStore, FeedbackStore, IdSource, InterviewEventStore,
    InterviewStore, KnowledgeStore, PlanStore, ProjectStore, RelationStore, SessionBlobStore, SessionEventStore,
    SessionStore, SyncReport, TicketEventStore, TicketStore, WorkspaceLock, WorkspaceStore,
};
use folio_domain::{DomainError, DomainResult, Id};

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct UlidSource;

impl IdSource for UlidSource {
    fn next(&self) -> Id {
        Id::new(ulid::Ulid::new().to_string())
    }
}

pub struct WorkspaceState {
    pub root: PathBuf,
    pub folio: Folio,
    pub git: GitSync,
}

#[derive(Default)]
pub struct AppState {
    pub workspace: Mutex<Option<WorkspaceState>>,
    pub index: Mutex<Option<folio_search::SearchIndex>>,
    pub verify: Mutex<Option<crate::verify::VerifyRun>>,
    pub feed: Arc<crate::feed::Feed>,
}

impl WorkspaceState {
    pub fn sync(&self) -> LockedSync {
        LockedSync {
            git: self.git.clone(),
            lock: FileLock::new(self.root.clone()),
        }
    }
}

pub struct LockedSync {
    git: GitSync,
    lock: FileLock,
}

impl LockedSync {
    pub fn run(
        &self,
        action: impl FnOnce(&GitSync) -> DomainResult<SyncReport>,
    ) -> DomainResult<SyncReport> {
        let _lock = self.lock.acquire()?;
        action(&self.git)
    }
}

impl AppState {
    fn root(&self) -> Result<PathBuf, String> {
        let guard = self.workspace.lock().map_err(|error| error.to_string())?;
        guard
            .as_ref()
            .map(|workspace| workspace.root.clone())
            .ok_or_else(|| "open a workspace first".to_string())
    }

    pub fn write<T>(
        &self,
        change: impl FnOnce(&WorkspaceState) -> DomainResult<T>,
    ) -> Result<T, String> {
        let root = self.root()?;
        let _lock = FileLock::new(root.clone())
            .acquire()
            .map_err(|error| error.to_string())?;
        let guard = self.workspace.lock().map_err(|error| error.to_string())?;
        let workspace = guard
            .as_ref()
            .filter(|workspace| workspace.root == root)
            .ok_or_else(|| {
                "another workspace was opened before the change was saved".to_string()
            })?;
        change(workspace).map_err(|error| error.to_string())
    }
}

pub fn build(root: PathBuf) -> Folio {
    let actor = folio_adapter_git::GitSync::new(&root).user();
    let store = Arc::new(MarkdownStore::new(root));
    let projects: Arc<dyn ProjectStore> = store.clone();
    let tickets: Arc<dyn TicketStore> = store.clone();
    let ticket_events: Arc<dyn TicketEventStore> = store.clone();
    let claims: Arc<dyn ClaimStore> = store.clone();
    let plans: Arc<dyn PlanStore> = store.clone();
    let entries: Arc<dyn EntryStore> = store.clone();
    let decisions: Arc<dyn DecisionStore> = store.clone();
    let interviews: Arc<dyn InterviewStore> = store.clone();
    let interview_events: Arc<dyn InterviewEventStore> = store.clone();
    let feedback: Arc<dyn FeedbackStore> = store.clone();
    let knowledge: Arc<dyn KnowledgeStore> = store.clone();
    let relations: Arc<dyn RelationStore> = store.clone();
    let sessions: Arc<dyn SessionStore> = store.clone();
    let session_events: Arc<dyn SessionEventStore> = store.clone();
    let blobs: Arc<dyn SessionBlobStore> = store.clone();
    let workspace: Arc<dyn WorkspaceStore> = store;
    Folio::new(
        projects,
        tickets,
        ticket_events,
        claims,
        plans,
        entries,
        decisions,
        interviews,
        interview_events,
        feedback,
        knowledge,
        relations,
        sessions,
        session_events,
        blobs,
        workspace,
        Arc::new(SystemClock),
        Arc::new(UlidSource),
    )
    .with_actor(actor)
    .with_source("desktop")
}

pub fn workspace_path(input: &str, home: Option<&Path>) -> PathBuf {
    match (input.strip_prefix('~'), home) {
        (Some(""), Some(home)) => home.to_path_buf(),
        (Some(rest), Some(home)) if rest.starts_with('/') => home.join(&rest[1..]),
        _ => PathBuf::from(input),
    }
}

fn resolve(path: &str) -> Result<PathBuf, DomainError> {
    workspace_path(path, std::env::home_dir().as_deref())
        .canonicalize()
        .map_err(|error| DomainError::NotFound(error.to_string()))
}

pub fn create(path: &str, name: &str) -> Result<WorkspaceState, DomainError> {
    let root = resolve(path)?;
    let folio = build(root.clone());
    folio.init_workspace(name)?;
    Ok(WorkspaceState {
        git: GitSync::new(root.clone()),
        root,
        folio,
    })
}

pub fn open(path: &str) -> Result<WorkspaceState, DomainError> {
    let root = resolve(path)?;
    if !root.join("folio.toml").exists() {
        return Err(DomainError::NotFound("folio.toml".to_string()));
    }
    let folio = build(root.clone());
    folio.workspace_info()?;
    Ok(WorkspaceState {
        git: GitSync::new(root.clone()),
        root,
        folio,
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use std::sync::Mutex;
    use std::thread;
    use std::time::Duration;

    use folio_adapter_markdown::FileLock;
    use folio_application::ports::{SyncPort, WorkspaceLock};

    use super::{AppState, create, open, workspace_path};

    const HOME: &str = "/Users/someone";

    #[test]
    fn expands_the_home_folder() {
        assert_eq!(
            workspace_path("~", Some(Path::new(HOME))),
            PathBuf::from(HOME)
        );
        assert_eq!(
            workspace_path("~/notes/folio", Some(Path::new(HOME))),
            PathBuf::from("/Users/someone/notes/folio")
        );
    }

    #[test]
    fn keeps_other_paths() {
        assert_eq!(
            workspace_path("/srv/folio", Some(Path::new(HOME))),
            PathBuf::from("/srv/folio")
        );
        assert_eq!(
            workspace_path("~other/folio", Some(Path::new(HOME))),
            PathBuf::from("~other/folio")
        );
        assert_eq!(
            workspace_path("notes/~/folio", Some(Path::new(HOME))),
            PathBuf::from("notes/~/folio")
        );
    }

    #[test]
    fn keeps_the_tilde_without_a_home_folder() {
        assert_eq!(workspace_path("~/notes", None), PathBuf::from("~/notes"));
    }

    #[test]
    fn creates_a_workspace_in_a_folder_without_one() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().to_str().unwrap();

        let workspace = create(path, "acme").unwrap();

        assert!(folder.path().join("folio.toml").exists());
        assert_eq!(workspace.folio.workspace_info().unwrap().name, "acme");
        assert!(open(path).is_ok());
    }

    #[test]
    fn keeps_an_existing_workspace() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().to_str().unwrap();
        create(path, "first").unwrap();

        let workspace = create(path, "second").unwrap();

        assert_eq!(workspace.folio.workspace_info().unwrap().name, "first");
    }

    #[test]
    fn reports_a_folder_that_is_not_a_git_repository() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = create(folder.path().to_str().unwrap(), "acme").unwrap();

        let status = workspace.git.status().unwrap();

        assert!(!status.is_repo);
        assert!(!status.dirty);
    }

    #[test]
    fn refuses_a_folder_that_does_not_exist() {
        let folder = tempfile::tempdir().unwrap();
        let missing = folder.path().join("missing");

        assert!(create(missing.to_str().unwrap(), "acme").is_err());
    }

    #[test]
    fn a_write_waits_for_another_process_and_reads_continue() {
        let folder = tempfile::tempdir().unwrap();
        let state = AppState {
            workspace: Mutex::new(Some(
                create(folder.path().to_str().unwrap(), "acme").unwrap(),
            )),
            ..AppState::default()
        };
        let projects = || {
            let guard = state.workspace.try_lock().unwrap();
            guard.as_ref().unwrap().folio.list_projects().unwrap().len()
        };
        let held = FileLock::new(
            state
                .workspace
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .root
                .clone(),
        )
        .acquire()
        .unwrap();

        thread::scope(|scope| {
            let write = scope.spawn(|| {
                state.write(|workspace| {
                    crate::edits::create_project(&workspace.folio, "Demo").map(|_| ())
                })
            });
            thread::sleep(Duration::from_millis(400));
            assert_eq!(projects(), 0);
            drop(held);
            assert_eq!(write.join().unwrap(), Ok(()));
        });

        assert_eq!(projects(), 1);
    }

    #[test]
    fn a_write_needs_an_open_workspace() {
        let error = AppState::default().write(|_| Ok(())).unwrap_err();

        assert_eq!(error, "open a workspace first");
    }
}
