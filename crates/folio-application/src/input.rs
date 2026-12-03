use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use folio_domain::{EntryKind, HandoffOutcome, PlanStatus, Priority, SearchKind, Size};

#[derive(Clone, Debug)]
pub struct NewTicket {
    pub title: String,
    pub body: String,
    pub priority: Priority,
    pub size: Option<Size>,
    pub parent: Option<String>,
    pub plan: Option<String>,
    pub tags: Vec<String>,
    pub note: String,
}

#[derive(Clone, Debug, Default)]
pub struct TicketUpdate {
    pub expected_updated_at: Option<DateTime<Utc>>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub priority: Option<Priority>,
    pub size: Option<Size>,
    pub note: Option<String>,
    pub tags: Option<Vec<String>>,
    pub parent: Option<Option<String>>,
    pub plan: Option<Option<String>>,
    pub archived: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct NewPlan {
    pub title: String,
    pub goal: String,
    pub ticket: Option<String>,
    pub status: PlanStatus,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct NewEntry {
    pub project: String,
    pub kind: EntryKind,
    pub ticket: Option<String>,
    pub plan: Option<String>,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub body: String,
    pub tags: Vec<String>,
    pub outcome: Option<HandoffOutcome>,
    pub meta: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct NewKnowledge {
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub meta: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct SearchQuery {
    pub text: String,
    pub project: Option<String>,
    pub kind: Option<SearchKind>,
}
