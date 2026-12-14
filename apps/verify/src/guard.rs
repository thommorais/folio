use std::sync::LazyLock;

use regex::Regex;

const TOOLS: &[&str] = &[
    "vitest",
    "jest",
    "tsc",
    "tsgo",
    "vue-tsc",
    "eslint",
    "oxlint",
    "golangci-lint",
    "staticcheck",
    "gosec",
    "govulncheck",
    "semgrep",
];

const SCRIPTS: &[&str] = &[
    "test",
    "lint",
    "typecheck",
    "type-check",
    "types",
    "check-types",
    "tsc",
    "vet",
    "check",
];

const WRAPPERS: &[&str] = &["time", "nohup", "exec", "command"];
const MANAGERS: &[&str] = &["pnpm", "npm", "yarn", "bun"];
const RUNNERS: &[&str] = &["npx", "bunx", "pnpx"];

const CARGO_CHECKS: &[&str] = &[
    "test", "t", "check", "c", "clippy", "nextest", "audit", "deny",
];

const GENERIC: &str = r#"Do not run checks yourself. Run: folio-verify --goal "<what you changed>". For one test file, run: folio-verify --test <file>"#;

fn valued(head: &str) -> &'static [&'static str] {
    match head {
        "pnpm" => &["-F", "--filter", "-C", "--dir", "--workspace-dir"],
        "npm" => &["-w", "--workspace", "-C", "--prefix"],
        "yarn" => &["--cwd"],
        "bun" => &["--cwd", "-F", "--filter"],
        "make" => &["-C", "-f", "--file", "--directory", "-j", "-l", "-o", "-W"],
        "just" => &["-f", "--justfile", "-d", "--working-directory"],
        "go" => &["-C"],
        "cargo" => &["-C", "-Z", "--config", "--color", "--manifest-path"],
        "node" => &[
            "-r",
            "--require",
            "--import",
            "--loader",
            "--test-reporter",
            "--test-reporter-destination",
            "--test-name-pattern",
            "--test-skip-pattern",
        ],
        _ => &[],
    }
}

static TEST_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\.(test|spec)\.[cm]?[jt]sx?|_test\.go)$").unwrap());

static ASSIGNMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*=").unwrap());

pub fn check(command: &str) -> Option<String> {
    let mut dir = String::new();
    for words in segments(command) {
        if words.len() == 2 && words[0] == "cd" {
            dir = if words[1].starts_with('/') {
                words[1].clone()
            } else {
                join(&dir, &words[1])
            };
            continue;
        }
        if refused(&words) {
            if let Some(file) = words.iter().find(|w| TEST_FILE.is_match(w)) {
                let file = if !file.starts_with('/') && !dir.is_empty() {
                    join(&dir, file)
                } else {
                    file.clone()
                };
                return Some(format!(
                    "Do not run checks yourself. Run: folio-verify --test {file}"
                ));
            }
            return Some(GENERIC.into());
        }
    }
    None
}

fn refused(words: &[String]) -> bool {
    let words = unwrap(words);
    let Some((first, rest)) = words.split_first() else {
        return false;
    };
    let head = base(first);
    match head {
        _ if TOOLS.contains(&head) => true,
        "biome" => rest
            .first()
            .is_some_and(|sub| ["lint", "check", "ci"].contains(&sub.as_str())),
        "playwright" => rest.first().is_some_and(|sub| sub == "test"),
        "node" => node_test(rest),
        "nx" => nx_check(skip_flags("", rest)),
        "sh" | "bash" | "zsh" => rest.len() >= 2 && rest[0] == "-c" && check(&rest[1]).is_some(),
        _ if RUNNERS.contains(&head) => refused(skip_flags("", rest)),
        _ if MANAGERS.contains(&head) => manager(head, skip_flags(head, rest)),
        "go" => skip_flags(head, rest)
            .first()
            .is_some_and(|sub| sub == "test" || sub == "vet"),
        "cargo" => {
            let rest = match rest.first() {
                Some(toolchain) if toolchain.starts_with('+') => &rest[1..],
                _ => rest,
            };
            skip_flags(head, rest)
                .first()
                .is_some_and(|sub| CARGO_CHECKS.contains(&sub.as_str()))
        }
        "make" | "just" => skip_flags(head, rest)
            .iter()
            .any(|w| !w.starts_with('-') && !w.contains('=') && is_script(w)),
        _ => false,
    }
}

