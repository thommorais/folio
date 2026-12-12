use std::fs::File;
use std::io::{self, IsTerminal, Read};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use folio_review::cli::{Env, VerifyError, run};

fn verify(dir: &Path, goal: &str) -> Result<Vec<u8>, VerifyError> {
    let mut command = Command::new("folio-verify");
    command
        .args(["--format", "json", "--no-model"])
        .current_dir(dir);
    if !goal.is_empty() {
        command.args(["--goal", goal]);
    }
    let out = command
        .stdin(Stdio::null())
        .output()
        .map_err(|err| VerifyError::DidNotStart(err.to_string()))?;
    if out.status.code() == Some(2) {
        return Err(VerifyError::CouldNotRun(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    if out.status.code().is_none() {
        return Err(VerifyError::CouldNotRun(out.status.to_string()));
    }
    Ok(out.stdout)
}

fn new_id() -> String {
    let mut bytes = [0u8; 6];
    File::open("/dev/urandom")
        .and_then(|mut random| random.read_exact(&mut bytes))
        .expect("read /dev/urandom");
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("rv_{hex}")
}

fn notify(event: &verify_events::Event) {
    let Ok(path) = verify_events::socket_path() else {
        return;
    };
    let Ok(stream) = UnixStream::connect(path) else {
        return;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = verify_events::Encoder::new(stream).encode(event);
}

fn edit(path: &Path) -> io::Result<()> {
    let editor = ["VISUAL", "EDITOR"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "vi".into());
    let status = Command::new("sh")
        .arg("-c")
        .arg(format!("{editor} \"$1\""))
        .arg("sh")
        .arg(path)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(status.to_string()))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut env = Env {
        tty: io::stdin().is_terminal() && io::stdout().is_terminal(),
        inner: std::env::var("FOLIO_REVIEW_INNER").is_ok_and(|value| value == "1"),
        stdin: Box::new(io::stdin().lock()),
        verify: Box::new(verify),
        new_id: Box::new(new_id),
        notify: Box::new(notify),
        edit: Box::new(edit),
        backend: Box::new(folio_review::llm::Claude::default()),
        copies: dirs::cache_dir().map(|dir| dir.join("folio-review")),
        plugin_dir: dirs::config_dir().map(|dir| dir.join("folio-review").join("plugin")),
        settings: folio_review::setup::settings_path().ok(),
    };
    let code = run(&args, &mut env, &mut io::stdout(), &mut io::stderr());
    std::process::exit(code);
}
