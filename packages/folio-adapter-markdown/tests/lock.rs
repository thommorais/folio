use folio_adapter_markdown::FileLock;
use folio_application::ports::WorkspaceLock;

#[test]
fn excludes_concurrent_writers() {
    let directory = tempfile::tempdir().unwrap();
    let lock = FileLock::new(directory.path());
    let first = lock.acquire().unwrap();
    assert!(lock.acquire().is_err());
    drop(first);
    assert!(lock.acquire().is_ok());
    assert!(directory.path().join(".folio/lock").exists());
}
