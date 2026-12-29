use crate::{DomainError, DomainResult, EntryKind, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SearchKind {
    Ticket,
    Plan,
    Decision,
    Interview,
    Feedback,
    Journal,
    Doc,
    Log,
    Handoff,
    Resolution,
    Knowledge,
}

impl SearchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SearchKind::Ticket => "ticket",
            SearchKind::Plan => "plan",
            SearchKind::Decision => "decision",
            SearchKind::Interview => "interview",
            SearchKind::Feedback => "feedback",
            SearchKind::Journal => "journal",
            SearchKind::Doc => "doc",
            SearchKind::Log => "log",
            SearchKind::Handoff => "handoff",
            SearchKind::Resolution => "resolution",
            SearchKind::Knowledge => "knowledge",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value.trim() {
            "ticket" => Ok(SearchKind::Ticket),
            "plan" => Ok(SearchKind::Plan),
            "decision" => Ok(SearchKind::Decision),
            "interview" => Ok(SearchKind::Interview),
            "feedback" => Ok(SearchKind::Feedback),
            "journal" => Ok(SearchKind::Journal),
            "doc" => Ok(SearchKind::Doc),
            "log" => Ok(SearchKind::Log),
            "handoff" => Ok(SearchKind::Handoff),
            "resolution" => Ok(SearchKind::Resolution),
            "knowledge" => Ok(SearchKind::Knowledge),
            other => Err(DomainError::Invalid {
                field: "search_kind",
                reason: format!("unknown search kind {other}"),
            }),
        }
    }

    pub fn from_entry(kind: EntryKind) -> Self {
        match kind {
            EntryKind::Journal => SearchKind::Journal,
            EntryKind::Doc => SearchKind::Doc,
            EntryKind::Log => SearchKind::Log,
            EntryKind::Handoff => SearchKind::Handoff,
            EntryKind::Resolution => SearchKind::Resolution,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub kind: SearchKind,
    pub id: Id,
    pub project_slug: Option<String>,
    pub slug: Option<String>,
    pub title: String,
    pub snippet: String,
    pub archived: bool,
}

const SNIPPET_CHARS: usize = 160;
const CHARS_BEFORE_MATCH: usize = 60;

pub fn search_snippet(title: &str, text: &str, needles: &[&str]) -> String {
    let words = without_title(title.trim(), text)
        .split_whitespace()
        .filter(|word| !word.chars().all(|letter| letter == '#'))
        .collect::<Vec<_>>()
        .join(" ");
    let letters: Vec<char> = words.chars().collect();
    let mut start = needles
        .iter()
        .filter_map(|needle| find_ignoring_case(&letters, needle))
        .min()
        .unwrap_or_default()
        .saturating_sub(CHARS_BEFORE_MATCH);
    if start > 0 {
        start += letters[start..start + CHARS_BEFORE_MATCH]
            .iter()
            .position(|letter| *letter == ' ')
            .map_or(0, |space| space + 1);
    }
    let end = (start + SNIPPET_CHARS).min(letters.len());
    let shown: String = letters[start..end].iter().collect();
    format!(
        "{}{}{}",
        if start > 0 { "…" } else { "" },
        shown.trim(),
        if end < letters.len() { "…" } else { "" }
    )
}

fn without_title<'a>(title: &str, text: &'a str) -> &'a str {
    let text = text.trim_start();
    let rest = text
        .strip_prefix(title)
        .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
        .unwrap_or(text)
        .trim_start();
    let (first, others) = rest.split_once('\n').unwrap_or((rest, ""));
    if first.trim_start_matches('#').trim() == title {
        others
    } else {
        rest
    }
}

fn find_ignoring_case(letters: &[char], needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let mut lower = String::new();
    let mut origins = Vec::new();
    for (index, letter) in letters.iter().enumerate() {
        for changed in letter.to_lowercase() {
            lower.push(changed);
            origins.resize(lower.len(), index);
        }
    }
    lower
        .find(&needle.to_lowercase())
        .map(|position| origins[position])
}
