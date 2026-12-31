use std::collections::BTreeMap;

use chrono::{DateTime, SecondsFormat, Utc};

use crate::{CheckResults, DomainResult, HandoffOutcome, parse_check_results};

const SOURCE: &str = "source";
const AGENT: &str = "agent";
const SESSION: &str = "session";
const MODEL: &str = "model";
const CWD: &str = "cwd";
const COMMIT: &str = "commit";
const UNCOMMITTED: &str = "uncommitted";
const DIRTY: &str = "dirty";
const DRAFT: &str = "draft";
const OUTCOME: &str = "outcome";
const ATTRIBUTION: &str = "attribution";
const RUN_ID: &str = "run_id";
const PASSED: &str = "passed";
const FAILED: &str = "failed";
const CHECKS: &str = "checks";
const RAN_AT: &str = "ran_at";
const TRUE: &str = "true";

type Meta = BTreeMap<String, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntrySource {
    Cli,
    Hook,
    Capture,
    Distill,
    Verify,
}

impl EntrySource {
    pub const ALL: [EntrySource; 5] = [
        EntrySource::Cli,
        EntrySource::Hook,
        EntrySource::Capture,
        EntrySource::Distill,
        EntrySource::Verify,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            EntrySource::Cli => "cli",
            EntrySource::Hook => "hook",
            EntrySource::Capture => "capture",
            EntrySource::Distill => "distill",
            EntrySource::Verify => "folio-verify",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance(Meta);

impl From<Meta> for Provenance {
    fn from(meta: Meta) -> Self {
        Self(meta)
    }
}

impl From<Provenance> for Meta {
    fn from(provenance: Provenance) -> Self {
        provenance.0
    }
}

impl Provenance {
    pub fn new(source: EntrySource) -> Self {
        let mut provenance = Self::default();
        provenance.set_source(source);
        provenance
    }

    fn set(&mut self, key: &str, value: impl Into<String>) {
        self.0.insert(key.to_string(), value.into());
    }

    pub fn set_source(&mut self, source: EntrySource) {
        self.set(SOURCE, source.as_str());
    }

    pub fn set_agent(&mut self, agent: impl Into<String>) {
        self.set(AGENT, agent);
    }

    pub fn set_session(&mut self, session: impl Into<String>) {
        self.set(SESSION, session);
    }

    pub fn set_model(&mut self, model: impl Into<String>) {
        self.set(MODEL, model);
    }

    pub fn set_cwd(&mut self, cwd: impl Into<String>) {
        self.set(CWD, cwd);
    }

    pub fn set_commit(&mut self, commit: impl Into<String>) {
        self.set(COMMIT, commit);
    }

    pub fn set_uncommitted(&mut self, changes: impl Into<String>) {
        self.set(UNCOMMITTED, changes);
    }

    pub fn mark_dirty(&mut self) {
        self.set(DIRTY, TRUE);
    }

    pub fn mark_draft(&mut self) {
        self.set(DRAFT, TRUE);
    }

    pub fn set_outcome(&mut self, outcome: HandoffOutcome) {
        self.set(OUTCOME, outcome.as_str());
    }

    pub fn restore_outcome(&mut self, stored: String) {
        self.set(OUTCOME, stored);
    }

    pub fn set_attribution(&mut self, attribution: impl Into<String>) {
        self.set(ATTRIBUTION, attribution);
    }

    pub fn set_verify_run(
        &mut self,
        run_id: impl Into<String>,
        passed: u32,
        failed: u32,
        checks: Option<String>,
    ) -> DomainResult<()> {
        if let Some(checks) = checks {
            parse_check_results(&checks)?;
            self.set(CHECKS, checks);
        }
        self.set_source(EntrySource::Verify);
        self.set(RUN_ID, run_id);
        self.set(PASSED, passed.to_string());
        self.set(FAILED, failed.to_string());
        Ok(())
    }

    pub fn set_ran_at(&mut self, at: DateTime<Utc>) {
        self.set(RAN_AT, at.to_rfc3339_opts(SecondsFormat::AutoSi, true));
    }

    pub fn session(&self) -> Option<&str> {
        session(&self.0)
    }
}

fn text<'a>(meta: &'a Meta, key: &str) -> Option<&'a str> {
    meta.get(key).map(String::as_str)
}

