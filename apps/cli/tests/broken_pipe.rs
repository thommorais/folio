use std::path::Path;
use std::process::{Command, Output, Stdio};

const STOPPED_BY_PIPE: i32 = 141;

fn command(root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_folio"));
    command
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("FOLIO_PROJECT")
        .env_remove("FOLIO_TICKET");
    command
}

fn ok(root: &Path, args: &[&str]) -> String {
    let output = command(root, args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn closed_pipe() -> Stdio {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    writer.into()
}

fn without_a_reader(root: &Path, args: &[&str]) -> Output {
    command(root, args)
        .stdout(closed_pipe())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
        .wait_with_output()
        .unwrap()
}

fn workspace() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let init = Command::new(env!("CARGO_BIN_EXE_folio"))
        .args(["init", "--path"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(init.status.success());
    ok(directory.path(), &["project", "create", "Acme"]);
    directory
}

#[test]
fn a_closed_output_stops_folio_without_a_message() {
    let directory = workspace();
    let root = directory.path();
    ok(root, &["ticket", "create", "Retry", "-p", "acme"]);

    for args in [
        &["ticket", "list", "-p", "acme"][..],
        &["ticket", "list", "-p", "acme", "--json"],
        &["skills"],
    ] {
        let output = without_a_reader(root, args);

        assert_eq!(String::from_utf8_lossy(&output.stderr), "", "{args:?}");
        assert_eq!(output.status.code(), Some(STOPPED_BY_PIPE), "{args:?}");
    }
}

#[test]
fn a_write_is_saved_when_the_output_is_closed() {
    let directory = workspace();
    let root = directory.path();

    let output = without_a_reader(root, &["ticket", "create", "Retry", "-p", "acme"]);

    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert!(ok(root, &["ticket", "list", "-p", "acme"]).contains("retry"));
}

#[test]
fn a_closed_error_output_keeps_the_exit_code() {
    let directory = workspace();

    let status = command(
        directory.path(),
        &["ticket", "show", "missing", "-p", "acme"],
    )
    .stdout(closed_pipe())
    .stderr(closed_pipe())
    .status()
    .unwrap();

    assert_eq!(status.code(), Some(3));
}
