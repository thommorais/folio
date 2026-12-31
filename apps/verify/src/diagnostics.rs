mod json;

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::{Captures, Regex};
use sha2::{Digest, Sha256};
use verify_events::Diagnostic;

use json::Json;

pub const MAX_BYTES: usize = 8 << 10;
pub const MAX_DIAGNOSTICS: usize = 200;

pub const DETAIL_BYTES: usize = 8 << 10;

const FULL_BYTES: usize = 5 << 10;
const MESSAGE_LINES: usize = 12;
const MESSAGE_BYTES: usize = 1000;
const SHORT_BYTES: usize = 100;
const FALLBACK_ENDS: usize = 10;
const CONTEXT: usize = 3;

macro_rules! regexes {
    ($($name:ident = $pattern:expr;)*) => {
        $(static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());)*
    };
}

regexes! {
    ANSI = r"\x1b\[[0-9;?]*[A-Za-z]";
    CARGO_BLOCK = r"^---- (.+) stdout ----$";
    CARGO_END = r"^(---- .+ stdout ----|failures:|test result: .*)$";
    CARGO_FAILED = r"^test (.+) \.\.\. FAILED$";
    CARGO_PANIC = r"^thread '.*' (?:\(\d+\) )?panicked at (.+):(\d+):(\d+):$";
    RUSTC = r"^error(?:\[([^\]]+)\])?: (.+)$";
    RUSTC_PLACE = r"^\s*--> (.+):(\d+):(\d+)$";
    CLIPPY_LINT = r"clippy::[\w-]+";
    GO_FAIL = r"^(\s*)--- FAIL: (\S+) \(";
    GO_LINE = r"^\s+(\S+\.go):(\d+): (.*)$";
    GO_FRAME = r"^\t(\S+\.go):(\d+)";
    GO_RUNTIME = r"/src/(testing|runtime|time)/|_testmain\.go$";
    GO_PACKAGE = r"^(FAIL|ok  )\t(\S+)\t";
    GO_END = r"^(FAIL|ok)\s|^exit status";
    TSC = r"^(\S.*?)\((\d+),(\d+)\): error (TS\d+): (.*)$";
    TSC_PRETTY = r"^(\S+):(\d+):(\d+) - error (TS\d+): (.*)$";
    TSC_GLOBAL = r"^error (TS\d+): (.*)$";
    VITEST = r"^ FAIL  (?:\|[^|]+\| )?(.+)$";
    VITEST_FRAME = r"^ ❯ (?:.* )?(\S+):(\d+):(\d+)$";
    JEST = r"^  ● (.+)$";
    JEST_END = r"^(  ● .+|Test Suites:.*|(FAIL|PASS) .+)$";
    JEST_FILE = r"^FAIL (\S+)";
    JEST_FRAME = r"^\s+at .*?\(?([^\s(]+):(\d+):(\d+)\)?$";
    CODE_FRAME = r"^\s*>?\s*\d+ \|";
    ESLINT_FILE = r"^(?:/|[A-Za-z]:\\|\.)?\S+\.\w+$";
    ESLINT = r"^\s+(\d+):(\d+)\s+error\s+(.+?)(?:\s{2,}(\S+))?$";
    OXLINT = r"^\s*[×✖x] (\S+\(\S+\)): (.*)$";
    OXLINT_PLACE = r"^\s*[╭,]─?-?\[(.+):(\d+):(\d+)\]";
    LOCATED = r"^(?:vet: )?(\S+?):(\d+):(\d+): (.+)$";
    LOCATED_ERROR = r"^(?:fatal )?error:? (?:(\S+\(\S+\)): )?(.*)$";
    GO_LINTER = r"^(.*) \(([\w-]+)\)$";
    LOOKS_FAILED = r"\w*(Error|Exception|Failure)\b|(?i:\b(error|errors|failed|failure|fatal|panic|panicked|assertion|not ok|cannot|unexpected)\b)|[✗✘✕×]";
    LOOKS_FINE = r"(?i)\b(0|no) (errors?|failed|failures?|failing)\b|\.\.\. ok$|^\s*(✓|✔|ok \d|pass\b)";
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extraction {
    pub diagnostics: Vec<Diagnostic>,
    pub details: Vec<Diagnostic>,
    pub note: String,
    pub rest: Option<String>,
}

struct Log<'a> {
    lines: Vec<&'a str>,
    taken: Vec<bool>,
    found: Vec<Diagnostic>,
}

