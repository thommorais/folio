use std::collections::HashSet;
use std::path::Path;

#[derive(Default)]
pub struct Secrets {
    calls: HashSet<String>,
    handles: HashSet<String>,
}

impl Secrets {
    pub fn call(
        &mut self,
        id: Option<&str>,
        names_secret: bool,
        continues: impl Fn(&str) -> bool,
    ) -> bool {
        let secret = names_secret || self.handles.iter().any(|handle| continues(handle));
        if secret && let Some(id) = id {
            self.calls.insert(id.to_string());
        }
        secret
    }

    pub fn holds(&self, call: &str) -> bool {
        self.calls.contains(call)
    }

    pub fn follow(&mut self, handles: impl IntoIterator<Item = String>) {
        self.handles.extend(handles);
    }
}

pub fn is_secret_path(path: &str) -> bool {
    let name = Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .trim_end_matches('*')
        .to_ascii_lowercase();
    name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".pem")
        || name.ends_with(".key")
        || name.starts_with("id_rsa")
        || name == ".npmrc"
        || name == ".netrc"
}

const SEPARATORS: &str = "\"'`(){}[]<>=:,;|&\\";
const CODE_KEYWORDS: [&str; 14] = [
    "return", "typeof", "in", "of", "const", "let", "await", "new", "case", "delete", "void",
    "yield", "else", "throw",
];

#[derive(Clone, Copy, PartialEq)]
enum Text {
    Command,
    Code,
}

pub fn command_mentions_secret_path(command: &str) -> bool {
    names_secret_file(command, Text::Command)
}

pub fn mentions_secret_path(code: &str) -> bool {
    names_secret_file(code, Text::Code)
}

fn names_secret_file(text: &str, kind: Text) -> bool {
    let text = text
        .replace("\\\\\\n", " ")
        .replace("\\\n", " ")
        .replace("\\n", "\n")
        .replace("\\t", " ")
        .replace("\\r", " ");
    let mut start = 0;
    text.split(|character: char| character.is_whitespace() || SEPARATORS.contains(character))
        .any(|word| {
            let before = &text[..start];
            let after = text[start + word.len()..].chars().next();
            start += word.len() + after.map_or(0, char::len_utf8);
            if word.is_empty() || !is_secret_path(word) {
                return false;
            }
            if !word.to_ascii_lowercase().ends_with(".key") || word.contains('/') {
                return true;
            }
            let expanded = word.eq_ignore_ascii_case(".key") && before.ends_with('}');
            kind == Text::Command || expanded || !reads_property(before)
        })
}

fn reads_property(before: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or_default();
    let trimmed = line.trim_end();
    let Some(last) = trimmed.chars().next_back() else {
        return true;
    };
    let attached = trimmed.len() == line.len();
    let patch_header = trimmed.ends_with(" File:") || trimmed.ends_with("Move to:");
    let redirect = last == '<' || (last == '>' && !trimmed.ends_with("=>"));
    let assignment = attached
        && last == '='
        && trimmed[..trimmed.len() - 1]
            .chars()
            .next_back()
            .is_some_and(|character| character.is_ascii_alphanumeric());
    if patch_header || redirect || assignment || "\"'`".contains(last) {
        return false;
    }
    if attached || SEPARATORS.contains(last) {
        return true;
    }
    let word = trimmed
        .rsplit(|character: char| character.is_whitespace() || SEPARATORS.contains(character))
        .next()
        .unwrap_or_default();
    let operator = word != "--" && !word.chars().any(char::is_alphanumeric);
    operator || CODE_KEYWORDS.contains(&word)
}
