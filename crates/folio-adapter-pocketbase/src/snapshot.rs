use std::collections::BTreeMap;

use folio_domain::{Entry, Knowledge, Plan, Project, Ticket};

#[derive(Clone, Debug, Default)]
pub struct MigrationSnapshot {
    pub projects: Vec<Project>,
    pub tickets: Vec<Ticket>,
    pub plans: Vec<Plan>,
    pub entries: Vec<Entry>,
    pub knowledge: Vec<Knowledge>,
    pub skipped: BTreeMap<String, usize>,
}
