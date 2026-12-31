use folio_application::Resume;
use folio_domain::Entry;

const BUDGET: usize = 4_800;
const CHILDREN: usize = 5;
const CHILDREN_OVER_BUDGET: usize = 3;
const FINDINGS: usize = 5;
const LISTED: usize = 3;
const FIRST_STATE_LINE: usize = 400;

struct Handoff {
    header: String,
    body: Body,
}

struct Body {
    lines: Vec<String>,
    trimmable: Vec<usize>,
    trimmed: bool,
}

struct View {
    header: String,
    handoffs: Vec<Handoff>,
    children_title: String,
    children: Vec<String>,
    evidence: Vec<String>,
    pointers: Vec<(&'static str, Vec<String>)>,
    trim_note: String,
}

pub fn render(resume: &Resume) -> String {
    let mut view = View::new(resume);
    loop {
        let text = view.text();
        if text.chars().count() <= BUDGET || !view.shrink() {
            return text;
        }
    }
}

impl View {
    fn new(resume: &Resume) -> Self {
        let mut handoffs = Vec::new();
        match &resume.handoff {
            Some(entry) if entry.is_draft() => handoffs.push(Handoff::new("draft handoff", entry)),
            Some(entry) => handoffs.push(Handoff::new("handoff", entry)),
            None => {}
        }
        if let Some(entry) = &resume.written_handoff {
            handoffs.push(Handoff::new("written handoff", entry));
        }
        Self {
            header: header(resume),
            handoffs,
            children_title: format!(
                "Open children ({} of {} done)",
                resume.children.done, resume.children.total
            ),
            children: resume
                .open_work()
                .take(CHILDREN)
                .map(|child| {
                    format!(
                        "- {} — {}, {}",
                        child.slug,
                        child.status.as_str(),
                        child.priority.as_str()
                    )
                })
                .collect(),
            evidence: evidence(resume),
            pointers: pointers(resume),
            trim_note: format!("state trimmed: run folio resume {}", resume.ticket.slug),
        }
    }

    fn text(&self) -> String {
        let mut blocks = vec![self.header.clone()];
        if self.handoffs.is_empty() {
            blocks[0].push_str("\nhandoff: none");
        }
        for handoff in &self.handoffs {
            let mut block = vec![handoff.header.clone(), String::new()];
            block.extend(handoff.body.lines.iter().cloned());
            if handoff.body.trimmed {
                block.push(String::new());
                block.push(self.trim_note.clone());
            }
            blocks.push(block.join("\n"));
        }
        let sections = [
            (self.children_title.as_str(), &self.children),
            ("Evidence", &self.evidence),
        ]
        .into_iter()
        .chain(self.pointers.iter().map(|(title, lines)| (*title, lines)));
        for (title, lines) in sections {
            if !lines.is_empty() {
                blocks.push(format!("## {title}\n{}", lines.join("\n")));
            }
        }
        format!("{}\n", blocks.join("\n\n"))
    }

    fn shrink(&mut self) -> bool {
        if self.pointers.pop().is_some() {
            return true;
        }
        if !self.evidence.is_empty() {
            self.evidence.clear();
            return true;
        }
        if self.children.len() > CHILDREN_OVER_BUDGET {
            self.children.truncate(CHILDREN_OVER_BUDGET);
            return true;
        }
        self.handoffs
            .iter_mut()
            .rev()
            .any(|handoff| handoff.body.shrink())
    }
}

impl Handoff {
    fn new(label: &str, entry: &Entry) -> Self {
        let outcome = entry
            .outcome()
            .map(folio_domain::HandoffOutcome::as_str)
            .unwrap_or("unknown");
        Self {
            header: format!(
                "{label}: {outcome} · {}",
                entry.created_at.format("%Y-%m-%d %H:%M")
            ),
            body: Body::new(&entry.body),
        }
    }
}

impl Body {
    fn new(text: &str) -> Self {
        let mut lines: Vec<String> = text.trim_end().lines().map(str::to_string).collect();
        if !text.starts_with('#') {
            lines.insert(0, "## State".to_string());
        }
        let mut protected = false;
        let mut trimmable = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            if let Some(heading) = line.strip_prefix("## ") {
                let heading = heading.trim().to_ascii_lowercase();
                protected = heading == "next" || heading == "traps";
            } else if !protected && !line.trim().is_empty() {
                trimmable.push(index);
            }
        }
        Self {
            lines,
            trimmable,
            trimmed: false,
        }
    }

