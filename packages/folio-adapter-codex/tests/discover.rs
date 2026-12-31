use std::fs::File;
use std::time::{Duration, SystemTime};

use folio_adapter_codex::CodexSource;
use folio_application::capture::CaptureSource;

#[test]
fn each_discovery_reads_when_the_transcript_last_changed() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("abc.jsonl");
    std::fs::write(&path, r#"{"type":"session_meta","payload":{"id":"abc"}}"#).unwrap();
    let file = File::options().write(true).open(&path).unwrap();
    let start = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    for changed in [start, start + Duration::from_secs(90)] {
        file.set_modified(changed).unwrap();
        for root in [folder.path(), path.as_path()] {
            let found = CodexSource.discover(&[root.to_path_buf()]).unwrap();
            assert_eq!(found[0].modified_at, Some(changed.into()));
        }
    }
}
