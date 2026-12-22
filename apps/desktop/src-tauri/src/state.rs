use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use folio_adapter_git::GitSync;
use folio_adapter_markdown::MarkdownStore;
use folio_application::Folio;
use folio_application::ports::{
    ClaimStore, Clock, DecisionStore, EntryStore, FeedbackStore, IdSource, InterviewEventStore,
    InterviewStore, KnowledgeStore, PlanStore, ProjectStore, TicketEventStore, TicketStore,
    WorkspaceStore,
};
use folio_domain::{DomainError, Id};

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

pub fn build(root: PathBuf) -> Folio {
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
        workspace,
        Arc::new(SystemClock),
        Arc::new(UlidSource),
    )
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

    use folio_application::ports::SyncPort;

    use super::{create, open, workspace_path};

    const HOME: &str = "/Users/someone";

    #[test]
    fn expands_the_home_folder() {
        assert_eq!(workspace_path("~", Some(Path::new(HOME))), PathBuf::from(HOME));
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
}
