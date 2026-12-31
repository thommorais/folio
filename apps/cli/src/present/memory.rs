use chrono::{DateTime, Utc};
use folio_application::{Crystal, Linked, Pinned, Proposal};
use folio_domain::flags::Flag;
use serde::Serialize;

#[derive(Serialize)]
pub struct FlagView<'a> {
    pub kind: &'static str,
    pub record: &'static str,
    pub id: &'a str,
    pub slug: &'a str,
    pub title: &'a str,
    pub reason: &'a str,
    pub at: DateTime<Utc>,
}

impl<'a> From<&'a Flag> for FlagView<'a> {
    fn from(flag: &'a Flag) -> Self {
        Self {
            kind: flag.kind.as_str(),
            record: flag.record,
            id: &flag.id,
            slug: &flag.slug,
            title: &flag.title,
            reason: &flag.reason,
            at: flag.at,
        }
    }
}

#[derive(Serialize)]
pub struct LinkView<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub kind: &'static str,
    pub reason: &'a str,
    pub created_by: &'a str,
    pub created_at: DateTime<Utc>,
}

impl<'a> From<&'a Linked> for LinkView<'a> {
    fn from(link: &'a Linked) -> Self {
        Self {
            from: &link.from,
            to: &link.to,
            kind: link.relation.kind.as_str(),
            reason: &link.relation.reason,
            created_by: &link.relation.created_by,
            created_at: link.relation.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct ProposalView<'a> {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub title: &'a str,
    pub attribution: &'a str,
    pub state: &'static str,
}

impl<'a> ProposalView<'a> {
    pub fn new(proposal: &'a Proposal, applied: bool) -> Self {
        Self {
            kind: proposal.candidate.kind.as_str(),
            title: &proposal.candidate.title,
            attribution: &proposal.candidate.attribution,
            state: match (proposal.exists, applied) {
                (true, _) => "exists",
                (false, true) => "written",
                (false, false) => "proposed",
            },
        }
    }
}

#[derive(Serialize)]
pub struct CrystalView<'a> {
    pub slug: String,
    pub title: &'a str,
    pub state: &'static str,
    pub sources: usize,
    pub stale: bool,
}

impl<'a> From<&'a Crystal> for CrystalView<'a> {
    fn from(crystal: &'a Crystal) -> Self {
        Self {
            slug: crystal
                .doc
                .slug
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default(),
            title: &crystal.doc.title,
            state: crystal.state.as_str(),
            sources: crystal.sources,
            stale: crystal.stale,
        }
    }
}

#[derive(Serialize)]
pub struct PinView<'a> {
    pub kind: &'static str,
    pub id: &'a str,
    pub slug: &'a str,
    pub title: &'a str,
}

impl<'a> From<&'a Pinned> for PinView<'a> {
    fn from(item: &'a Pinned) -> Self {
        Self {
            kind: item.kind,
            id: &item.id,
            slug: &item.slug,
            title: &item.title,
        }
    }
}

#[derive(Serialize)]
pub struct TransferView<'a> {
    pub action: &'static str,
    pub project: &'a str,
    pub files: usize,
    pub held_rules: &'a [String],
}
