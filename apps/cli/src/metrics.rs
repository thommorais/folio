use chrono::{DateTime, Duration, Utc};
use folio_domain::{Entry, EntryKind, Session, Status, Ticket};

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
        let mut minutes = self.minutes_to_first_log.clone();
        minutes.sort_unstable();
        let middle = minutes.len() / 2;
        match minutes.len() {
            0 => None,
            length if length % 2 == 1 => Some(minutes[middle]),
            _ => Some((minutes[middle - 1] + minutes[middle]) / 2),
        }
    }
}
