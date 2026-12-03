use std::fs::{self, File, OpenOptions};
use std::path::PathBuf;

use folio_application::ports::{LockGuard, WorkspaceLock};
use folio_domain::{DomainError, DomainResult};
use fs2::FileExt;

#[derive(Clone, Debug)]
pub struct FileLock {
    root: PathBuf,
}

impl FileLock {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl WorkspaceLock for FileLock {
    fn acquire(&self) -> DomainResult<Box<dyn LockGuard>> {
        let directory = self.root.join(".folio");
        fs::create_dir_all(&directory).map_err(io_error)?;
        let ignore = directory.join(".gitignore");
        if !ignore.exists() {
            fs::write(&ignore, "*\n").map_err(io_error)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join("lock"))
            .map_err(io_error)?;
        match FileExt::try_lock_exclusive(&file) {
            Ok(()) => Ok(Box::new(Guard { file })),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Err(
                DomainError::Conflict("workspace is locked by another process".to_string()),
            ),
            Err(error) => Err(io_error(error)),
        }
    }
}

struct Guard {
    file: File,
}

impl LockGuard for Guard {
    fn release(&self) {
        let _ = FileExt::unlock(&self.file);
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.file);
    }
}

fn io_error(error: std::io::Error) -> DomainError {
    DomainError::Storage(error.to_string())
}
