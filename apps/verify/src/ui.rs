use std::fs;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use verify_events::{Check, Status};

use crate::capture::{self, Capture, MAX_LOG, shorten};
use crate::runner::{
    Cancel, MAX_BYTES, MAX_LINES, collect, display, go_duration, kill_group, trim,
};

pub const PLAYWRIGHT_VERSION: &str = "1.64.1";

const CAPTURE_SCRIPT: &str = include_str!("ui/capture.cjs");
const POLL: Duration = Duration::from_millis(250);
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);
const WAIT_DELAY: Duration = Duration::from_secs(2);

#[derive(Debug, Clone)]
pub struct CaptureRequest {
    pub repo: PathBuf,
    pub url: String,
    pub screenshot: PathBuf,
    pub timeout: Duration,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Page {
    pub status: i64,
    pub title: String,
    pub errors: Vec<String>,
    pub console: Vec<String>,
    pub error: String,
    pub omitted: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CaptureError {
    #[error("{0}")]
    Unavailable(String),
    #[error("{0}")]
    Failed(String),
}

pub trait Browser: Sync {
    fn capture(&self, req: &CaptureRequest, cancel: &Cancel) -> Result<Page, CaptureError>;
}

pub struct Options<'a> {
    pub repo: PathBuf,
    pub dev_server: Vec<String>,
    pub url: String,
    pub screenshot: PathBuf,
    pub timeout: Duration,
    pub browser: &'a dyn Browser,
}

pub fn run(o: &Options, cancel: &Cancel) -> Check {
    let start = Instant::now();
    let mut check = Check {
        name: "ui".into(),
        command: display(&o.dev_server),
        ..Check::default()
    };
    let mut log: Vec<String> = Vec::new();
    let finish = |mut check: Check, log: Vec<String>, status: Status| {
        check.status = status;
        check.duration_ms = i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX);
        let complete = log.join("\n");
        check.output = trim(&complete, MAX_LINES, MAX_BYTES);
        check.output_cut = check.output != complete.trim_end_matches('\n');
        if status == Status::Fail {
            check.log = shorten(complete, MAX_LOG);
        }
        check
    };

    let _server = if answers(&o.url) {
        check.reason = format!(
            "a server already answers at {}, so the dev server did not start",
            o.url
        );
        None
    } else {
        match start_server(o, cancel) {
            Ok(server) => Some(server),
            Err((message, server)) => {
                log.push(message);
                if let Some(server) = server {
                    log.push(server.stop());
                }
                return finish(check, log, Status::Fail);
            }
        }
    };

    if let Some(folder) = o.screenshot.parent()
        && let Err(err) = fs::create_dir_all(folder)
    {
        log.push(err.to_string());
        return finish(check, log, Status::Fail);
    }
    let request = CaptureRequest {
        repo: o.repo.clone(),
        url: o.url.clone(),
        screenshot: o.screenshot.clone(),
        timeout: o.timeout,
    };
    let page = match o.browser.capture(&request, cancel) {
        Ok(page) => page,
        Err(CaptureError::Unavailable(reason)) => {
            check.reason = reason;
            return finish(check, log, Status::Skipped);
        }
        Err(CaptureError::Failed(message)) => {
            log.push(message);
            return finish(check, log, Status::Fail);
        }
    };

    let mut failed = if page.error.is_empty() {
        log.push(format!("GET {} answered {}", o.url, page.status));
        page.status >= 400 || page.status == 0
    } else {
        log.push(format!("GET {} failed: {}", o.url, page.error));
        true
    };
    for error in &page.errors {
        log.push(format!("uncaught: {error}"));
        failed = true;
    }
    for error in &page.console {
        log.push(format!("console.error: {error}"));
    }
    if page.omitted > 0 {
        log.push(format!("{} more browser errors are left out", page.omitted));
    }
    if o.screenshot.exists() {
        log.push(format!("screenshot: {}", o.screenshot.display()));
    }
    finish(check, log, if failed { Status::Fail } else { Status::Pass })
}

