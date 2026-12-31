use std::collections::{HashMap, HashSet};

use serde_json::{Deserializer, Value};
use verify_events::Diagnostic;

use super::{ANSI, JEST_FRAME, Log, block, go_failure, go_panic, located_line, placed};

const GO_ACTIONS: [&str; 12] = [
    "start",
    "run",
    "pause",
    "cont",
    "pass",
    "bench",
    "fail",
    "output",
    "skip",
    "attr",
    "build-output",
    "build-fail",
];
const CARGO_REASONS: [&str; 5] = [
    "compiler-message",
    "compiler-artifact",
    "build-script-executed",
    "build-finished",
    "timing-info",
];

#[derive(Default)]
pub(super) struct Json {
    pub(super) incomplete: bool,
    errors: Vec<(usize, Diagnostic)>,
    warnings: Vec<(usize, Diagnostic)>,
    tests: Vec<(usize, Diagnostic)>,
    spans: Vec<(usize, usize)>,
    go: Go,
    used: bool,
}

impl Json {
    pub(super) fn read(text: &str, log: &mut Log) -> Json {
        let mut json = Json::default();
        let starts: Vec<usize> = text
            .split_inclusive('\n')
            .scan(0, |at, line| {
                let start = *at;
                *at += line.len();
                Some(start)
            })
            .collect();
        let mut i = 0;
        while i < log.lines.len() {
            let line = log.lines[i];
            let mut end = i + 1;
            if line.starts_with(['{', '[']) {
                let value = match serde_json::from_str(line) {
                    Ok(value) => Some(value),
                    Err(err) if err.is_eof() && !json.incomplete => {
                        let mut values =
                            Deserializer::from_str(&text[starts[i]..]).into_iter::<Value>();
                        match values.next() {
                            Some(Ok(value)) => {
                                let stop = starts[i] + values.byte_offset();
                                end = starts.partition_point(|&start| start < stop);
                                Some(value)
                            }
                            Some(Err(err)) => {
                                json.incomplete = err.is_eof() || line.len() > 1;
                                None
                            }
                            None => None,
                        }
                    }
                    Err(_) => None,
                };
                if value.is_some_and(|value| json.take(&value, i)) {
                    log.taken[i..end].fill(true);
                    json.spans.push((i, end));
                } else {
                    end = i + 1;
                }
            }
            i = end;
        }
        json
    }

    pub(super) fn add_failures(&mut self, log: &mut Log) {
        let mut found = std::mem::take(&mut self.errors);
        found.append(&mut self.go.found);
        if !log
            .found
            .iter()
            .any(|d| d.parser == "jest" || d.parser == "vitest")
        {
            found.append(&mut self.tests);
        }
        self.add(log, found);
    }

    pub(super) fn add_warnings(&mut self, log: &mut Log) -> bool {
        let found = std::mem::take(&mut self.warnings);
        let some = !found.is_empty();
        self.add(log, found);
        some
    }

    fn add(&mut self, log: &mut Log, found: Vec<(usize, Diagnostic)>) {
        self.used |= !found.is_empty();
        for (line, diagnostic) in found {
            log.add(line, line + 1, diagnostic);
        }
    }

    pub(super) fn rest(&self, lines: &[&str]) -> Option<String> {
        if !self.used {
            return None;
        }
        let mut out: Vec<String> = Vec::new();
        let mut spans = self.spans.iter().peekable();
        let mut i = 0;
        while i < lines.len() {
            let start = i;
            while let Some(&&(_, end)) = spans.peek().filter(|(from, _)| *from == i) {
                i = end;
                spans.next();
            }
            match i - start {
                0 => {
                    out.push(lines[i].to_string());
                    i += 1;
                }
                1 => out.push("… 1 line of JSON is read into the diagnostics".into()),
                many => out.push(format!(
                    "… {many} lines of JSON are read into the diagnostics"
                )),
            }
        }
        Some(out.join("\n").trim_end().to_string())
    }

    fn take(&mut self, value: &Value, line: usize) -> bool {
        if let Some(items) = value.as_array() {
            let known = !items.is_empty()
                && items
                    .iter()
                    .all(|item| item["filePath"].is_string() && item["messages"].is_array());
            if known {
                self.eslint(items, line);
            }
            return known;
        }
        if let Some(results) = value["testResults"].as_array() {
            for result in results {
                self.jest(result, line);
            }
        } else if value.get("Issues").is_some() && value.get("Report").is_some() {
            for issue in list(&value["Issues"]) {
                let place = &issue["Pos"];
                self.warnings_or_errors(
                    text(&issue["Severity"]) != "warning",
                    line,
                    Diagnostic {
                        parser: "golangci-lint".into(),
                        name: text(&issue["FromLinter"]),
                        file: text(&place["Filename"]),
                        line: count(&place["Line"]),
                        column: count(&place["Column"]),
                        message: text(&issue["Text"]),
                        ..Diagnostic::default()
                    },
                );
            }
        } else if let Some(items) = value["diagnostics"].as_array() {
            if value.get("number_of_files").is_some() {
                self.oxlint(items, line);
            } else if value.get("summary").is_some() && value.get("command").is_some() {
                self.biome(items, line);
            } else {
                return false;
            }
        } else if CARGO_REASONS.contains(&value["reason"].as_str().unwrap_or_default()) {
            self.rustc(&value["message"], line);
        } else if value["$message_type"] == "diagnostic" {
            self.rustc(value, line);
        } else if GO_ACTIONS.contains(&value["Action"].as_str().unwrap_or_default())
            && (value["Package"].is_string() || value["ImportPath"].is_string())
        {
            self.go.event(value, line);
        } else {
            return false;
        }
        true
    }

