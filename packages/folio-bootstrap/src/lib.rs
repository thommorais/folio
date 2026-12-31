use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use folio_adapter_git::GitSync;
use folio_adapter_markdown::MarkdownStore;
use folio_application::Folio;
use folio_application::ports::{Clock, IdSource};
use folio_domain::Id;

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

struct UlidSource;

impl IdSource for UlidSource {
    fn next(&self) -> Id {
        Id::new(ulid::Ulid::new().to_string())
    }
}

pub fn open(root: PathBuf, source: &str) -> Folio {
    let actor = GitSync::new(&root).user();
    Folio::new(
        Arc::new(MarkdownStore::new(root)),
        Arc::new(SystemClock),
        Arc::new(UlidSource),
    )
    .with_actor(actor)
    .with_source(source)
}
