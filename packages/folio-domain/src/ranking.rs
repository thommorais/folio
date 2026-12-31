use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use crate::{Id, Priority, Size, Status, Ticket};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Startable {
    pub ticket: Ticket,
    pub waiting: usize,
}

pub fn startable(tickets: &[Ticket], parent: Option<&Id>) -> Vec<Startable> {
    let unfinished: HashMap<&Id, &Ticket> = tickets
        .iter()
        .filter(|ticket| !ticket.audit.archived && !ticket.status.is_terminal())
        .map(|ticket| (&ticket.id, ticket))
        .collect();
    let mut waiting: HashMap<&Id, Vec<&Ticket>> = HashMap::new();
    let mut parents: HashSet<&Id> = HashSet::new();
    for ticket in unfinished.values().copied() {
        parents.extend(&ticket.parent_id);
        for blocker in &ticket.depends_on {
            waiting.entry(blocker).or_default().push(ticket);
        }
    }
    let mut ready: Vec<&Ticket> = unfinished
        .values()
        .copied()
        .filter(|ticket| {
            matches!(ticket.status, Status::Open | Status::Pending)
                && ticket.assignee.is_empty()
                && !parents.contains(&ticket.id)
                && !ticket
                    .depends_on
                    .iter()
                    .any(|id| unfinished.contains_key(id))
                && parent.is_none_or(|parent| ticket.parent_id.as_ref() == Some(parent))
        })
        .collect();
    let count = |ticket: &Ticket| waiting.get(&ticket.id).map_or(0, Vec::len);
    ready.sort_by_cached_key(|ticket| {
        (
            Reverse(inherited_priority(ticket, &waiting)),
            Reverse(count(ticket)),
            ticket.size.map_or(u8::MAX, Size::points),
            ticket.created_at,
            ticket.id.clone(),
        )
    });
    ready
        .into_iter()
        .map(|ticket| Startable {
            ticket: ticket.clone(),
            waiting: count(ticket),
        })
        .collect()
}