impl<'a> Log<'a> {
    fn free(&self, i: usize) -> Option<&'a str> {
        (!*self.taken.get(i)?).then(|| self.lines[i])
    }

    fn until(&self, start: usize, stop: impl Fn(&str) -> bool) -> usize {
        (start..self.lines.len())
            .find(|&i| stop(self.lines[i]))
            .unwrap_or(self.lines.len())
    }

    fn add(&mut self, start: usize, end: usize, diagnostic: Diagnostic) {
        self.taken[start..end.min(self.lines.len())].fill(true);
        self.found.push(Diagnostic {
            output_line: start as u32 + 1,
            count: 1,
            ..diagnostic
        });
    }
}

pub fn extract(output: &str) -> Extraction {
    let clean = ANSI.replace_all(output, "");
    let lines: Vec<&str> = clean.lines().map(str::trim_end).collect();
    let mut log = Log {
        taken: vec![false; lines.len()],
        lines,
        found: Vec::new(),
    };
    let mut json = Json::read(&clean, &mut log);
    for parse in [
        cargo_test, vitest, jest, go_test, rustc, tsc, eslint, oxlint, located,
    ] {
        parse(&mut log);
    }
    json.add_failures(&mut log);
    let mut notes = Vec::new();
    if log.found.is_empty() && json.add_warnings(&mut log) {
        notes.push("the output has no error, so these are warnings".to_string());
    }
    if json.incomplete {
        notes.push("the output has JSON that is not complete, so it was not read".to_string());
    }
    if log.found.is_empty() {
        let left_out = fallback(&mut log);
        if log.found.is_empty() {
            notes.push(format!(
                "no line looks like a failure in the {} lines of output",
                log.lines.len()
            ));
            return Extraction {
                diagnostics: Vec::new(),
                details: Vec::new(),
                note: notes.join(". "),
                rest: None,
            };
        }
        notes.push("no known format matched, so these are lines that look like errors".to_string());
        if left_out > 0 {
            notes.push(format!("{left_out} more lines like these are left out"));
        }
    }
    let rest = json.rest(&log.lines);
    log.found.sort_by_key(|d| d.output_line);
    let mut diagnostics = identify(group(log.found));
    let details = diagnostics
        .iter()
        .take(MAX_DIAGNOSTICS)
        .map(|d| Diagnostic {
            message: match head(&d.message, DETAIL_BYTES) {
                all if all.len() == d.message.len() => all.to_string(),
                start => format!("{start}…"),
            },
            ..d.clone()
        })
        .collect();
    let shortened = shorten(&mut diagnostics);
    if diagnostics.len() > MAX_DIAGNOSTICS {
        notes.push(format!(
            "{} more diagnostics are left out",
            diagnostics.len() - MAX_DIAGNOSTICS
        ));
        diagnostics.truncate(MAX_DIAGNOSTICS);
    }
    if shortened > 0 {
        notes.push(format!("{shortened} messages are shortened"));
    }
    Extraction {
        diagnostics,
        details,
        note: notes.join(". "),
        rest,
    }
}

fn group(found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut seen: HashMap<Diagnostic, usize> = HashMap::new();
    let mut out: Vec<Diagnostic> = Vec::new();
    for diagnostic in found {
        let key = Diagnostic {
            output_line: 0,
            ..diagnostic.clone()
        };
        match seen.get(&key) {
            Some(&i) => out[i].count += 1,
            None => {
                seen.insert(key, out.len());
                out.push(diagnostic);
            }
        }
    }
    out
}