pub fn screenshot_path(cache_dir: &Path, repo: &str, at: DateTime<Utc>) -> PathBuf {
    let sum = Sha256::digest(repo.as_bytes());
    let short: String = sum[..4].iter().map(|b| format!("{b:02x}")).collect();
    let base = repo
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(repo);
    cache_dir
        .join("folio-verify")
        .join("screenshots")
        .join(format!("{base}-{short}"))
        .join(format!("{}.png", at.format("%Y%m%d-%H%M%S")))
}

struct Target {
    host: String,
    port: u16,
    path: String,
    tls: bool,
}

fn parse(url: &str) -> Option<Target> {
    let (tls, rest) = if let Some(rest) = url.strip_prefix("http://") {
        (false, rest)
    } else {
        (true, url.strip_prefix("https://")?)
    };
    let (authority, path) = match rest.find(['/', '?', '#']) {
        Some(at) if rest[at..].starts_with('/') => (&rest[..at], &rest[at..]),
        Some(at) => (&rest[..at], "/"),
        None => (rest, "/"),
    };
    let path = path.split('#').next().unwrap_or("/");
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    let default = if tls { 443 } else { 80 };
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        match after.strip_prefix(':') {
            Some(port) => (host, port.parse().ok()?),
            None if after.is_empty() => (host, default),
            None => return None,
        }
    } else {
        match authority.rsplit_once(':') {
            Some((host, port)) => (host, port.parse().ok()?),
            None => (authority, default),
        }
    };
    Some(Target {
        host: host.to_string(),
        port,
        path: path.to_string(),
        tls,
    })
}

fn answers(url: &str) -> bool {
    let Some(target) = parse(url) else {
        return false;
    };
    let Ok(addresses) = (target.host.as_str(), target.port).to_socket_addrs() else {
        return false;
    };
    for address in addresses {
        let Ok(mut stream) = TcpStream::connect_timeout(&address, PROBE_TIMEOUT) else {
            continue;
        };
        if target.tls {
            return true;
        }
        let _ = stream.set_read_timeout(Some(PROBE_TIMEOUT));
        let _ = stream.set_write_timeout(Some(PROBE_TIMEOUT));
        let request = format!(
            "GET {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n",
            target.path, target.host
        );
        let mut first = [0u8; 5];
        return stream.write_all(request.as_bytes()).is_ok()
            && stream.read_exact(&mut first).is_ok()
            && first.starts_with(b"HTTP/");
    }
    false
}

struct Server {
    child: Child,
    buffer: Arc<Mutex<Capture>>,
    done: mpsc::Receiver<()>,
    stopped: bool,
}

impl Server {
    fn stop(mut self) -> String {
        self.halt();
        self.buffer
            .lock()
            .unwrap()
            .text()
            .trim_end_matches('\n')
            .to_string()
    }

    fn halt(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        kill_group(&self.child);
        let _ = self.child.wait();
        let _ = self.done.recv_timeout(WAIT_DELAY);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.halt();
    }
}

type StartError = (String, Option<Server>);

fn start_server(o: &Options, cancel: &Cancel) -> Result<Server, StartError> {
    let Some((program, args)) = o.dev_server.split_first() else {
        return Err((
            format!(
                "no server answers at {} and no dev server is configured",
                o.url
            ),
            None,
        ));
    };
    let spawned = io::pipe().and_then(|(reader, writer)| {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&o.repo)
            .stdin(Stdio::null())
            .stdout(writer.try_clone()?)
            .stderr(writer)
            .process_group(0);
        let child = command.spawn()?;
        drop(command);
        Ok((child, reader))
    });
    let (child, reader) =
        spawned.map_err(|err| (format!("the dev server did not start: {err}"), None))?;
    let (buffer, done) = collect(reader);
    let mut server = Server {
        child,
        buffer,
        done,
        stopped: false,
    };
    let start = Instant::now();
    loop {
        if matches!(server.child.try_wait(), Ok(Some(_))) {
            return Err((
                format!("the dev server exited before {} answered", o.url),
                Some(server),
            ));
        }
        if start.elapsed() >= o.timeout {
            return Err((
                format!("{} did not answer within {}", o.url, go_duration(o.timeout)),
                Some(server),
            ));
        }
        if cancel.is_cancelled() {
            return Err(("the run was cancelled".into(), Some(server)));
        }
        thread::sleep(POLL);
        if answers(&o.url) {
            return Ok(server);
        }
    }
}

