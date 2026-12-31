use std::io;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{self, Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::capture::{self, Capture};

pub const MAX_LINES: usize = 80;
pub const MAX_BYTES: usize = 8 << 10;

const WAIT_DELAY: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(10);

#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone)]
pub struct Command {
    pub argv: Vec<String>,
    pub dir: PathBuf,
    pub timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub command: String,
    pub exit_code: i32,
    pub not_started: bool,
    pub duration: Duration,
    pub output: String,
    pub complete: String,
    pub left_out: usize,
    pub timed_out: bool,
}

pub fn run(c: &Command, cancel: &Cancel) -> Outcome {
    let start = Instant::now();
    let mut outcome = Outcome {
        command: display(&c.argv),
        exit_code: 0,
        not_started: false,
        duration: Duration::ZERO,
        output: String::new(),
        complete: String::new(),
        left_out: 0,
        timed_out: false,
    };
    let finish = |mut outcome: Outcome, output: String| {
        outcome.duration = start.elapsed();
        outcome.complete = output;
        outcome.output = trim(&outcome.complete, MAX_LINES, MAX_BYTES);
        outcome
    };
    let Some(program) = c.argv.first() else {
        outcome.exit_code = 126;
        outcome.not_started = true;
        return finish(outcome, "no command to run".into());
    };
    let (child, reader) = match spawn(program, c) {
        Ok(spawned) => spawned,
        Err(err) if err.kind() == io::ErrorKind::NotFound && c.dir.is_dir() => {
            outcome.exit_code = 127;
            outcome.not_started = true;
            return finish(outcome, format!("command not found: {program}"));
        }
        Err(err) => {
            outcome.exit_code = 126;
            outcome.not_started = true;
            return finish(outcome, err.to_string());
        }
    };
    let (buffer, done) = collect(reader);
    let status = wait(child, c.timeout, cancel, &mut outcome.timed_out);
    let _ = done.recv_timeout(WAIT_DELAY);
    let captured = std::mem::take(&mut *buffer.lock().unwrap());
    outcome.left_out = captured.left_out();
    let mut output = captured.text();
    drop(captured);
    outcome.exit_code = match status {
        _ if outcome.timed_out => {
            output.push_str(&format!("\ntimed out after {}", go_duration(c.timeout)));
            124
        }
        Ok(status) => status.code().unwrap_or_else(|| {
            if cancel.is_cancelled() {
                output.push_str("\nthe run was interrupted");
            }
            -1
        }),
        Err(err) => {
            output.push_str(&err.to_string());
            126
        }
    };
    finish(outcome, output)
}

fn spawn(program: &str, c: &Command) -> io::Result<(Child, io::PipeReader)> {
    let (reader, writer) = io::pipe()?;
    let mut command = process::Command::new(program);
    command
        .args(&c.argv[1..])
        .current_dir(&c.dir)
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer)
        .process_group(0);
    let child = command.spawn()?;
    drop(command);
    Ok((child, reader))
}

pub(crate) fn collect(reader: io::PipeReader) -> (Arc<Mutex<Capture>>, mpsc::Receiver<()>) {
    let buffer = Arc::new(Mutex::new(Capture::default()));
    let (sender, receiver) = mpsc::channel();
    let shared = Arc::clone(&buffer);
    thread::spawn(move || {
        capture::read(reader, |part| shared.lock().unwrap().push(part));
        let _ = sender.send(());
    });
    (buffer, receiver)
}

fn wait(
    mut child: Child,
    timeout: Duration,
    cancel: &Cancel,
    timed_out: &mut bool,
) -> io::Result<process::ExitStatus> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        let expired = !timeout.is_zero() && start.elapsed() >= timeout;
        if expired || cancel.is_cancelled() {
            *timed_out = expired;
            kill_group(&child);
            return child.wait();
        }
        thread::sleep(POLL);
    }
}

pub(crate) fn kill_group(child: &Child) {
    let Ok(pid) = i32::try_from(child.id()) else {
        return;
    };
    unsafe {
        libc::kill(-pid, libc::SIGKILL);
    }
}

pub fn display(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| {
            if arg.is_empty() || arg.chars().any(|c| " \t\n\"'$&|;<>()*?`\\".contains(c)) {
                quote(arg)
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn quote(arg: &str) -> String {
    let mut out = String::from('"');
    for c in arg.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn trim(text: &str, max_lines: usize, max_bytes: usize) -> String {
    let text = text.trim_end_matches('\n');
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = if lines.len() > max_lines {
        let omitted = lines.len() - max_lines;
        format!("… {omitted} lines omitted\n{}", lines[omitted..].join("\n"))
    } else {
        text.to_string()
    };
    if out.len() > max_bytes {
        let mut cut = out.len() - max_bytes;
        while !out.is_char_boundary(cut) {
            cut += 1;
        }
        out = format!(
            "… output cut to the last {max_bytes} bytes\n{}",
            &out[cut..]
        );
    }
    out
}

pub fn go_duration(d: Duration) -> String {
    let ns = d.as_nanos();
    match ns {
        0 => "0s".into(),
        1..1_000 => format!("{ns}ns"),
        1_000..1_000_000 => format!("{}µs", decimal(ns, 1_000)),
        1_000_000..1_000_000_000 => format!("{}ms", decimal(ns, 1_000_000)),
        _ => {
            let total = ns / 1_000_000_000;
            let (hours, minutes) = (total / 3600, total / 60 % 60);
            let mut out = String::new();
            if hours > 0 {
                out.push_str(&format!("{hours}h"));
            }
            if hours > 0 || minutes > 0 {
                out.push_str(&format!("{minutes}m"));
            }
            out.push_str(&format!("{}s", decimal(ns % 60_000_000_000, 1_000_000_000)));
            out
        }
    }
}

fn decimal(value: u128, unit: u128) -> String {
    let (whole, rest) = (value / unit, value % unit);
    if rest == 0 {
        return whole.to_string();
    }
    let width = unit.ilog10() as usize;
    let fraction = format!("{rest:0width$}");
    format!("{whole}.{}", fraction.trim_end_matches('0'))
}