    fn warnings_or_errors(&mut self, error: bool, line: usize, diagnostic: Diagnostic) {
        if error {
            self.errors.push((line, diagnostic));
        } else {
            self.warnings.push((line, diagnostic));
        }
    }

    fn eslint(&mut self, files: &[Value], line: usize) {
        for file in files {
            for found in list(&file["messages"]) {
                self.warnings_or_errors(
                    found["severity"] == 2,
                    line,
                    Diagnostic {
                        parser: "eslint".into(),
                        name: text(&found["ruleId"]),
                        file: text(&file["filePath"]),
                        line: count(&found["line"]),
                        column: count(&found["column"]),
                        message: text(&found["message"]),
                        ..Diagnostic::default()
                    },
                );
            }
        }
    }

    fn oxlint(&mut self, items: &[Value], line: usize) {
        for found in items {
            let place = &found["labels"][0]["span"];
            self.warnings_or_errors(
                found["severity"] == "error",
                line,
                Diagnostic {
                    parser: "oxlint".into(),
                    name: text(&found["code"]),
                    file: text(&found["filename"]),
                    line: count(&place["line"]),
                    column: count(&place["column"]),
                    message: text(&found["message"]),
                    ..Diagnostic::default()
                },
            );
        }
    }

    fn biome(&mut self, items: &[Value], line: usize) {
        for found in items {
            let place = &found["location"];
            self.warnings_or_errors(
                found["severity"] == "error" || found["severity"] == "fatal",
                line,
                Diagnostic {
                    parser: "biome".into(),
                    name: text(&found["category"]),
                    file: text(&place["path"]),
                    line: count(&place["start"]["line"]),
                    column: count(&place["start"]["column"]),
                    message: text(&found["message"]),
                    ..Diagnostic::default()
                },
            );
        }
    }

    fn rustc(&mut self, message: &Value, line: usize) {
        let level = message["level"].as_str().unwrap_or_default();
        let error = level.starts_with("error");
        let place = list(&message["spans"])
            .iter()
            .find(|span| span["is_primary"] == true);
        let Some(place) = place.filter(|_| error || level == "warning") else {
            return;
        };
        let rendered = text(&message["rendered"]);
        let mut lines = vec![text(&message["message"])];
        lines.extend(rendered.lines().skip(1).map(|line| line.trim_end().into()));
        self.warnings_or_errors(
            error,
            line,
            Diagnostic {
                parser: "rustc".into(),
                name: text(&message["code"]["code"]),
                file: text(&place["file_name"]),
                line: count(&place["line_start"]),
                column: count(&place["column_start"]),
                message: lines.join("\n").trim_end().into(),
                ..Diagnostic::default()
            },
        );
    }

    fn jest(&mut self, result: &Value, line: usize) {
        let file = text(&result["name"]);
        let failed: Vec<&Value> = list(&result["assertionResults"])
            .iter()
            .filter(|test| test["status"] == "failed")
            .collect();
        for test in &failed {
            let messages: Vec<String> = list(&test["failureMessages"]).iter().map(text).collect();
            let titles: Vec<String> = list(&test["ancestorTitles"])
                .iter()
                .chain([&test["title"]])
                .map(text)
                .collect();
            let found = thrown(&messages.join("\n"), &file);
            self.tests.push((
                line,
                Diagnostic {
                    name: titles.join(" > "),
                    ..found
                },
            ));
        }
        if failed.is_empty() && result["status"] == "failed" {
            let found = thrown(&text(&result["message"]), &file);
            self.tests.push((line, found));
        }
    }
}

fn thrown(message: &str, file: &str) -> Diagnostic {
    let lines: Vec<&str> = message.lines().map(str::trim_end).collect();
    let stop = lines
        .iter()
        .position(|line| JEST_FRAME.is_match(line))
        .unwrap_or(lines.len());
    let place = lines
        .iter()
        .filter_map(|line| JEST_FRAME.captures(line))
        .find(|place| !place[1].contains("node_modules") && !place[1].starts_with("node:"));
    let found = place.map_or(
        Diagnostic {
            parser: "jest-json".into(),
            file: file.into(),
            ..Diagnostic::default()
        },
        |place| placed("jest-json", &place),
    );
    Diagnostic {
        file: found
            .file
            .strip_prefix("file://")
            .unwrap_or(&found.file)
            .into(),
        message: block(&lines[..stop]),
        ..found
    }
}

#[derive(Default)]
struct Output {
    text: String,
    error: Option<usize>,
}

