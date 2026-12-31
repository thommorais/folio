use folio_application::{Feature, Held, Overview, Progress, Underway};
use folio_domain::{Size, Startable, Ticket};
use serde::Serialize;

#[derive(Serialize)]
pub struct ProgressView {
    pub done: usize,
    pub total: usize,
}

impl From<Progress> for ProgressView {
    fn from(progress: Progress) -> Self {
        Self {
            done: progress.done,
            total: progress.total,
        }
    }
}

#[derive(Serialize)]
pub struct TicketLineView {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub status: &'static str,
    pub priority: &'static str,
    pub size: Option<u8>,
}

impl From<&Ticket> for TicketLineView {
    fn from(ticket: &Ticket) -> Self {
        Self {
            id: ticket.id.to_string(),
            slug: ticket.slug.to_string(),
            title: ticket.title.clone(),
            status: ticket.status.as_str(),
            priority: ticket.priority.as_str(),
            size: ticket.size.map(Size::points),
        }
    }
}

#[derive(Serialize)]
pub struct StartableView {
    #[serde(flatten)]
    pub ticket: TicketLineView,
    pub waiting: usize,
}

impl From<&Startable> for StartableView {
    fn from(startable: &Startable) -> Self {
        Self {
            ticket: TicketLineView::from(&startable.ticket),
            waiting: startable.waiting,
        }
    }
}

#[derive(Serialize)]
pub struct UnderwayView {
    #[serde(flatten)]
    pub ticket: TicketLineView,
    pub state: String,
}

impl From<&Underway> for UnderwayView {
    fn from(underway: &Underway) -> Self {
        Self {
            ticket: TicketLineView::from(&underway.ticket),
            state: underway.state.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct HeldView {
    #[serde(flatten)]
    pub ticket: TicketLineView,
    pub blockers: Vec<TicketLineView>,
}

impl From<&Held> for HeldView {
    fn from(held: &Held) -> Self {
        Self {
            ticket: TicketLineView::from(&held.ticket),
            blockers: held.blockers.iter().map(TicketLineView::from).collect(),
        }
    }
}

#[derive(Serialize)]
pub struct FeatureView {
    #[serde(flatten)]
    pub ticket: TicketLineView,
    #[serde(flatten)]
    pub progress: ProgressView,
}

impl From<&Feature> for FeatureView {
    fn from(feature: &Feature) -> Self {
        Self {
            ticket: TicketLineView::from(&feature.ticket),
            progress: ProgressView::from(feature.progress),
        }
    }
}

#[derive(Serialize)]
pub struct ProjectLineView {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct OverviewView {
    pub project: ProjectLineView,
    #[serde(flatten)]
    pub progress: ProgressView,
    pub can_start: usize,
    pub in_progress: Vec<UnderwayView>,
    pub blocked: Vec<HeldView>,
    pub features: Vec<FeatureView>,
    pub next: Vec<StartableView>,
}

impl From<&Overview> for OverviewView {
    fn from(overview: &Overview) -> Self {
        let project = &overview.project;
        Self {
            project: ProjectLineView {
                id: project.id.to_string(),
                slug: project.slug.to_string(),
                name: project.name.clone(),
                description: project.description.clone(),
            },
            progress: ProgressView::from(overview.progress),
            can_start: overview.can_start,
            in_progress: overview
                .in_progress
                .iter()
                .map(UnderwayView::from)
                .collect(),
            blocked: overview.blocked.iter().map(HeldView::from).collect(),
            features: overview.features.iter().map(FeatureView::from).collect(),
            next: overview.next.iter().map(StartableView::from).collect(),
        }
    }
}
