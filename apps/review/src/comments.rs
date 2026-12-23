use crate::review::Comment;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NewFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, thiserror::Error)]
#[error("line {0}: a comment must sit under a diff line")]
pub struct ParseError(pub usize);

const INSTRUCTIONS: &str =
    "# Write a comment under a line, starting with \"> \". More \"> \" lines continue it.
# Lines that start with \"#\" are ignored. Leave the diff lines as they are.
# Save and close to send every comment at once. Save with no comment to send nothing.
";

const BINARY_NOTE: &str = "# binary, no line comments";

#[derive(Default)]
struct DiffFile {
    path: String,
    binary: bool,
    lines: Vec<String>,
}

pub fn render(diff: &str, untracked: &[NewFile]) -> String {
    let mut out = String::from(INSTRUCTIONS);
    for file in parse_diff(diff) {
        if !file.binary && file.lines.is_empty() {
            continue;
        }
        out.push_str(&format!("\n## {}\n", file.path));
        if file.binary {
            out.push_str(BINARY_NOTE);
            out.push('\n');
            continue;
        }
        for line in &file.lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    for file in untracked {
        out.push_str(&format!("\n## {}\n", file.path));
        if file.content.contains('\0') {
            out.push_str(BINARY_NOTE);
            out.push('\n');
            continue;
        }
        let content = file.content.strip_suffix('\n').unwrap_or(&file.content);
        let lines: Vec<&str> = content.split('\n').collect();
        out.push_str(&format!("@@ -0,0 +1,{} @@\n", lines.len()));
        for line in lines {
            out.push('+');
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn parse_diff(diff: &str) -> Vec<DiffFile> {
    let mut files: Vec<DiffFile> = Vec::new();
    let (mut in_hunk, mut in_binary) = (false, false);
    for line in diff.split('\n') {
        if let Some(header) = line.strip_prefix("diff --git ") {
            let path = header
                .split_once(" b/")
                .map(|(_, after)| after.to_string())
                .unwrap_or_default();
            files.push(DiffFile {
                path,
                ..DiffFile::default()
            });
            (in_hunk, in_binary) = (false, false);
            continue;
        }
        let Some(current) = files.last_mut() else {
            continue;
        };
        if in_binary {
            continue;
        }
        if line.starts_with("GIT binary patch") || line.starts_with("Binary files ") {
            current.binary = true;
            in_binary = true;
        } else if line.starts_with("@@") {
            current.lines.push(line.to_string());
            in_hunk = true;
        } else if in_hunk && line.starts_with([' ', '+', '-']) {
            current.lines.push(line.to_string());
        } else if !in_hunk && let Some(path) = line.strip_prefix("+++ b/") {
            current.path = path.to_string();
        } else if !in_hunk
            && current.path.is_empty()
            && let Some(path) = line.strip_prefix("--- a/")
        {
            current.path = path.to_string();
        }
    }
    files
}

struct Target {
    file: String,
    line: u32,
    side: &'static str,
    code: String,
}

pub fn parse(buffer: &str) -> Result<Vec<Comment>, ParseError> {
    let mut out: Vec<Comment> = Vec::new();
    let mut path = String::new();
    let mut last: Option<Target> = None;
    let (mut old_line, mut new_line) = (0u32, 0u32);
    let (mut in_hunk, mut continuing) = (false, false);

    for (i, line) in buffer.split('\n').enumerate() {
        if let Some(rest) = line.strip_prefix('>') {
            let Some(target) = &last else {
                return Err(ParseError(i + 1));
            };
            let text = rest.strip_prefix(' ').unwrap_or(rest);
            match out.last_mut() {
                Some(comment) if continuing => {
                    comment.text.push('\n');
                    comment.text.push_str(text);
                }
                _ => {
                    out.push(Comment {
                        file: target.file.clone(),
                        line: target.line,
                        side: target.side.to_string(),
                        code: target.code.clone(),
                        text: text.to_string(),
                    });
                    continuing = true;
                }
            }
            continue;
        }
        continuing = false;
        if let Some(name) = line.strip_prefix("## ") {
            path = name.to_string();
            in_hunk = false;
            last = None;
        } else if line.starts_with('#') || (!in_hunk && !line.starts_with("@@")) {
            continue;
        } else if line.starts_with("@@") {
            (old_line, new_line) = hunk_start(line);
            in_hunk = true;
        } else if let Some(code) = line.strip_prefix('+') {
            last = target(&path, new_line, "new", code);
            new_line += 1;
        } else if let Some(code) = line.strip_prefix('-') {
            last = target(&path, old_line, "old", code);
            old_line += 1;
        } else if line.is_empty() || line.starts_with(' ') {
            last = target(
                &path,
                new_line,
                "new",
                line.strip_prefix(' ').unwrap_or(line),
            );
            old_line += 1;
            new_line += 1;
        }
    }

    Ok(out
        .into_iter()
        .filter_map(|mut comment| {
            comment.text = comment.text.trim().to_string();
            (!comment.text.is_empty()).then_some(comment)
        })
        .collect())
}

fn target(file: &str, line: u32, side: &'static str, code: &str) -> Option<Target> {
    Some(Target {
        file: file.to_string(),
        line,
        side,
        code: code.to_string(),
    })
}

fn hunk_start(header: &str) -> (u32, u32) {
    let fields: Vec<&str> = header.split_whitespace().collect();
    if fields.len() < 3 {
        return (0, 0);
    }
    (start(fields[1]), start(fields[2]))
}

fn start(field: &str) -> u32 {
    let number = field.get(1..).unwrap_or("");
    let number = number.split_once(',').map_or(number, |(n, _)| n);
    number.parse().unwrap_or(0)
}
