use std::collections::BTreeMap;

use folio_domain::{Decision, Entry, Interview, Knowledge, Plan, Project, Ticket};

#[derive(Clone, Debug, Default)]
pub struct MigrationSnapshot {
    pub projects: Vec<Project>,
    pub tickets: Vec<Ticket>,
    pub plans: Vec<Plan>,
    pub entries: Vec<Entry>,
    pub decisions: Vec<Decision>,
    pub interviews: Vec<Interview>,
    pub knowledge: Vec<Knowledge>,
    pub skipped: BTreeMap<String, usize>,
}