fn inherited_priority(ticket: &Ticket, waiting: &HashMap<&Id, Vec<&Ticket>>) -> Priority {
    let mut highest = ticket.priority;
    let mut seen = HashSet::from([&ticket.id]);
    let mut queue = vec![&ticket.id];
    while let Some(id) = queue.pop() {
        for next in waiting.get(id).into_iter().flatten() {
            if seen.insert(&next.id) {
                highest = highest.max(next.priority);
                queue.push(&next.id);
            }
        }
    }
    highest
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};

    use super::*;
    use crate::Slug;

    fn id(name: &str) -> Id {
        Id::new(name)
    }

    fn at(minute: i64) -> DateTime<Utc> {
        DateTime::UNIX_EPOCH + TimeDelta::minutes(minute)
    }

    fn ticket(name: &str, age: i64) -> Ticket {
        Ticket::create(
            id(name),
            id("project"),
            Slug::parse(name).unwrap(),
            name,
            "",
            Priority::Medium,
            None,
            None,
            None,
            Vec::new(),
            "",
            at(age),
        )
        .unwrap()
    }

    fn ranked(tickets: &[Ticket]) -> Vec<String> {
        slugs(startable(tickets, None))
    }

    fn slugs(ready: Vec<Startable>) -> Vec<String> {
        ready.iter().map(|r| r.ticket.slug.to_string()).collect()
    }

    #[test]
    fn only_open_and_pending_tickets_can_start() {
        let tickets: Vec<Ticket> = [
            ("open", Status::Open),
            ("pending", Status::Pending),
            ("doing", Status::InProgress),
            ("blocked", Status::Blocked),
            ("done", Status::Done),
            ("cancelled", Status::Cancelled),
        ]
        .into_iter()
        .enumerate()
        .map(|(n, (name, status))| Ticket {
            status,
            ..ticket(name, n as i64)
        })
        .collect();

        assert_eq!(ranked(&tickets), ["open", "pending"]);
    }

    #[test]
    fn a_taken_or_archived_ticket_cannot_start() {
        let mut archived = ticket("archived", 0);
        archived.audit.archived = true;
        let taken = Ticket {
            assignee: "ana".into(),
            ..ticket("taken", 1)
        };

        assert_eq!(ranked(&[archived, taken, ticket("free", 2)]), ["free"]);
    }

    #[test]
    fn an_unfinished_blocker_holds_a_ticket_back() {
        let done = Ticket {
            status: Status::Done,
            ..ticket("done", 0)
        };
        let mut archived = ticket("archived", 1);
        archived.audit.archived = true;
        let waits = Ticket {
            depends_on: vec![id("done"), id("first")],
            ..ticket("waits", 2)
        };
        let ready = Ticket {
            depends_on: vec![id("done"), id("archived"), id("deleted")],
            ..ticket("ready", 3)
        };

        assert_eq!(
            ranked(&[done, archived, waits, ready, ticket("first", 4)]),
            ["first", "ready"]
        );
    }

    #[test]
    fn a_ticket_with_unfinished_children_gives_way_to_them() {
        let child = |name: &str, parent: &str, status| Ticket {
            parent_id: Some(id(parent)),
            status,
            ..ticket(name, 5)
        };

        assert_eq!(
            ranked(&[
                ticket("feature", 0),
                child("part", "feature", Status::Open),
                ticket("finished-parts", 1),
                child("old-part", "finished-parts", Status::Done),
            ]),
            ["finished-parts", "part"]
        );
    }

    #[test]
    fn priority_comes_first_then_what_it_unblocks_then_size_then_age() {
        let high = Ticket {
            priority: Priority::High,
            ..ticket("high", 9)
        };
        let low = Ticket {
            priority: Priority::Low,
            size: Some(Size::One),
            ..ticket("low", 0)
        };
        let small = Ticket {
            size: Some(Size::One),
            ..ticket("small", 8)
        };
        let large = Ticket {
            size: Some(Size::Eight),
            ..ticket("large", 7)
        };
        let waits = Ticket {
            depends_on: vec![id("unblocks")],
            ..ticket("waits", 3)
        };

        assert_eq!(
            ranked(&[
                ticket("newer", 6),
                ticket("older", 5),
                low,
                large,
                small,
                waits,
                ticket("unblocks", 9),
                high,
            ]),
            [
                "high", "unblocks", "small", "large", "older", "newer", "low"
            ]
        );
    }

    #[test]
    fn a_ticket_takes_the_priority_of_what_waits_on_it_through_the_chain() {
        let base = Ticket {
            priority: Priority::Low,
            ..ticket("base", 9)
        };
        let middle = Ticket {
            depends_on: vec![id("base")],
            ..ticket("middle", 1)
        };
        let urgent = Ticket {
            priority: Priority::High,
            depends_on: vec![id("middle")],
            ..ticket("urgent", 2)
        };
        let finished = Ticket {
            priority: Priority::High,
            status: Status::Done,
            depends_on: vec![id("plain-low")],
            ..ticket("finished", 3)
        };
        let plain_low = Ticket {
            priority: Priority::Low,
            ..ticket("plain-low", 0)
        };

        assert_eq!(
            ranked(&[
                plain_low,
                finished,
                ticket("medium", 0),
                base,
                middle,
                urgent
            ]),
            ["base", "medium", "plain-low"]
        );
    }

    #[test]
    fn a_dependency_loop_ends() {
        let left = Ticket {
            depends_on: vec![id("right"), id("root")],
            ..ticket("left", 0)
        };
        let right = Ticket {
            depends_on: vec![id("left")],
            ..ticket("right", 1)
        };

        assert_eq!(ranked(&[left, right, ticket("root", 2)]), ["root"]);
    }

    #[test]
    fn a_parent_limits_the_list_and_still_counts_tickets_outside_it() {
        let child = |name: &str, age| Ticket {
            parent_id: Some(id("feature")),
            ..ticket(name, age)
        };
        let outside = Ticket {
            depends_on: vec![id("second")],
            ..ticket("outside", 0)
        };
        let tickets = [
            ticket("feature", 0),
            child("first", 1),
            child("second", 2),
            outside,
            ticket("other", 0),
        ];

        let ready = startable(&tickets, Some(&id("feature")));
        assert_eq!([ready[0].waiting, ready[1].waiting], [1, 0]);
        assert_eq!(slugs(ready), ["second", "first"]);
    }
}
