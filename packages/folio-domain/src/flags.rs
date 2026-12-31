use chrono::{DateTime, Duration, Utc};

use crate::verification::{Verification, verification};
use crate::{Decision, Entry, EntryKind, Session, Status, Ticket};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagKind {
    Stale,
    Unverified,
    Orphan,
    Drift,
}

impl FlagKind {
    pub fn as_str(self) -> &'static str {
        match self {
            FlagKind::Stale => "stale",
            FlagKind::Unverified => "unverified",
            FlagKind::Orphan => "orphan",
            FlagKind::Drift => "drift",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    pub kind: FlagKind,
    pub record: &'static str,
    pub id: String,
    pub slug: String,
    pub title: String,
    pub reason: String,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug)]
pub struct FlagLimits {
    pub stale_days: i64,
    pub orphan_days: i64,
    pub unverified_days: i64,
}

impl Default for FlagLimits {
    fn default() -> Self {
        Self {
            stale_days: 90,
            orphan_days: 7,
            unverified_days: 30,
        }
    }
}

pub struct FlagSources<'a> {
    pub tickets: &'a [Ticket],
    pub entries: &'a [Entry],
    pub decisions: &'a [Decision],
    pub sessions: &'a [Session],
}

fn stale_reason(
    tickets: &[Ticket],
    ticket: Option<&crate::Id>,
    updated: DateTime<Utc>,
    cutoff: DateTime<Utc>,
) -> Option<String> {
    let ticket = tickets.iter().find(|item| Some(&item.id) == ticket)?;
    let closed = ticket.closed_at?;
    (ticket.status.is_terminal() && updated <= cutoff && updated <= closed)
        .then(|| format!("not updated since before {} closed", ticket.slug))
}

fn stale(sources: &FlagSources, now: DateTime<Utc>, limits: FlagLimits) -> Vec<Flag> {
    let cutoff = now - Duration::days(limits.stale_days);
    let docs = sources
        .entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Doc && !entry.audit.archived)
        .filter_map(|entry| {
            let reason = stale_reason(
                sources.tickets,
                entry.ticket_id.as_ref(),
                entry.updated_at,
                cutoff,
            )?;
            Some(Flag {
                kind: FlagKind::Stale,
                record: "doc",
                id: entry.id.to_string(),
                slug: entry
                    .slug
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                title: entry.title.clone(),
                reason,
                at: entry.updated_at,
            })
        });
    let decisions = sources
        .decisions
        .iter()
        .filter(|decision| !decision.audit.archived && decision.status.in_force())
        .filter_map(|decision| {
            let reason = stale_reason(
                sources.tickets,
                decision.issue_id.as_ref(),
                decision.updated_at,
                cutoff,
            )?;
            Some(Flag {
                kind: FlagKind::Stale,
                record: "decision",
                id: decision.id.to_string(),
                slug: decision.number.to_string(),
                title: decision.content.title.clone(),
                reason,
                at: decision.updated_at,
            })
        });
    docs.chain(decisions).collect()
}

fn unverified(sources: &FlagSources, now: DateTime<Utc>, limits: FlagLimits) -> Vec<Flag> {
    if !sources
        .entries
        .iter()
        .any(|entry| entry.verify_run().is_some())
    {
        return Vec::new();
    }
    let since = now - Duration::days(limits.unverified_days);
    sources
        .tickets
        .iter()
        .filter(|ticket| ticket.status == Status::Done && !ticket.audit.archived)
        .filter_map(|ticket| {
            let closed = ticket.closed_at.filter(|closed| *closed >= since)?;
            let runs = sources
                .entries
                .iter()
                .filter(|entry| entry.ticket_id.as_ref() == Some(&ticket.id))
                .filter_map(Entry::verify_run);
            let reason = match verification(runs) {
                Verification::Passed => return None,
                Verification::Failed { .. } => "closed although the last run of a check failed",
                Verification::Incomplete { .. } => "closed before every check ran",
                Verification::Missing => "closed with no passing verify run",
            };
            Some(Flag {
                kind: FlagKind::Unverified,
                record: "ticket",
                id: ticket.id.to_string(),
                slug: ticket.slug.to_string(),
                title: ticket.title.clone(),
                reason: reason.to_string(),
                at: closed,
            })
        })
        .collect()
}

fn orphan(sources: &FlagSources, now: DateTime<Utc>, limits: FlagLimits) -> Vec<Flag> {
    let cutoff = now - Duration::days(limits.orphan_days);
    sources
        .sessions
        .iter()
        .filter(|session| {
            session.ticket_id.is_none() && !session.audit.archived && session.started_at <= cutoff
        })
        .map(|session| Flag {
            kind: FlagKind::Orphan,
            record: "session",
            id: session.id.to_string(),
            slug: session.source_session_id.clone(),
            title: session.title.clone(),
            reason: "session attached to no ticket".to_string(),
            at: session.started_at,
        })
        .collect()
}