pub struct Playwright {
    pub tool_dir: PathBuf,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Captured {
    #[serde(flatten)]
    page: Page,
    missing: bool,
    browser: String,
    fatal: String,
}

impl Browser for Playwright {
    fn capture(&self, req: &CaptureRequest, cancel: &Cancel) -> Result<Page, CaptureError> {
        let failed = |err: io::Error| CaptureError::Failed(err.to_string());
        let Some(node) = find("node") else {
            return Err(CaptureError::Unavailable(
                "node is not installed, so the UI check cannot open a browser".into(),
            ));
        };
        fs::create_dir_all(&self.tool_dir).map_err(failed)?;
        let script = self.tool_dir.join("capture.cjs");
        fs::write(&script, CAPTURE_SCRIPT).map_err(failed)?;
        let mut got = self.run(&node, &script, req, cancel)?;
        if got.missing {
            self.install(cancel)?;
            got = self.run(&node, &script, req, cancel)?;
        }
        if got.missing {
            return Err(CaptureError::Unavailable(
                "Playwright is not available after the install".into(),
            ));
        }
        if !got.browser.is_empty() {
            return Err(CaptureError::Unavailable(format!(
                "no Chrome or Playwright Chromium opened: {}. Install Chrome, or run npx playwright install chromium",
                got.browser
            )));
        }
        if !got.fatal.is_empty() {
            return Err(CaptureError::Failed(got.fatal));
        }
        Ok(got.page)
    }
}

impl Playwright {
    fn run(
        &self,
        node: &Path,
        script: &Path,
        req: &CaptureRequest,
        cancel: &Cancel,
    ) -> Result<Captured, CaptureError> {
        let mut command = Command::new(node);
        command
            .arg(script)
            .arg(&req.repo)
            .arg(&req.url)
            .arg(&req.screenshot)
            .arg(req.timeout.as_millis().to_string());
        let (code, stdout, stderr) = output(command, cancel)
            .map_err(|err| CaptureError::Failed(format!("the capture script failed: {err}")))?;
        if code != Some(0) {
            let status = code.map_or("signal".to_string(), |code| format!("exit status {code}"));
            return Err(CaptureError::Failed(format!(
                "the capture script failed: {status}: {}",
                stderr.trim()
            )));
        }
        serde_json::from_str(&stdout).map_err(|err| {
            CaptureError::Failed(format!("the capture script printed no result: {err}"))
        })
    }

    fn install(&self, cancel: &Cancel) -> Result<(), CaptureError> {
        let Some(npm) = find("npm") else {
            return Err(CaptureError::Unavailable(
                "the repo has no Playwright and npm is not installed to add it".into(),
            ));
        };
        let mut command = Command::new(npm);
        command
            .args(["install", "--prefix"])
            .arg(&self.tool_dir)
            .args(["--no-audit", "--no-fund"])
            .arg(format!("playwright-core@{PLAYWRIGHT_VERSION}"));
        let fail = |detail: String| {
            CaptureError::Failed(format!(
                "npm could not install playwright-core@{PLAYWRIGHT_VERSION}: {detail}"
            ))
        };
        let (code, stdout, stderr) =
            output(command, cancel).map_err(|err| fail(err.to_string()))?;
        if code != Some(0) {
            return Err(fail(format!("{stdout}{stderr}").trim().to_string()));
        }
        Ok(())
    }
}

fn output(mut command: Command, cancel: &Cancel) -> io::Result<(Option<i32>, String, String)> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let drain = |pipe: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut capture = Capture::default();
            capture::read(pipe, |part| capture.push(part));
            capture.text()
        })
    };
    let stdout = drain(Box::new(child.stdout.take().expect("stdout is piped")));
    let stderr = drain(Box::new(child.stderr.take().expect("stderr is piped")));
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if cancel.is_cancelled() {
            let _ = child.kill();
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(50));
    };
    Ok((
        status.code(),
        stdout.join().unwrap_or_default(),
        stderr.join().unwrap_or_default(),
    ))
}

fn find(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(program))
        .find(|candidate| {
            use std::os::unix::fs::PermissionsExt;
            fs::metadata(candidate)
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
}
