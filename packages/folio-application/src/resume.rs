use folio_domain::{
    Decision, DomainResult, Entry, EntryKind, Feedback, FeedbackStatus, Interview, InterviewStatus,
    Plan, Startable, Ticket, VerifyRun, startable,
};

use crate::overview::NEXT;
use crate::{Folio, Progress};

#[derive(Clone, Debug)]
pub struct Resume {
    pub ticket: Ticket,
    pub handoff: Option<Entry>,
    pub written_handoff: Option<Entry>,
    pub logs: Vec<Entry>,
    pub open_children: Vec<Ticket>,
    pub children: Progress,
    pub next_children: Vec<Startable>,
    pub plans: Vec<Plan>,
    pub docs: Vec<Entry>,
    pub decisions: Vec<Decision>,
    pub interviews: Vec<Interview>,
    pub feedback: Vec<Feedback>,
    pub verify_run: Option<VerifyRun>,
    pub reviewed: bool,
}

impl Resume {
    pub fn open_findings(&self) -> impl Iterator<Item = &Ticket> {
        self.open_children.iter().filter(|child| is_finding(child))
    }

    pub fn open_work(&self) -> impl Iterator<Item = &Ticket> {
        self.open_children.iter().filter(|child| !is_finding(child))
    }
}

fn is_finding(ticket: &Ticket) -> bool {
    ticket.tags.iter().any(|tag| tag == "review")
}

impl Folio {
    pub fn resume(&self, project_ref: &str, ticket_ref: &str) -> DomainResult<Resume> {
        let project = self.project(project_ref)?;
        let ticket = self.ticket(&project, ticket_ref)?;
        let entries = self.entries.list(&project.id)?;
        let mut handoffs = Vec::new();
        let mut logs = Vec::new();
        let mut docs = Vec::new();
        for entry in entries {
            if entry.ticket_id.as_ref() != Some(&ticket.id) || entry.audit.archived {
                continue;
            }
            match entry.kind {
                EntryKind::Handoff => handoffs.push(entry),
                EntryKind::Log => logs.push(entry),
                EntryKind::Doc => docs.push(entry),
                EntryKind::Journal | EntryKind::Resolution => {}
            }
        }
        handoffs.sort_by_key(|entry: &Entry| std::cmp::Reverse(entry.created_at));
        let mut handoffs = handoffs.into_iter();
        let handoff = handoffs.next();
        let written_handoff = match &handoff {
            Some(latest) if latest.is_draft() => handoffs.find(|entry| !entry.is_draft()),
            _ => None,
        };
        logs.sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
        docs.sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
        let plans = self
            .plans
            .list(&project.id)?
            .into_iter()
            .filter(|plan| !plan.audit.archived && plan.ticket_id.as_ref() == Some(&ticket.id))
            .collect();
        let decisions = self
            .decisions
            .list(&project.id)?
            .into_iter()
            .filter(|decision| {
                !decision.audit.archived
                    && decision.status.in_force()
                    && (decision.issue_id.is_none()
                        || decision.issue_id.as_ref() == Some(&ticket.id))
            })
            .collect();
        let interviews = self
            .interviews
            .list(&project.id)?
            .into_iter()
            .filter(|interview| {
                !interview.audit.archived
                    && interview.status == InterviewStatus::Active
                    && (interview.issue_id.is_none()
                        || interview.issue_id.as_ref() == Some(&ticket.id))
            })
            .collect();
        let feedback = self
            .feedback
            .list(&project.id)?
            .into_iter()
            .filter(|item| {
                !item.audit.archived
                    && item.status == FeedbackStatus::Open
                    && (item.issue_id.is_none() || item.issue_id.as_ref() == Some(&ticket.id))
            })
            .collect();
        let tickets = self.tickets.list(&project.id)?;
        let mut next_children = startable(&tickets, Some(&ticket.id));
        next_children.truncate(NEXT);
        let children: Vec<Ticket> = tickets
            .into_iter()
            .filter(|child| !child.audit.archived && child.parent_id.as_ref() == Some(&ticket.id))
            .collect();
        let reviewed = children.iter().any(is_finding);
        let progress = Progress::of(&children);
        let open_children = children
            .into_iter()
            .filter(|child| !child.status.is_terminal())
            .collect();
        let verify_run = logs
            .iter()
            .filter_map(Entry::verify_run)
            .min_by_key(|run| std::cmp::Reverse(run.at));
        Ok(Resume {
            ticket,
            handoff,
            written_handoff,
            logs,
            open_children,
            children: progress,
            next_children,
            plans,
            docs,
            decisions,
            interviews,
            feedback,
            verify_run,
            reviewed,
        })
    }
}
