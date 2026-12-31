use std::collections::BTreeMap;

use crate::{DomainError, DomainResult};

pub const MINIMUM_SOURCES: usize = 3;
const STATE: &str = "crystal_state";
const SOURCES: &str = "crystal_sources";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrystalState {
    Proposed,
    Confirmed,
    Dismissed,
}

impl CrystalState {
    pub fn as_str(self) -> &'static str {
        match self {
            CrystalState::Proposed => "proposed",
            CrystalState::Confirmed => "confirmed",
            CrystalState::Dismissed => "dismissed",
        }
    }

    pub fn parse(value: &str) -> DomainResult<Self> {
        match value {
            "proposed" => Ok(CrystalState::Proposed),
            "confirmed" => Ok(CrystalState::Confirmed),
            "dismissed" => Ok(CrystalState::Dismissed),
            other => Err(broken(format!("unknown state {other}"))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrystalSource {
    pub reference: String,
    pub stamp: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrystalRecord {
    pub state: CrystalState,
    pub sources: Vec<CrystalSource>,
}

impl CrystalRecord {
    pub fn read(meta: &BTreeMap<String, String>) -> DomainResult<Option<Self>> {
        let Some(state) = meta.get(STATE) else {
            return Ok(None);
        };
        let sources = meta
            .get(SOURCES)
            .map(String::as_str)
            .unwrap_or_default()
            .split(',')
            .map(|item| {
                item.split_once('=')
                    .and_then(|(reference, stamp)| {
                        Some(CrystalSource {
                            reference: reference.to_string(),
                            stamp: u64::from_str_radix(stamp, 16).ok()?,
                        })
                    })
                    .ok_or_else(|| broken(format!("cannot read source {item:?}")))
            })
            .collect::<DomainResult<_>>()?;
        Ok(Some(Self {
            state: CrystalState::parse(state)?,
            sources,
        }))
    }

    pub fn meta(&self) -> BTreeMap<String, String> {
        let sources: Vec<String> = self
            .sources
            .iter()
            .map(|source| format!("{}={:016x}", source.reference, source.stamp))
            .collect();
        BTreeMap::from([
            (STATE.to_string(), self.state.as_str().to_string()),
            (SOURCES.to_string(), sources.join(",")),
        ])
    }
}

fn broken(reason: String) -> DomainError {
    DomainError::Storage(format!("crystal: {reason}"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{CrystalRecord, CrystalSource, CrystalState};

    #[test]
    fn a_record_reads_back_what_it_wrote() {
        let record = CrystalRecord {
            state: CrystalState::Confirmed,
            sources: vec![
                CrystalSource {
                    reference: "ADR-0001".to_string(),
                    stamp: 7,
                },
                CrystalSource {
                    reference: "01ABC".to_string(),
                    stamp: u64::MAX,
                },
            ],
        };

        assert_eq!(CrystalRecord::read(&record.meta()).unwrap(), Some(record));
    }

    #[test]
    fn plain_meta_is_no_crystal_and_damaged_meta_is_an_error() {
        let mut meta = BTreeMap::new();
        assert_eq!(CrystalRecord::read(&meta).unwrap(), None);

        meta.insert("crystal_state".to_string(), "proposed".to_string());
        meta.insert("crystal_sources".to_string(), "01ABC".to_string());
        assert!(CrystalRecord::read(&meta).is_err());

        meta.insert("crystal_sources".to_string(), "01ABC=1".to_string());
        meta.insert("crystal_state".to_string(), "maybe".to_string());
        assert!(CrystalRecord::read(&meta).is_err());
    }
}