pub fn drift(ticket: &Ticket, handoff: &Entry, branch: &str) -> Option<Flag> {
    let written_on = &handoff.branch;
    (!written_on.is_empty() && written_on != branch).then(|| Flag {
        kind: FlagKind::Drift,
        record: "ticket",
        id: ticket.id.to_string(),
        slug: ticket.slug.to_string(),
        title: ticket.title.clone(),
        reason: format!("handoff was written on {written_on}, this checkout is on {branch}"),
        at: handoff.created_at,
    })
}

pub fn flags(sources: &FlagSources, now: DateTime<Utc>, limits: FlagLimits) -> Vec<Flag> {
    let mut found = stale(sources, now, limits);
    found.extend(unverified(sources, now, limits));
    found.extend(orphan(sources, now, limits));
    found.sort_by_key(|flag| std::cmp::Reverse(flag.at));
    found
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use chrono::{DateTime, Duration, Utc};

    use super::{FlagKind, FlagLimits, FlagSources, flags};
    use crate::{Entry, EntryKind, Id, Priority, Slug, Status, Ticket};

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-06-01T00:00:00Z")
            .unwrap()
            .to_utc()
    }

    fn ticket(id: &str, closed_days_ago: i64) -> Ticket {
        let created = now() - Duration::days(400);
        let mut ticket = Ticket::create(
            Id::new(id),
            Id::new("p"),
            Slug::parse(id).unwrap(),
            id,
            "",
            Priority::Medium,
            None,
            None,
            None,
            Vec::new(),
            "",
            created,
        )
        .unwrap();
        ticket
            .resolve("done", now() - Duration::days(closed_days_ago))
            .unwrap();
        ticket
    }

    fn entry(
        id: &str,
        kind: EntryKind,
        ticket: &str,
        days_ago: i64,
        meta: &[(&str, &str)],
    ) -> Entry {
        let meta: BTreeMap<String, String> = meta
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        Entry::create(
            Id::new(id),
            Id::new("p"),
            Some(Id::new(ticket)),
            None,
            kind,
            Some(Slug::parse(id).unwrap()),
            id,
            "body",
            Vec::new(),
            meta,
            now() - Duration::days(days_ago),
        )
        .unwrap()
    }

    fn found(tickets: &[Ticket], entries: &[Entry]) -> Vec<(FlagKind, String)> {
        let sources = FlagSources {
            tickets,
            entries,
            decisions: &[],
            sessions: &[],
        };
        flags(&sources, now(), FlagLimits::default())
            .into_iter()
            .map(|flag| (flag.kind, flag.slug))
            .collect()
    }

    #[test]
    fn an_old_doc_of_a_closed_ticket_is_stale() {
        let tickets = [ticket("old", 100)];
        let entries = [
            entry("forgotten", EntryKind::Doc, "old", 200, &[]),
            entry("touched", EntryKind::Doc, "old", 10, &[]),
        ];

        assert_eq!(
            found(&tickets, &entries),
            [(FlagKind::Stale, "forgotten".to_string())]
        );
    }

    #[test]
    fn a_closed_ticket_without_a_passing_run_is_unverified_once_the_project_verifies() {
        let tickets = [ticket("checked", 2), ticket("unchecked", 3)];
        let run = [
            ("source", "folio-verify"),
            ("run_id", "r"),
            ("passed", "3"),
            ("failed", "0"),
        ];

        assert_eq!(found(&tickets, &[]), []);
        assert_eq!(
            found(
                &tickets,
                &[entry("run", EntryKind::Log, "checked", 4, &run)]
            ),
            [(FlagKind::Unverified, "unchecked".to_string())]
        );
        assert_eq!(Status::Done, tickets[0].status);
    }

    #[test]
    fn a_passing_check_does_not_clear_a_failed_one_of_a_closed_ticket() {
        let tickets = [ticket("work", 2)];
        let run = |id: &'static str, days: i64, checks: &'static str, failed: &'static str| {
            let meta = [
                ("source", "folio-verify"),
                ("run_id", id),
                ("passed", "1"),
                ("failed", failed),
                ("checks", checks),
            ];
            entry(id, EntryKind::Log, "work", days, &meta)
        };
        let failed = run("a", 5, "types=pass,test=fail", "1");
        let lint = run("b", 4, "lint=pass,ui=not_configured,security=skipped", "0");
        let test = run("c", 3, "test=pass", "0");
        let flagged = [(FlagKind::Unverified, "work".to_string())];

        assert_eq!(found(&tickets, &[failed.clone(), lint.clone()]), flagged);
        assert_eq!(found(&tickets, &[lint.clone(), test.clone()]), flagged);
        assert_eq!(found(&tickets, &[failed, lint, test]), []);
    }
}
