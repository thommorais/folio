use chrono::{DateTime, Utc};
use folio_application::ports::SessionStore;
use folio_domain::flags::{Flag, FlagLimits};
use serde::Serialize;
use tauri::State;

use crate::state::AppState;
use crate::{session_store, with_workspace};

#[derive(Serialize)]
pub struct FlagDto {
    pub kind: &'static str,
    pub record: &'static str,
    pub id: String,
    pub slug: String,
    pub title: String,
    pub reason: String,
    pub at: DateTime<Utc>,
}

impl From<Flag> for FlagDto {
    fn from(flag: Flag) -> Self {
        Self {
            kind: flag.kind.as_str(),
            record: flag.record,
            id: flag.id,
            slug: flag.slug,
            title: flag.title,
            reason: flag.reason,
            at: flag.at,
        }
    }
}

#[tauri::command]
pub fn list_flags(project: String, state: State<'_, AppState>) -> Result<Vec<FlagDto>, String> {
    with_workspace(&state, |workspace| {
        let found = workspace.folio.project_ref(&project)?;
        let sessions = SessionStore::list(&session_store(workspace), &found.id)?;
        let flags = workspace
            .folio
            .flags(&project, &sessions, FlagLimits::default())?;
        Ok(flags.into_iter().map(FlagDto::from).collect())
    })
}
