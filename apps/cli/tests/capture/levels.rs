use crate::support::{folio, level, transcript, workspace};

#[test]
fn a_session_states_how_much_of_it_was_captured() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    let path = transcript(&source, "abc");

    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "imported");

    folio(
        &root,
        &["capture", "watch", "--once", path.to_str().unwrap()],
    );
    assert_eq!(level(&root, "abc"), "live");

    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "live");

    folio(
        &root,
        &["project", "update", "acme-web", "--capture", "metadata"],
    );
    folio(&root, &["capture", "import", source.to_str().unwrap()]);
    assert_eq!(level(&root, "abc"), "none");
}

#[test]
fn watching_an_old_transcript_counts_as_an_import() {
    let directory = workspace();
    let root = directory.path().join("workspace");
    let source = directory.path().join("claude");
    let path = transcript(&source, "old");
    let yesterday = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(yesterday)
        .unwrap();

    folio(
        &root,
        &["capture", "watch", "--once", path.to_str().unwrap()],
    );

    assert_eq!(level(&root, "old"), "imported");
}
