use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use folio_adapter_markdown::MarkdownStore;
use folio_application::ports::WorkspaceStore;

#[test]
fn the_revision_follows_the_record_files() {
    let folder = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(folder.path());
    store.init("test").unwrap();
    let project = folder.path().join("projects/target");
    fs::create_dir_all(&project).unwrap();
    let path = project.join("ticket.md");
    let write = |text: &str, seconds: u64| {
        fs::write(&path, text).unwrap();
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
        let file = File::options().write(true).open(&path).unwrap();
        file.set_modified(time).unwrap();
        store.revision().unwrap()
    };

    let empty = store.revision().unwrap();
    let first = write("one", 1_000);
    assert_ne!(first, empty);
    assert_eq!(store.revision().unwrap(), first);
    assert_ne!(write("one", 2_000), first);
    assert_ne!(write("three", 1_000), first);
    assert_eq!(write("one", 1_000), first);

    fs::remove_file(&path).unwrap();
    assert_eq!(store.revision().unwrap(), empty);
    fs::write(folder.path().join("knowledge/note.md"), "note").unwrap();
    assert_ne!(store.revision().unwrap(), empty);
}

#[test]
fn the_revision_ignores_files_that_are_not_records() {
    let folder = tempfile::tempdir().unwrap();
    let store = MarkdownStore::new(folder.path());
    store.init("test").unwrap();
    let before = store.revision().unwrap();

    for path in [
        ".folio/claims.json",
        ".git/index",
        "projects/.ticket.md.tmp-1",
    ] {
        let path = folder.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "x").unwrap();
    }

    assert_eq!(store.revision().unwrap(), before);
}