    fn shrink(&mut self) -> bool {
        if self.trimmable.len() > 1
            && let Some(index) = self.trimmable.pop()
        {
            self.lines.remove(index);
            self.trimmed = true;
            return true;
        }
        let Some(&first) = self.trimmable.first() else {
            return false;
        };
        if self.lines[first].chars().count() <= FIRST_STATE_LINE + 1 {
            return false;
        }
        self.lines[first] = truncate_chars(&self.lines[first], FIRST_STATE_LINE);
        self.trimmed = true;
        true
    }
}

fn header(resume: &Resume) -> String {
    let ticket = &resume.ticket;
    let mut status = format!(
        "status: {} · {}",
        ticket.status.as_str(),
        ticket.priority.as_str()
    );
    if let Some(size) = ticket.size {
        status.push_str(&format!(" · size {}", size.points()));
    }
    if !ticket.tags.is_empty() {
        status.push_str(&format!(" · {}", ticket.tags.join(",")));
    }
    let mut lines = vec![
        format!("ticket: {} · \"{}\"", ticket.slug, ticket.title),
        format!("project: {}", ticket.project_id),
        status,
    ];
    if !ticket.note.is_empty() {
        lines.push(format!("note: {}", truncate_chars(&ticket.note, 300)));
    }
    lines.push(format!(
        "progress: {} open children · {} plans · {} docs",
        resume.open_children.len(),
        resume.plans.len(),
        resume.docs.len()
    ));
    lines.join("\n")
}

fn evidence(resume: &Resume) -> Vec<String> {
    let mut lines = vec![match &resume.verify_run {
        Some(run) => format!(
            "- verify: {} passed, {} failed · {} · run {}",
            run.passed,
            run.failed,
            run.at.format("%Y-%m-%d %H:%M"),
            run.id
        ),
        None => "- no verify run recorded".to_string(),
    }];
    let findings: Vec<_> = resume.open_findings().collect();
    lines.extend(findings.iter().take(FINDINGS).map(|finding| {
        format!(
            "- finding: {} ({}, {})",
            truncate_chars(&finding.title, 120),
            finding.priority.as_str(),
            finding.slug
        )
    }));
    if findings.len() > FINDINGS {
        lines.push(format!(
            "- {} more open findings",
            findings.len() - FINDINGS
        ));
    }
    match (findings.is_empty(), resume.reviewed) {
        (true, true) => lines.push("- review: no open findings".to_string()),
        (true, false) => lines.push("- no review findings recorded".to_string()),
        (false, _) => {}
    }
    lines
}

pub(crate) fn waiting(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("1 ticket waits on it".to_string()),
        count => Some(format!("{count} tickets wait on it")),
    }
}

fn pointers(resume: &Resume) -> Vec<(&'static str, Vec<String>)> {
    let decisions = resume
        .decisions
        .iter()
        .take(LISTED)
        .map(|decision| format!("- {} — {}", decision.reference(), decision.content.title))
        .collect();
    let interviews = resume
        .interviews
        .iter()
        .take(LISTED)
        .map(|interview| format!("- {} — {} open", interview.slug, interview.open_questions()))
        .collect();
    let feedback = resume
        .feedback
        .iter()
        .take(LISTED)
        .map(|item| format!("- {} — {}", item.page, truncate_chars(&item.content, 120)))
        .collect();
    let next = resume
        .next_children
        .iter()
        .filter(|child| !child.ticket.tags.iter().any(|tag| tag == "review"))
        .map(|child| {
            let waiting = waiting(child.waiting)
                .map(|text| format!(", {text}"))
                .unwrap_or_default();
            format!(
                "- {} — {}{waiting}",
                child.ticket.slug,
                child.ticket.priority.as_str()
            )
        })
        .collect();
    let docs = resume
        .docs
        .iter()
        .take(LISTED)
        .map(|doc| {
            let slug = doc
                .slug
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default();
            format!("- doc: {} ({slug})", doc.title)
        })
        .collect();
    let logs = resume
        .logs
        .iter()
        .take(LISTED)
        .map(|log| {
            format!(
                "- {} — {}",
                log.created_at.format("%Y-%m-%d %H:%M"),
                truncate_chars(log.body.lines().next().unwrap_or_default(), 120)
            )
        })
        .collect();
    [
        ("Next children", next),
        ("Decisions", decisions),
        ("Interviews", interviews),
        ("Feedback", feedback),
        ("Pointers", docs),
        ("Recent logs", logs),
    ]
    .into_iter()
    .filter(|(_, lines): &(&str, Vec<String>)| !lines.is_empty())
    .collect()
}

pub(crate) fn truncate_chars(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        out.push('…');
    }
    out
}