pub(crate) fn source(meta: &Meta) -> Option<EntrySource> {
    let stored = text(meta, SOURCE)?;
    EntrySource::ALL
        .into_iter()
        .find(|source| source.as_str() == stored)
}

pub(crate) fn agent(meta: &Meta) -> Option<&str> {
    text(meta, AGENT)
}

pub(crate) fn session(meta: &Meta) -> Option<&str> {
    text(meta, SESSION)
}

pub(crate) fn commit(meta: &Meta) -> Option<&str> {
    text(meta, COMMIT)
}

pub(crate) fn outcome(meta: &Meta) -> Option<&str> {
    text(meta, OUTCOME)
}

pub(crate) fn is_draft(meta: &Meta) -> bool {
    text(meta, DRAFT) == Some(TRUE)
}

pub(crate) fn clear_draft(meta: &mut Meta) {
    meta.remove(DRAFT);
}

pub(crate) struct StoredRun<'a> {
    pub id: &'a str,
    pub passed: u32,
    pub failed: u32,
    pub checks: Option<CheckResults>,
    pub ran_at: Option<DateTime<Utc>>,
}

pub(crate) fn verify_run(meta: &Meta) -> Option<StoredRun<'_>> {
    if source(meta)? != EntrySource::Verify {
        return None;
    }
    Some(StoredRun {
        id: text(meta, RUN_ID)?,
        passed: text(meta, PASSED)?.parse().ok()?,
        failed: text(meta, FAILED)?.parse().ok()?,
        checks: text(meta, CHECKS).map(|text| parse_check_results(text).unwrap_or_default()),
        ran_at: text(meta, RAN_AT).and_then(|at| at.parse().ok()),
    })
}

#[cfg(test)]
mod tests {
    use super::{EntrySource, Meta, Provenance, source, verify_run};
    use crate::HandoffOutcome;

    #[test]
    fn keeps_the_stored_keys_and_values() {
        let mut provenance = Provenance::from(Meta::from([("own".into(), "kept".into())]));
        provenance.set_source(EntrySource::Hook);
        provenance.set_agent("codex");
        provenance.set_session("abc");
        provenance.set_model("m");
        provenance.set_cwd("/repo");
        provenance.set_commit("c1");
        provenance.set_uncommitted("a.rs");
        provenance.mark_dirty();
        provenance.mark_draft();
        provenance.set_outcome(HandoffOutcome::Succeeded);
        provenance.set_attribution("user");

        let expected = [
            ("agent", "codex"),
            ("attribution", "user"),
            ("commit", "c1"),
            ("cwd", "/repo"),
            ("dirty", "true"),
            ("draft", "true"),
            ("model", "m"),
            ("outcome", "succeeded"),
            ("own", "kept"),
            ("session", "abc"),
            ("source", "hook"),
            ("uncommitted", "a.rs"),
        ]
        .map(|(key, value)| (key.to_string(), value.to_string()));
        assert_eq!(Meta::from(provenance), Meta::from(expected));
    }

    #[test]
    fn keeps_the_stored_keys_of_a_verify_run() {
        let mut provenance = Provenance::new(EntrySource::Cli);
        provenance
            .set_verify_run("r1", 3, 1, Some("test=fail".to_string()))
            .unwrap();

        let meta = Meta::from(provenance);
        let expected = [
            ("checks", "test=fail"),
            ("failed", "1"),
            ("passed", "3"),
            ("run_id", "r1"),
            ("source", "folio-verify"),
        ]
        .map(|(key, value)| (key.to_string(), value.to_string()));
        assert_eq!(meta, Meta::from(expected));
        let run = verify_run(&meta).unwrap();
        assert_eq!((run.id, run.passed, run.failed), ("r1", 3, 1));
    }

    #[test]
    fn reads_every_stored_source_and_ignores_an_unknown_one() {
        for (stored, read) in [
            ("cli", Some(EntrySource::Cli)),
            ("hook", Some(EntrySource::Hook)),
            ("capture", Some(EntrySource::Capture)),
            ("distill", Some(EntrySource::Distill)),
            ("folio-verify", Some(EntrySource::Verify)),
            ("import", None),
        ] {
            let meta = Meta::from([("source".to_string(), stored.to_string())]);
            assert_eq!(source(&meta), read, "{stored}");
        }
    }
}
