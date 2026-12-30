use chrono::{DateTime, Duration, Utc};
use folio_domain::{Entry, EntryKind, Session, Status, Ticket};

use crate::usage::Event;

const STALE_DAYS: i64 = 14;

#[derive(Default)]
pub struct Loop {
    pub sessions: usize,
    pub written: usize,
    pub drafted: usize,
    pub stale: Vec<String>,
    minutes_to_first_log: Vec<i64>,
}

impl Loop {
    pub fn add(
        &mut self,
        tickets: &[Ticket],
        entries: &[Entry],
        sessions: &[Session],
        since: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) {
        let recent = |at: DateTime<Utc>| since.is_none_or(|since| at >= since);
        for session in sessions.iter().filter(|session| recent(session.started_at)) {
            self.sessions += 1;
            let mut handoffs = entries.iter().filter(|entry| {
                entry.kind == EntryKind::Handoff
                    && entry.meta.get("session") == Some(&session.source_session_id)
            });
            let Some(first) = handoffs.next() else {
                continue;
            };
            if !first.is_draft() || handoffs.any(|entry| !entry.is_draft()) {
                self.written += 1;
            } else {
                self.drafted += 1;
            }
        }
        for ticket in tickets {
            let logged: Vec<DateTime<Utc>> = entries
                .iter()
                .filter(|entry| {
                    entry.kind == EntryKind::Log && entry.ticket_id.as_ref() == Some(&ticket.id)
                })
                .map(|entry| entry.created_at)
                .collect();
            if ticket.status == Status::InProgress {
                let active = logged.iter().copied().chain(ticket.started_at).max();
                if active.is_some_and(|at| now - at > Duration::days(STALE_DAYS)) {
                    self.stale.push(ticket.slug.to_string());
                }
            }
            if let Some(started) = ticket.started_at.filter(|at| recent(*at))
                && let Some(first) = logged.into_iter().filter(|at| *at >= started).min()
            {
                self.minutes_to_first_log
                    .push((first - started).num_minutes());
            }
        }
    }

    pub fn median_minutes_to_first_log(&self) -> Option<i64> {
        median(self.minutes_to_first_log.clone())
    }
}

pub struct Usage {
    pub resumes: usize,
    pub resumes_per_day: f64,
    pub median_resume_tokens: Option<i64>,
    pub claim_conflicts: usize,
}

pub fn usage(events: &[Event], since: Option<u32>, now: DateTime<Utc>) -> Usage {
    let window = since.map(|days| now - Duration::days(days.into()));
    let mut resumes = 0usize;
    let mut claim_conflicts = 0usize;
    let mut tokens = Vec::new();
    for event in events
        .iter()
        .filter(|event| window.is_none_or(|window| event.at() >= window))
    {
        match event {
            Event::Resume { tokens: size, .. } => {
                resumes += 1;
                tokens.extend(size.map(|size| size as i64));
            }
            Event::ClaimConflict { .. } => claim_conflicts += 1,
        }
    }
    let recorded = events
        .iter()
        .map(Event::at)
        .min()
        .map(|first| (now - first).num_days() + 1);
    let days = since.map(i64::from).or(recorded).unwrap_or(1).max(1);
    Usage {
        resumes,
        resumes_per_day: resumes as f64 / days as f64,
        median_resume_tokens: median(tokens),
        claim_conflicts,
    }
}

fn median(mut values: Vec<i64>) -> Option<i64> {
    values.sort_unstable();
    let middle = values.len() / 2;
    match values.len() {
        0 => None,
        length if length % 2 == 1 => Some(values[middle]),
        _ => Some((values[middle - 1] + values[middle]) / 2),
    }
}