fn manager(head: &str, rest: &[String]) -> bool {
    let Some((sub, tail)) = rest.split_first() else {
        return false;
    };
    match sub.as_str() {
        "nx" => nx_check(skip_flags("", tail)),
        "exec" | "dlx" | "x" => refused(skip_flags("", tail)),
        "run" | "run-script" => skip_flags(head, tail)
            .first()
            .is_some_and(|script| is_script(script)),
        "t" | "tst" => head == "npm",
        other => is_script(other),
    }
}

fn node_test(mut words: &[String]) -> bool {
    while let Some(word) = words.first() {
        if word == "--test" || word.starts_with("--test=") {
            return true;
        }
        if !word.starts_with('-')
            || ["--", "-", "-e", "--eval", "-p", "--print"].contains(&word.as_str())
        {
            return false;
        }
        let step = if valued("node").contains(&word.as_str()) && words.len() > 1 {
            2
        } else {
            1
        };
        words = &words[step..];
    }
    false
}

fn nx_check(words: &[String]) -> bool {
    let Some((sub, tail)) = words.split_first() else {
        return false;
    };
    match sub.as_str() {
        "run" => skip_flags("", tail).first().is_some_and(|target| {
            let parts: Vec<&str> = target.split(':').collect();
            parts.len() > 1 && is_script(parts[1])
        }),
        "run-many" | "affected" => {
            let mut targets = false;
            for word in tail {
                if word == "--" {
                    break;
                }
                let mut word = word.as_str();
                if word.starts_with('-') {
                    let (flag, value) = match word.split_once('=') {
                        Some((flag, value)) => (flag, Some(value)),
                        None => (word, None),
                    };
                    targets = ["-t", "--target", "--targets"].contains(&flag);
                    match (targets, value) {
                        (true, Some(value)) => word = value,
                        _ => continue,
                    }
                }
                if targets && word.split(',').any(is_script) {
                    return true;
                }
            }
            false
        }
        other => is_script(other),
    }
}

fn is_script(name: &str) -> bool {
    SCRIPTS.contains(&name) || name.starts_with("test:") || name.starts_with("lint:")
}

fn unwrap(mut words: &[String]) -> &[String] {
    while let Some(word) = words.first() {
        if ASSIGNMENT.is_match(word) || WRAPPERS.contains(&word.as_str()) {
            words = &words[1..];
        } else if word == "env" {
            words = &words[1..];
            while words
                .first()
                .is_some_and(|w| ASSIGNMENT.is_match(w) || w.starts_with('-'))
            {
                words = &words[1..];
            }
        } else {
            break;
        }
    }
    words
}

fn skip_flags<'a>(head: &str, mut words: &'a [String]) -> &'a [String] {
    while let Some(word) = words.first().filter(|w| w.starts_with('-')) {
        if word == "--" {
            return &words[1..];
        }
        let step = if valued(head).contains(&word.as_str()) && words.len() > 1 {
            2
        } else {
            1
        };
        words = &words[step..];
    }
    words
}

fn base(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.is_empty() { "." } else { "/" };
    }
    trimmed.rsplit('/').next().unwrap_or(trimmed)
}

fn join(dir: &str, path: &str) -> String {
    let joined = match (dir.is_empty(), path.is_empty()) {
        (true, _) => path.to_string(),
        (_, true) => dir.to_string(),
        _ => format!("{dir}/{path}"),
    };
    if joined.is_empty() {
        return String::new();
    }
    clean(&joined)
}

