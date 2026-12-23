use std::thread;
use std::time::{Duration, Instant};

use folio_adapter_markdown::FileLock;
use folio_application::ports::WorkspaceLock;

#[test]
fn excludes_concurrent_writers() {
    let directory = tempfile::tempdir().unwrap();
    let lock = FileLock::new(directory.path()).waiting(Duration::from_millis(200));
    let first = lock.acquire().unwrap();
    let start = Instant::now();
    let error = lock.acquire().err().unwrap();
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert!(error.to_string().contains("workspace is locked"), "{error}");
    drop(first);
    assert!(lock.acquire().is_ok());
    assert!(directory.path().join(".folio/lock").exists());
}

#[test]
fn waits_for_the_other_writer() {
    let directory = tempfile::tempdir().unwrap();
    let lock = FileLock::new(directory.path()).waiting(Duration::from_secs(30));
    let first = lock.acquire().unwrap();
    let holder = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        drop(first);
    });
    assert!(lock.acquire().is_ok());
    holder.join().unwrap();
}