#[derive(Default)]
struct Go {
    open: HashMap<String, Vec<(String, Output)>>,
    packages: HashMap<String, Output>,
    builds: HashMap<String, Output>,
    failed: HashMap<String, HashSet<String>>,
    found: Vec<(usize, Diagnostic)>,
}

impl Go {
    fn event(&mut self, event: &Value, line: usize) {
        let action = event["Action"].as_str().unwrap_or_default();
        let package = text(&event["Package"]);
        let test = text(&event["Test"]);
        match action {
            "build-output" => {
                let build = self.builds.entry(text(&event["ImportPath"])).or_default();
                build.text.push_str(&text(&event["Output"]));
            }
            "build-fail" => self.build_failed(&text(&event["ImportPath"]), line),
            "output" => {
                let output = if test.is_empty() {
                    self.packages.entry(package).or_default()
                } else {
                    self.test(package, test)
                };
                let part = text(&event["Output"]);
                if is_frame(&part) {
                    return;
                }
                if event["OutputType"] == "error" && output.error.is_none() {
                    output.error = Some(output.text.len());
                }
                output.text.push_str(&part);
            }
            "pass" | "skip" if test.is_empty() => {
                self.open.remove(&package);
                self.packages.remove(&package);
            }
            "pass" | "skip" => {
                self.close(&package, &test);
            }
            "fail" if test.is_empty() => {
                self.package_failed(&package, event["FailedBuild"].is_string(), line)
            }
            "fail" => {
                let output = self.close(&package, &test);
                self.test_failed(&package, &test, &output, line);
            }
            _ => {}
        }
    }

    fn test(&mut self, package: String, test: String) -> &mut Output {
        let tests = self.open.entry(package).or_default();
        let at = tests
            .iter()
            .position(|(name, _)| *name == test)
            .unwrap_or_else(|| {
                tests.push((test, Output::default()));
                tests.len() - 1
            });
        &mut tests[at].1
    }

    fn close(&mut self, package: &str, test: &str) -> Output {
        let Some(tests) = self.open.get_mut(package) else {
            return Output::default();
        };
        tests
            .iter()
            .position(|(name, _)| name == test)
            .map(|at| tests.remove(at).1)
            .unwrap_or_default()
    }

    fn test_failed(&mut self, package: &str, test: &str, output: &Output, line: usize) {
        let failed = self.failed.entry(package.into()).or_default();
        let parent = format!("{test}/");
        let has_failed_child = failed.iter().any(|name| name.starts_with(&parent));
        failed.insert(test.into());
        let lines: Vec<&str> = output.text.lines().map(str::trim_end).collect();
        let found = if let Some(at) = lines.iter().position(|line| line.starts_with("panic: ")) {
            go_panic(&lines[at..])
        } else {
            let start = output.error.unwrap_or(0);
            let body: Vec<&str> = output.text[start..].lines().map(str::trim_end).collect();
            let found = go_failure(&body);
            if has_failed_child && found.file.is_empty() {
                return;
            }
            found
        };
        self.found.push((
            line,
            Diagnostic {
                name: format!("{package}.{test}"),
                ..found
            },
        ));
    }

    fn package_failed(&mut self, package: &str, build: bool, line: usize) {
        let open = self.open.remove(package).unwrap_or_default();
        let output = self.packages.remove(package).unwrap_or_default();
        for (test, output) in &open {
            if output.text.lines().any(|line| line.starts_with("panic: ")) {
                self.test_failed(package, test, output, line);
            }
        }
        if build || self.failed.remove(package).is_some() {
            return;
        }
        let all: String = open
            .into_iter()
            .map(|(_, output)| output.text)
            .chain([output.text])
            .collect();
        let lines: Vec<&str> = all.lines().map(str::trim_end).collect();
        let found = match lines.iter().position(|line| line.starts_with("panic: ")) {
            Some(at) => go_panic(&lines[at..]),
            None => Diagnostic {
                parser: "go-test".into(),
                message: block(&lines),
                ..Diagnostic::default()
            },
        };
        self.found.push((
            line,
            Diagnostic {
                name: package.into(),
                ..found
            },
        ));
    }

    fn build_failed(&mut self, path: &str, line: usize) {
        let output = self.builds.remove(path).unwrap_or_default();
        let mut found: Vec<Diagnostic> = output.text.lines().filter_map(located_line).collect();
        if found.is_empty() {
            let lines: Vec<&str> = output.text.lines().map(str::trim_end).collect();
            found.push(Diagnostic {
                parser: "go-test".into(),
                name: path.split(' ').next().unwrap_or(path).into(),
                message: block(&lines),
                ..Diagnostic::default()
            });
        }
        self.found.extend(found.into_iter().map(|d| (line, d)));
    }
}

fn is_frame(output: &str) -> bool {
    let line = output.trim();
    ["=== ", "--- FAIL: ", "--- PASS: ", "--- SKIP: "]
        .iter()
        .any(|start| line.starts_with(start))
        || line == "FAIL"
        || line == "PASS"
        || output.starts_with("FAIL\t")
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> String {
    ANSI.replace_all(value.as_str().unwrap_or_default(), "")
        .into_owned()
}

fn count(value: &Value) -> u32 {
    value
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
        .unwrap_or_default()
}