fn clean(path: &str) -> String {
    let rooted = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            ".." if rooted => {}
            other => parts.push(other),
        }
    }
    let body = parts.join("/");
    match (rooted, body.is_empty()) {
        (true, _) => format!("/{body}"),
        (false, true) => ".".into(),
        (false, false) => body,
    }
}

struct Heredoc {
    delim: String,
    tabs: bool,
}

fn segments(command: &str) -> Vec<Vec<String>> {
    let runes: Vec<char> = command.chars().collect();
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut heredocs: Vec<Heredoc> = Vec::new();

    fn end_word(words: &mut Vec<String>, word: &mut String, in_word: &mut bool) {
        if *in_word {
            words.push(std::mem::take(word));
            *in_word = false;
        }
    }
    fn end_segment(
        out: &mut Vec<Vec<String>>,
        words: &mut Vec<String>,
        word: &mut String,
        in_word: &mut bool,
    ) {
        end_word(words, word, in_word);
        if !words.is_empty() {
            out.push(std::mem::take(words));
        }
    }

    let n = runes.len();
    let mut i = 0;
    while i < n {
        let r = runes[i];
        match r {
            '\n' => {
                end_segment(&mut out, &mut words, &mut word, &mut in_word);
                for h in heredocs.drain(..) {
                    i = skip_heredoc(&runes, i + 1, &h) - 1;
                }
            }
            ' ' | '\t' => end_word(&mut words, &mut word, &mut in_word),
            ';' | '&' | '|' | '(' | ')' | '`' => {
                end_segment(&mut out, &mut words, &mut word, &mut in_word)
            }
            '#' if !in_word => {
                while i + 1 < n && runes[i + 1] != '\n' {
                    i += 1;
                }
            }
            '\\' if i + 1 < n => {
                i += 1;
                if runes[i] != '\n' {
                    word.push(runes[i]);
                    in_word = true;
                }
            }
            '\'' => {
                in_word = true;
                i += 1;
                while i < n && runes[i] != '\'' {
                    word.push(runes[i]);
                    i += 1;
                }
            }
            '"' => {
                in_word = true;
                i += 1;
                while i < n && runes[i] != '"' {
                    if runes[i] == '\\' && i + 1 < n {
                        i += 1;
                    }
                    word.push(runes[i]);
                    i += 1;
                }
            }
            '<' if i + 2 < n && runes[i + 1] == '<' && runes[i + 2] == '<' => {
                end_word(&mut words, &mut word, &mut in_word);
                i += 2;
            }
            '<' if i + 1 < n && runes[i + 1] == '<' => {
                end_word(&mut words, &mut word, &mut in_word);
                i += 1;
                let mut heredoc = Heredoc {
                    delim: String::new(),
                    tabs: false,
                };
                if i + 1 < n && runes[i + 1] == '-' {
                    heredoc.tabs = true;
                    i += 1;
                }
                while i + 1 < n && (runes[i + 1] == ' ' || runes[i + 1] == '\t') {
                    i += 1;
                }
                while i + 1 < n && !" \t\n;&|()<>".contains(runes[i + 1]) {
                    i += 1;
                    if !matches!(runes[i], '\'' | '"' | '\\') {
                        heredoc.delim.push(runes[i]);
                    }
                }
                heredocs.push(heredoc);
            }
            '$' if i + 1 < n && runes[i + 1] == '(' => {
                end_segment(&mut out, &mut words, &mut word, &mut in_word)
            }
            other => {
                word.push(other);
                in_word = true;
            }
        }
        i += 1;
    }
    end_segment(&mut out, &mut words, &mut word, &mut in_word);
    out
}

fn skip_heredoc(runes: &[char], start: usize, heredoc: &Heredoc) -> usize {
    let mut i = start;
    while i <= runes.len() {
        let mut end = i;
        while end < runes.len() && runes[end] != '\n' {
            end += 1;
        }
        let line: String = runes[i..end].iter().collect();
        let line = if heredoc.tabs {
            line.trim_start_matches('\t')
        } else {
            &line
        };
        if line == heredoc.delim {
            return end;
        }
        i = end + 1;
    }
    runes.len()
}
