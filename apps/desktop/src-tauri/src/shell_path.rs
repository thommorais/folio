use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const MARKER: &str = "folio-path=";

pub fn find(path: &OsStr, program: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|directory| directory.join(program))
        .find(|candidate| candidate.is_file())
}

pub fn choose(current: OsString, program: &str, shell: &Path, timeout: Duration) -> OsString {
    if find(&current, program).is_some() {
        return current;
    }
    ask(&current, shell, timeout).unwrap_or(current)
}

fn ask(current: &OsStr, shell: &Path, timeout: Duration) -> Option<OsString> {
    let mut child = Command::new(shell)
        .args(["-ilc", &format!("printf '\\n{MARKER}%s\\n' \"$PATH\"")])
        .env("PATH", current)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let answer = BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .find_map(|line| line.strip_prefix(MARKER).map(OsString::from));
        let _ = sender.send(answer);
    });
    let answer = receiver.recv_timeout(timeout).ok().flatten();
    let _ = child.kill();
    let _ = child.wait();
    answer.filter(|path| !path.is_empty())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use super::{choose, find};

    const TOOL: &str = "folio-verify";

    fn script(path: &Path, body: &str) -> PathBuf {
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        path.to_path_buf()
    }

    #[test]
    fn takes_the_path_of_the_login_shell() {
        let folder = tempfile::tempdir().unwrap();
        let tools = folder.path().join("tools");
        fs::create_dir(&tools).unwrap();
        script(&tools.join(TOOL), "");
        let shell = script(
            &folder.path().join("shell"),
            &format!(
                "echo welcome\nPATH=\"{}:$PATH\"\neval \"$2\"\necho bye",
                tools.display()
            ),
        );

        let path = choose(
            OsString::from("/usr/bin:/bin"),
            TOOL,
            &shell,
            Duration::from_secs(10),
        );

        assert_eq!(find(&path, TOOL), Some(tools.join(TOOL)));
        assert!(path.to_str().unwrap().ends_with(":/usr/bin:/bin"));
    }

    #[test]
    fn does_not_start_a_shell_when_the_program_is_found() {
        let folder = tempfile::tempdir().unwrap();
        script(&folder.path().join(TOOL), "");
        let started = folder.path().join("started");
        let shell = script(
            &folder.path().join("shell"),
            &format!("touch {}", started.display()),
        );
        let current = folder.path().as_os_str().to_os_string();

        let path = choose(current.clone(), TOOL, &shell, Duration::from_secs(10));

        assert_eq!(path, current);
        assert!(!started.exists());
    }

    #[test]
    fn keeps_the_current_path_when_the_shell_does_not_answer() {
        let folder = tempfile::tempdir().unwrap();
        let shell = script(&folder.path().join("shell"), "exec sleep 20");
        let current = OsString::from("/usr/bin:/bin");
        let start = Instant::now();

        let path = choose(current.clone(), TOOL, &shell, Duration::from_millis(300));

        assert_eq!(path, current);
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
