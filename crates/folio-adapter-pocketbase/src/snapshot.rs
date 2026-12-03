use std::collections::BTreeMap;

use folio_domain::{Decision, Entry, Knowledge, Plan, Project, Ticket};

#[derive(Clone, Debug, Default)]
pub struct MigrationSnapshot {
    pub projects: Vec<Project>,
    pub tickets: Vec<Ticket>,
    pub plans: Vec<Plan>,
    pub entries: Vec<Entry>,
    pub decisions: Vec<Decision>,
    pub knowledge: Vec<Knowledge>,
    pub skipped: BTreeMap<String, usize>,
}
