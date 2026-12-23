use std::fs::{self, File, OpenOptions};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use folio_application::ports::{LockGuard, WorkspaceLock};
use folio_domain::{DomainError, DomainResult};
use fs2::FileExt;

const WAIT: Duration = Duration::from_secs(15);
const RETRY: Duration = Duration::from_millis(50);

#[derive(Clone, Debug)]
pub struct FileLock {
    root: PathBuf,
    wait: Duration,
}

impl FileLock {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            wait: WAIT,
        }
    }

    pub fn waiting(self, wait: Duration) -> Self {
        Self { wait, ..self }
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
        let deadline = Instant::now() + self.wait;
        loop {
            match FileExt::try_lock_exclusive(&file) {
                Ok(()) => return Ok(Box::new(Guard { file })),
                Err(error) if error.kind() != std::io::ErrorKind::WouldBlock => {
                    return Err(io_error(error));
                }
                Err(_) if Instant::now() >= deadline => {
                    return Err(DomainError::Conflict(
                        "workspace is locked by another process; run the command again".to_string(),
                    ));
                }
                Err(_) => thread::sleep(RETRY),
            }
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
