use chrono::{DateTime, Utc};
use folio_application::Folio;
use folio_application::ports::SessionStore;
use folio_domain::DomainResult;
use folio_domain::flags::{Flag, FlagLimits};
use serde::Serialize;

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

pub fn list_flags(
    folio: &Folio,
    store: &dyn SessionStore,
    project: &str,
) -> DomainResult<Vec<FlagDto>> {
    let found = folio.project_ref(project)?;
    let sessions = store.list(&found.id)?;
    Ok(folio
        .flags(project, &sessions, FlagLimits::default())?
        .into_iter()
        .map(FlagDto::from)
        .collect())
}
