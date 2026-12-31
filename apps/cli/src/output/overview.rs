use folio_application::{Held, Overview, Progress};
use folio_domain::{Startable, Ticket};

use super::{emit, is_json};
use crate::compact::{truncate_chars, waiting};
use crate::present::OverviewView;

const LISTED: usize = 10;
const STATE_CHARS: usize = 160;

pub fn overview(overview: &Overview) {
    if is_json() {
        emit(&OverviewView::from(overview));
        return;
    }
    let project = &overview.project;
    println!("{}  {}", project.slug, project.name);
    if !project.description.is_empty() {
        println!("  goal: {}", project.description);
    }
    if overview.progress == Progress::default() {
        println!("  no tickets");
    } else {
        println!(
            "  {} of {} tickets done, {} can start",
            overview.progress.done, overview.progress.total, overview.can_start
        );
    }
    section("in progress", &overview.in_progress, |item| {
        (&item.ticket, truncate_chars(&item.state, STATE_CHARS))
    });
    section("blocked", &overview.blocked, |item| {
        (&item.ticket, reason(item))
    });
    section("open features", &overview.features, |item| {
        (
            &item.ticket,
            format!("{} of {} done", item.progress.done, item.progress.total),
        )
    });
    if !overview.next.is_empty() {
        println!("\nnext:");
        startable(&overview.next);
    }
}

pub fn startable(ready: &[Startable]) {
    for item in ready {
        let ticket = &item.ticket;
        println!(
            "  {:<6}  {}  {}",
            ticket.priority.as_str(),
            ticket.slug,
            ticket.title
        );
        if let Some(waiting) = waiting(item.waiting) {
            println!("    {waiting}");
        }
    }
}

fn section<T>(title: &str, items: &[T], describe: impl Fn(&T) -> (&Ticket, String)) {
    if items.is_empty() {
        return;
    }
    println!("\n{title}:");
    for item in items.iter().take(LISTED) {
        let (ticket, detail) = describe(item);
        println!("  {}  {}", ticket.slug, ticket.title);
        if !detail.is_empty() {
            println!("    {detail}");
        }
    }
    if items.len() > LISTED {
        println!("  {} more", items.len() - LISTED);
    }
}

pub fn reason(held: &Held) -> String {
    if !held.blockers.is_empty() {
        let slugs: Vec<&str> = held
            .blockers
            .iter()
            .map(|blocker| blocker.slug.as_str())
            .collect();
        format!("waits on: {}", slugs.join(", "))
    } else if held.ticket.depends_on.is_empty() {
        "no blocker recorded".to_string()
    } else {
        "every blocker is finished".to_string()
    }
}
