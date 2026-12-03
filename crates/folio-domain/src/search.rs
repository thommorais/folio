use crate::{EntryKind, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SearchKind {
    Ticket,
    Plan,
    Decision,
    Interview,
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
            SearchKind::Journal => "journal",
            SearchKind::Doc => "doc",
            SearchKind::Log => "log",
            SearchKind::Handoff => "handoff",
            SearchKind::Resolution => "resolution",
            SearchKind::Knowledge => "knowledge",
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
