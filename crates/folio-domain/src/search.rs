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
}
