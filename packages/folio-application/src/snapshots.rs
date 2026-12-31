use std::collections::HashMap;

use chrono::{DateTime, Utc};
use folio_domain::{DomainResult, SessionActor, SessionEvent, SessionEventKind};
use serde_json::{Value, json};

use crate::capture::touches_files;
use crate::transcript::DERIVED;

pub struct WorkTreeState {
    pub head: String,
    pub files: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum TurnEnds {
    Confirmed,
    All,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PendingTurn {
    pub end: u32,
    pub worked_at: DateTime<Utc>,
    pub overwritten: bool,
    pub last: bool,
}

pub(crate) fn taken(state: &WorkTreeState, turn: Option<u32>) -> Value {
    json!({
        "base_commit": state.head,
        "dirty": !state.files.is_empty(),
        "files": state.files,
        "turn_seq": turn,
    })
}

pub(crate) fn missing(turn: u32) -> Value {
    json!({"turn_seq": turn, "missing": true})
}

pub(crate) fn snapshot_event(
    seq: u32,
    at: DateTime<Utc>,
    payload: &Value,
) -> DomainResult<SessionEvent> {
    SessionEvent::create(
        seq,
        SessionEventKind::Snapshot,
        SessionActor::Tool,
        at,
        payload.to_string(),
        format!("snapshot:{at}#{seq}"),
        0,
        None,
        false,
        DERIVED,
        "",
    )
}

pub fn carry_snapshots(earlier: &[SessionEvent], events: &mut Vec<SessionEvent>) {
    let moves = Moves::between(earlier, events);
    for snapshot in earlier.iter().filter(|event| is_snapshot(event)) {
        let mut snapshot = snapshot.clone();
        let mut payload: Value = serde_json::from_str(&snapshot.payload).unwrap_or(Value::Null);
        if let Some(turn) = turn_of(&payload) {
            payload["turn_seq"] = moves.apply(turn).into();
            snapshot.payload = payload.to_string();
        }
        snapshot.seq = events.len() as u32 + 1;
        events.push(snapshot);
    }
}

struct Moves {
    reached: Vec<(u32, u32)>,
}

impl Moves {
    fn between(earlier: &[SessionEvent], events: &[SessionEvent]) -> Self {
        let last: HashMap<&str, u32> = events
            .iter()
            .filter(|event| comes_from_a_line(event))
            .map(|event| (event.raw_hash.as_str(), event.seq))
            .collect();
        let mut furthest = 0;
        let reached = earlier
            .iter()
            .filter(|event| comes_from_a_line(event))
            .filter_map(|event| {
                furthest = furthest.max(*last.get(event.raw_hash.as_str())?);
                Some((event.seq, furthest))
            })
            .collect();
        Self { reached }
    }

    fn apply(&self, turn: u32) -> Option<u32> {
        let covered = self.reached.partition_point(|(seq, _)| *seq < turn);
        let (_, furthest) = self.reached.get(covered.checked_sub(1)?)?;
        Some(furthest + 1)
    }
}

fn comes_from_a_line(event: &SessionEvent) -> bool {
    !matches!(
        event.kind,
        SessionEventKind::Snapshot | SessionEventKind::TurnEnd
    ) && !matches!(event.raw_hash.as_str(), "" | DERIVED)
}

fn is_snapshot(event: &SessionEvent) -> bool {
    event.kind == SessionEventKind::Snapshot
}

fn turn_of(payload: &Value) -> Option<u32> {
    u32::try_from(payload["turn_seq"].as_u64()?).ok()
}

pub fn pending_turns(events: &[SessionEvent], ends: TurnEnds) -> Vec<PendingTurn> {
    let payloads: Vec<Value> = events
        .iter()
        .map(|event| serde_json::from_str(&event.payload).unwrap_or(Value::Null))
        .collect();
    let edits: Vec<u32> = events
        .iter()
        .zip(&payloads)
        .filter(|(event, payload)| {
            event.kind == SessionEventKind::ToolCall
                && payload["name"].as_str().is_some_and(touches_files)
        })
        .map(|(event, _)| event.seq)
        .collect();
    let snapshots: Vec<u32> = events
        .iter()
        .zip(&payloads)
        .filter(|(event, _)| is_snapshot(event))
        .filter_map(|(_, payload)| turn_of(payload))
        .collect();
    let turns: Vec<(u32, DateTime<Utc>)> = events
        .iter()
        .zip(&payloads)
        .filter(|(event, payload)| {
            event.kind == SessionEventKind::TurnEnd
                && !(ends == TurnEnds::Confirmed && payload["status"] == "open")
        })
        .map(|(event, _)| (event.seq, event.at))
        .collect();
    let mut previous = 0;
    let mut pending = Vec::new();
    for (index, (end, closed_at)) in turns.iter().copied().enumerate() {
        let covered = snapshots
            .iter()
            .copied()
            .filter(|seq| *seq > previous && *seq <= end)
            .max()
            .unwrap_or(0);
        let touched = edits
            .iter()
            .any(|seq| *seq > previous && *seq >= covered && *seq < end);
        if touched {
            pending.push(PendingTurn {
                end,
                worked_at: events
                    .iter()
                    .rfind(|event| event.seq > previous && event.seq < end)
                    .map_or(closed_at, |event| event.at),
                overwritten: edits.iter().any(|seq| *seq > end),
                last: index + 1 == turns.len(),
            });
        }
        previous = end;
    }
    pending
}
