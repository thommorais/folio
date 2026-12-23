use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

use folio_adapter_markdown::FileLock;
use folio_application::ports::WorkspaceLock;

fn folio(root: &Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_folio"))
        .current_dir(root)
        .env_remove("FOLIO_ROOT")
        .env_remove("FOLIO_PROJECT")
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn a_write_waits_while_another_process_writes() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    assert_eq!(folio(root, &["init"]).0, 0);
    let held = FileLock::new(root).acquire().unwrap();
    let holder = thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        drop(held);
    });
    let (code, stderr) = folio(root, &["project", "create", "Demo"]);
    holder.join().unwrap();
    assert_eq!(code, 0, "{stderr}");
}
