use folio_application::ports::{SyncReport, SyncStatus};
use folio_domain::{Entry, Knowledge, Plan, Project, SearchHit, Ticket};

pub fn project(project: &Project) {
    println!("{}  {}", project.slug, project.name);
    if !project.description.is_empty() {
        println!("  {}", project.description);
    }
    println!("  id: {}", project.id);
}

pub fn project_list(projects: &[Project]) {
    if projects.is_empty() {
        println!("no projects");
        return;
    }
    for project in projects {
        println!("{:<28} {}", project.slug.as_str(), project.name);
    }
}

pub fn ticket(ticket: &Ticket) {
    println!("{}  {}", ticket.slug, ticket.title);
    print!("  {}  {}", ticket.status.as_str(), ticket.priority.as_str());
    if let Some(size) = ticket.size {
        print!("  size {}", size.points());
    }
    if !ticket.tags.is_empty() {
        print!("  {}", ticket.tags.join(","));
    }
    println!();
    if !ticket.note.is_empty() {
        println!("  note: {}", ticket.note);
    }
    if !ticket.resolution.is_empty() {
        println!("  resolution: {}", ticket.resolution);
    }
    println!("  id: {}", ticket.id);
    if !ticket.body.is_empty() {
        println!();
        println!("{}", ticket.body);
    }
}

pub fn ticket_list(tickets: &[Ticket]) {
    if tickets.is_empty() {
        println!("no tickets");
        return;
    }
    for ticket in tickets {
        println!(
            "{:<12} {:<6} {:<28} {}",
            ticket.status.as_str(),
            ticket.priority.as_str(),
            ticket.slug.as_str(),
            ticket.title
        );
    }
}

pub fn plan(plan: &Plan) {
    println!("{}  {}", plan.slug, plan.title);
    println!("  {}  id: {}", plan.status.as_str(), plan.id);
    if !plan.goal.is_empty() {
        println!();
        println!("{}", plan.goal);
    }
}

pub fn plan_list(plans: &[Plan]) {
    if plans.is_empty() {
        println!("no plans");
        return;
    }
    for plan in plans {
        println!(
            "{:<10} {:<28} {}",
            plan.status.as_str(),
            plan.slug.as_str(),
            plan.title
        );
    }
}

pub fn entry(entry: &Entry) {
    let label = entry
        .slug
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_else(|| entry.id.to_string());
    if entry.title.is_empty() {
        println!("{}  {}", entry.kind.as_str(), label);
    } else {
        println!("{}  {}  {}", entry.kind.as_str(), label, entry.title);
    }
    println!(
        "  {}  id: {}",
        entry.created_at.format("%Y-%m-%d %H:%M"),
        entry.id
    );
    if !entry.body.is_empty() {
        println!();
        println!("{}", entry.body);
    }
}

pub fn entry_list(entries: &[Entry]) {
    if entries.is_empty() {
        println!("no entries");
        return;
    }
    for entry in entries {
        let label = entry
            .slug
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| entry.id.to_string());
        let title = if entry.title.is_empty() {
            entry.body.lines().next().unwrap_or_default()
        } else {
            entry.title.as_str()
        };
        println!(
            "{:<10} {:<18} {:<24} {}",
            entry.kind.as_str(),
            label,
            entry.created_at.format("%Y-%m-%d %H:%M"),
            title
        );
    }
}

pub fn knowledge(note: &Knowledge) {
    println!("{}  {}", note.slug, note.title);
    println!("  id: {}", note.id);
    if !note.body.is_empty() {
        println!();
        println!("{}", note.body);
    }
}

pub fn knowledge_list(notes: &[Knowledge]) {
    if notes.is_empty() {
        println!("no knowledge");
        return;
    }
    for note in notes {
        println!("{:<28} {}", note.slug.as_str(), note.title);
    }
}

pub fn search_hits(hits: &[SearchHit]) {
    if hits.is_empty() {
        println!("no matches");
        return;
    }
    for hit in hits {
        let where_ = hit
            .project_slug
            .as_deref()
            .map(|project| format!("{project}/"))
            .unwrap_or_default();
        let slug = hit.slug.as_deref().unwrap_or("");
        println!(
            "{:<10} {}{}  {}",
            hit.kind.as_str(),
            where_,
            slug,
            hit.title
        );
        if !hit.snippet.is_empty() {
            println!("  {}", hit.snippet);
        }
    }
}

pub fn sync_status(status: &SyncStatus) {
    if !status.is_repo {
        println!("not a git repository");
        return;
    }
    println!("branch: {}", status.branch.as_deref().unwrap_or("unborn"));
    println!("dirty: {}", status.dirty);
    println!("ahead: {}  behind: {}", status.ahead, status.behind);
    if !status.conflicts.is_empty() {
        println!("conflicts:");
        for conflict in &status.conflicts {
            println!("  {conflict}");
        }
    }
}

pub fn sync_report(report: &SyncReport) {
    println!("{}", report.message);
    if !report.conflicts.is_empty() {
        println!("conflicts:");
        for conflict in &report.conflicts {
            println!("  {conflict}");
        }
    }
}
