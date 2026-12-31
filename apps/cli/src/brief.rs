use folio_application::{Overview, Progress};

use crate::compact::waiting;
use crate::context::{cut, one_line};
use crate::output::reason;

const ROWS: [usize; 4] = [5, 3, 1, 0];
const GOAL_CHARS: usize = 300;
const DETAIL_CHARS: usize = 160;

pub fn render(overview: &Overview, room: usize) -> String {
    ROWS.into_iter()
        .map(|rows| text(overview, rows))
        .find(|text| text.chars().count() <= room)
        .unwrap_or_default()
}

fn text(overview: &Overview, rows: usize) -> String {
    let project = &overview.project;
    let mut lines = vec![row(
        &format!("project: {}", project.slug),
        &project.description,
        GOAL_CHARS,
    )];
    if overview.progress == Progress::default() {
        lines.push("no tickets".to_string());
    } else {
        lines.push(format!(
            "{} of {} tickets done, {} can start",
            overview.progress.done, overview.progress.total, overview.can_start
        ));
    }
    let in_progress = overview
        .in_progress
        .iter()
        .map(|item| (item.ticket.slug.as_str(), item.state.clone()));
    section(&mut lines, "in progress", in_progress, rows);
    let blocked = overview
        .blocked
        .iter()
        .map(|item| (item.ticket.slug.as_str(), reason(item)));
    section(&mut lines, "blocked", blocked, rows);
    let next = overview.next.iter().map(|item| {
        let priority = item.ticket.priority.as_str();
        let detail = match waiting(item.waiting) {
            Some(waiting) => format!("{priority}, {waiting}"),
            None => priority.to_string(),
        };
        (item.ticket.slug.as_str(), detail)
    });
    section(&mut lines, "next", next, overview.next.len());
    lines.iter().map(|line| format!("\n{line}")).collect()
}

fn section<'a>(
    lines: &mut Vec<String>,
    title: &str,
    items: impl ExactSizeIterator<Item = (&'a str, String)>,
    rows: usize,
) {
    let total = items.len();
    if total == 0 {
        return;
    }
    if rows == 0 {
        lines.push(format!("{title}: {total}"));
        return;
    }
    lines.push(format!("{title}:"));
    for (slug, detail) in items.take(rows) {
        lines.push(row(&format!("- {slug}"), &detail, DETAIL_CHARS));
    }
    if total > rows {
        lines.push(format!("- {} more", total - rows));
    }
}

fn row(name: &str, detail: &str, max: usize) -> String {
    let (detail, _) = cut(&one_line(detail), max);
    if detail.is_empty() {
        name.to_string()
    } else {
        format!("{name} — {detail}")
    }
}