fn identify(mut found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for d in &mut found {
        let first = d.message.lines().next().unwrap_or_default();
        let key = [d.parser.as_str(), &d.name, &d.file, first].join("\0");
        let nth = seen.entry(key.clone()).or_default();
        let sum = Sha256::digest(format!("{key}\0{nth}"));
        *nth += 1;
        d.id = sum[..4].iter().map(|byte| format!("{byte:02x}")).collect();
    }
    found
}

fn shorten(found: &mut [Diagnostic]) -> usize {
    let mut used = 0;
    let mut shortened = 0;
    for d in found.iter_mut().take(MAX_DIAGNOSTICS) {
        let mut message = clip(&d.message);
        if used + message.len() > FULL_BYTES {
            message = head(d.message.lines().next().unwrap_or_default(), SHORT_BYTES).into();
        }
        if used + message.len() > MAX_BYTES {
            message.clear();
        }
        used += message.len();
        if message != d.message {
            shortened += 1;
            d.message = message;
        }
    }
    shortened
}

fn clip(message: &str) -> String {
    let lines: Vec<&str> = message.lines().collect();
    let mut kept = 0;
    let mut bytes = 0;
    while kept < lines.len().min(MESSAGE_LINES) && bytes + lines[kept].len() < MESSAGE_BYTES {
        bytes += lines[kept].len() + 1;
        kept += 1;
    }
    if kept == lines.len() {
        return message.to_string();
    }
    if kept == 0 {
        return format!("{}…", head(lines[0], MESSAGE_BYTES));
    }
    format!(
        "{}\n… {} lines cut",
        lines[..kept].join("\n"),
        lines.len() - kept
    )
}

