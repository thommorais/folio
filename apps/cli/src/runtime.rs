use std::path::PathBuf;

use folio_adapter_markdown::FileLock;
use folio_application::Folio;
use folio_application::ports::{LockGuard, WorkspaceLock};

pub fn lock(root: PathBuf) -> folio_domain::DomainResult<Box<dyn LockGuard>> {
    FileLock::new(root).acquire()
}

pub fn lock_within(
    root: PathBuf,
    wait: std::time::Duration,
) -> folio_domain::DomainResult<Box<dyn LockGuard>> {
    FileLock::new(root).waiting(wait).acquire()
}

pub fn build(root: PathBuf) -> Folio {
    folio_bootstrap::open(root, "cli")
}