fn head(text: &str, max: usize) -> &str {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn number(captures: &Captures, i: usize) -> u32 {
    captures
        .get(i)
        .and_then(|found| found.as_str().parse().ok())
        .unwrap_or_default()
}

fn placed(parser: &str, captures: &Captures) -> Diagnostic {
    Diagnostic {
        parser: parser.into(),
        file: captures[1].to_string(),
        line: number(captures, 2),
        column: number(captures, 3),
        ..Diagnostic::default()
    }
}

fn block(lines: &[&str]) -> String {
    let start = lines.iter().position(|line| !line.is_empty());
    let end = lines.iter().rposition(|line| !line.is_empty());
    let (Some(start), Some(end)) = (start, end) else {
        return String::new();
    };
    let lines = &lines[start..=end];
    let indent = lines[0].len() - lines[0].trim_start().len();
    lines
        .iter()
        .map(|line| {
            let own = line.len() - line.trim_start().len();
            line.get(indent.min(own)..).unwrap_or(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn cargo_test(log: &mut Log) {
    let mut blocks: HashMap<String, usize> = HashMap::new();
    for i in 0..log.lines.len() {
        let Some(captures) = CARGO_BLOCK.captures(log.lines[i]) else {
            continue;
        };
        let end = log.until(i + 1, |line| CARGO_END.is_match(line));
        let body = &log.lines[i + 1..end];
        let panic = body
            .iter()
            .enumerate()
            .find_map(|(at, line)| Some((at, CARGO_PANIC.captures(line)?)));
        let (mut found, start) = match &panic {
            Some((at, place)) => (placed("cargo-test", place), at + 1),
            None => (
                Diagnostic {
                    parser: "cargo-test".into(),
                    ..Diagnostic::default()
                },
                0,
            ),
        };
        let stop = body[start..]
            .iter()
            .position(|line| line.starts_with("note: run with") || *line == "stack backtrace:")
            .map_or(body.len(), |at| start + at);
        found.message = block(&body[start..stop]);
        found.name = captures[1].to_string();
        *blocks.entry(found.name.clone()).or_default() += 1;
        log.add(i, end, found);
    }
    for i in 0..log.lines.len() {
        let Some(captures) = log.free(i).and_then(|line| CARGO_FAILED.captures(line)) else {
            continue;
        };
        let name = captures[1].to_string();
        match blocks.get_mut(&name) {
            Some(left) if *left > 0 => *left -= 1,
            _ => log.add(
                i,
                i + 1,
                Diagnostic {
                    parser: "cargo-test".into(),
                    name,
                    ..Diagnostic::default()
                },
            ),
        }
    }
}

fn vitest(log: &mut Log) {
    let mut i = 0;
    while i < log.lines.len() {
        if !VITEST.is_match(log.lines[i]) {
            i += 1;
            continue;
        }
        let body = log.until(i, |line| !VITEST.is_match(line));
        let end = log.until(body, |line| line.starts_with("⎯⎯") || VITEST.is_match(line));
        let lines = &log.lines[body..end];
        let frames: Vec<(usize, Captures)> = lines
            .iter()
            .enumerate()
            .filter_map(|(at, line)| Some((at, VITEST_FRAME.captures(line)?)))
            .collect();
        let message = block(&lines[..frames.first().map_or(lines.len(), |(at, _)| *at)]);
        let place = frames
            .iter()
            .map(|(_, place)| place)
            .find(|place| !place[1].contains("node_modules"));
        let found: Vec<Diagnostic> = (i..body)
            .map(|header| {
                let title = VITEST.captures(log.lines[header]).unwrap()[1].to_string();
                let (file, name) = title.split_once(" > ").unwrap_or((&title, ""));
                let file = file.split(" [").next().unwrap_or(file);
                let place = place.map(|place| placed("vitest", place));
                Diagnostic {
                    parser: "vitest".into(),
                    name: name.into(),
                    message: message.clone(),
                    ..place.unwrap_or(Diagnostic {
                        file: file.into(),
                        ..Diagnostic::default()
                    })
                }
            })
            .collect();
        for (at, diagnostic) in found.into_iter().enumerate() {
            log.add(i + at, end, diagnostic);
        }
        i = end.max(i + 1);
    }
}

fn jest(log: &mut Log) {
    let mut file = String::new();
    for i in 0..log.lines.len() {
        let Some(line) = log.free(i) else { continue };
        if let Some(captures) = JEST_FILE.captures(line) {
            file = captures[1].to_string();
        }
        let Some(captures) = JEST.captures(line).filter(|c| &c[1] != "Console") else {
            continue;
        };
        let end = log.until(i + 1, |line| JEST_END.is_match(line));
        let body = &log.lines[i + 1..end];
        let stop = body
            .iter()
            .position(|line| CODE_FRAME.is_match(line) || JEST_FRAME.is_match(line))
            .unwrap_or(body.len());
        let place = body
            .iter()
            .filter_map(|line| JEST_FRAME.captures(line))
            .find(|place| !place[1].contains("node_modules"));
        let found = Diagnostic {
            parser: "jest".into(),
            name: captures[1].to_string(),
            message: block(&body[..stop]),
            ..place.map_or(
                Diagnostic {
                    file: file.clone(),
                    ..Diagnostic::default()
                },
                |place| placed("jest", &place),
            )
        };
        log.add(i, end, found);
    }
}

fn go_failure(body: &[&str]) -> Diagnostic {
    let found = Diagnostic {
        parser: "go-test".into(),
        ..Diagnostic::default()
    };
    let place = body
        .iter()
        .enumerate()
        .find_map(|(at, line)| Some((at, GO_LINE.captures(line)?)));
    let Some((at, place)) = place else {
        return Diagnostic {
            message: block(body),
            ..found
        };
    };
    let indent = " ".repeat(body[at].len() - body[at].trim_start().len());
    let first = format!("{indent}{}", &place[3]);
    let mut lines = vec![first.as_str()];
    lines.extend(&body[at + 1..]);
    Diagnostic {
        file: place[1].to_string(),
        line: number(&place, 2),
        message: block(&lines),
        ..found
    }
}

fn go_panic(body: &[&str]) -> Diagnostic {
    let stop = body
        .iter()
        .position(|line| line.is_empty() || line.starts_with("goroutine "))
        .unwrap_or(body.len());
    let frame = body
        .iter()
        .filter_map(|line| GO_FRAME.captures(line))
        .find(|frame| !GO_RUNTIME.is_match(&frame[1]));
    let found = Diagnostic {
        parser: "go-test".into(),
        message: block(&body[..stop]),
        ..Diagnostic::default()
    };
    match frame {
        Some(frame) => Diagnostic {
            file: frame[1].to_string(),
            line: number(&frame, 2),
            ..found
        },
        None => found,
    }
}

fn go_test(log: &mut Log) {
    let mut failed: Vec<(usize, usize, Diagnostic)> = Vec::new();
    for i in 0..log.lines.len() {
        let Some(captures) = log.free(i).and_then(|line| GO_FAIL.captures(line)) else {
            continue;
        };
        let indent = captures[1].len();
        let end = log.until(i + 1, |line| {
            line.len() - line.trim_start().len() <= indent || GO_FAIL.is_match(line)
        });
        let package = log.lines[end..]
            .iter()
            .find_map(|line| GO_PACKAGE.captures(line))
            .filter(|package| &package[1] == "FAIL")
            .map(|package| format!("{}.", &package[2]))
            .unwrap_or_default();
        let found = Diagnostic {
            name: format!("{package}{}", &captures[2]),
            ..go_failure(&log.lines[i + 1..end])
        };
        failed.push((i, end, found));
    }
    for i in 0..log.lines.len() {
        if !log.lines[i].starts_with("panic: ") || log.free(i).is_none() {
            continue;
        }
        let end = log.until(i + 1, |line| GO_END.is_match(line));
        let own = failed
            .iter()
            .position(|(_, stop, found)| *stop == i && found.message.is_empty());
        if own.is_none()
            && !log.lines[i..end]
                .iter()
                .any(|line| line.starts_with("goroutine "))
        {
            continue;
        }
        let panic = go_panic(&log.lines[i..end]);
        let at = own.unwrap_or_else(|| {
            failed.push((
                i,
                end,
                Diagnostic {
                    parser: "go-test".into(),
                    ..Diagnostic::default()
                },
            ));
            failed.len() - 1
        });
        let (_, stop, found) = &mut failed[at];
        *stop = end;
        *found = Diagnostic {
            name: std::mem::take(&mut found.name),
            ..panic
        };
    }
    let names: Vec<String> = failed
        .iter()
        .map(|(_, _, found)| found.name.clone())
        .collect();
    for (start, end, found) in failed {
        let parent = format!("{}/", found.name);
        if found.message.is_empty() && names.iter().any(|name| name.starts_with(&parent)) {
            continue;
        }
        log.add(start, end, found);
    }
}

fn rustc(log: &mut Log) {
    for i in 0..log.lines.len() {
        let Some(captures) = log.free(i).and_then(|line| RUSTC.captures(line)) else {
            continue;
        };
        let end = log.until(i + 1, str::is_empty);
        let body = &log.lines[i + 1..end];
        let Some(place) = body.iter().find_map(|line| RUSTC_PLACE.captures(line)) else {
            continue;
        };
        let name = captures
            .get(1)
            .map(|code| code.as_str())
            .or_else(|| {
                body.iter()
                    .find_map(|line| CLIPPY_LINT.find(line))
                    .map(|lint| lint.as_str())
            })
            .unwrap_or_default()
            .to_string();
        let mut lines = vec![captures.get(2).unwrap().as_str()];
        lines.extend(body);
        let found = Diagnostic {
            name,
            message: lines.join("\n"),
            ..placed("rustc", &place)
        };
        log.add(i, end, found);
    }
}

fn tsc(log: &mut Log) {
    for i in 0..log.lines.len() {
        let Some(line) = log.free(i) else { continue };
        let (mut found, first) =
            if let Some(c) = TSC.captures(line).or_else(|| TSC_PRETTY.captures(line)) {
                let found = Diagnostic {
                    name: c[4].to_string(),
                    ..placed("tsc", &c)
                };
                (found, c.get(5).unwrap().as_str())
            } else if let Some(c) = TSC_GLOBAL.captures(line) {
                let found = Diagnostic {
                    parser: "tsc".into(),
                    name: c[1].to_string(),
                    ..Diagnostic::default()
                };
                (found, c.get(2).unwrap().as_str())
            } else {
                continue;
            };
        let end = log.until(i + 1, |line| !line.starts_with("  "));
        let mut lines = vec![first];
        lines.extend(&log.lines[i + 1..end]);
        found.message = lines.join("\n");
        log.add(i, end, found);
    }
}

fn eslint(log: &mut Log) {
    let mut file = "";
    for i in 0..log.lines.len() {
        let Some(line) = log.free(i) else { continue };
        if line.is_empty() {
            file = "";
        } else if ESLINT_FILE.is_match(line) {
            file = line;
        } else if let Some(captures) = ESLINT.captures(line).filter(|_| !file.is_empty()) {
            let found = Diagnostic {
                parser: "eslint".into(),
                name: captures
                    .get(4)
                    .map_or(String::new(), |rule| rule.as_str().into()),
                file: file.into(),
                line: number(&captures, 1),
                column: number(&captures, 2),
                message: captures[3].to_string(),
                ..Diagnostic::default()
            };
            log.add(i, i + 1, found);
        }
    }
}

fn oxlint(log: &mut Log) {
    for i in 0..log.lines.len() {
        let Some(captures) = log.free(i).and_then(|line| OXLINT.captures(line)) else {
            continue;
        };
        let end = log.until(i + 1, str::is_empty);
        let place = log.lines[i + 1..end]
            .iter()
            .find_map(|line| OXLINT_PLACE.captures(line));
        let found = Diagnostic {
            parser: "oxlint".into(),
            name: captures[1].to_string(),
            message: captures[2].to_string(),
            ..place.map_or(Diagnostic::default(), |place| placed("oxlint", &place))
        };
        log.add(i, end, found);
    }
}

fn located(log: &mut Log) {
    for i in 0..log.lines.len() {
        if let Some(found) = log.free(i).and_then(located_line) {
            log.add(i, i + 1, found);
        }
    }
}

fn located_line(line: &str) -> Option<Diagnostic> {
    let captures = LOCATED.captures(line)?;
    let text = captures.get(4)?.as_str();
    let (name, message) = if let Some(error) = LOCATED_ERROR.captures(text) {
        let rule = error.get(1).map_or("", |rule| rule.as_str());
        (rule.to_string(), error[2].to_string())
    } else if captures[1].ends_with(".go") {
        GO_LINTER
            .captures(text)
            .map_or((String::new(), text.to_string()), |linter| {
                (linter[2].to_string(), linter[1].to_string())
            })
    } else {
        return None;
    };
    Some(Diagnostic {
        name,
        message,
        ..placed("located", &captures)
    })
}

fn fallback(log: &mut Log) -> usize {
    let mut spans = Vec::new();
    let mut i = 0;
    while i < log.lines.len() {
        let line = log.lines[i];
        let mut end = i + 1;
        if log.free(i).is_some() && LOOKS_FAILED.is_match(line) && !LOOKS_FINE.is_match(line) {
            while end < log.lines.len()
                && end <= i + CONTEXT
                && log.lines[end].starts_with([' ', '\t'])
            {
                end += 1;
            }
            spans.push((i, end));
        }
        i = end;
    }
    let left_out = spans.len().saturating_sub(2 * FALLBACK_ENDS);
    let last = spans.len() - FALLBACK_ENDS.min(spans.len());
    for (at, (start, end)) in spans.into_iter().enumerate() {
        if at >= FALLBACK_ENDS && at < last {
            continue;
        }
        let found = Diagnostic {
            parser: "fallback".into(),
            message: block(&log.lines[start..end]),
            ..Diagnostic::default()
        };
        log.add(start, end, found);
    }
    left_out
}
