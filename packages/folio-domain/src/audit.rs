use chrono::{DateTime, Utc};

use crate::{DomainError, DomainResult};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Audit {
    pub updated_by: String,
    pub archived: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub archived_by: String,
    pub deleted_at: Option<DateTime<Utc>>,
    pub deleted_by: String,
}

impl Audit {
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    fn refuse_deleted(&self) -> DomainResult<()> {
        if self.is_deleted() {
            return Err(DomainError::Conflict(
                "a deleted record cannot change; restore it first".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Archived {
    #[default]
    Hide,
    Include,
    Only,
}

impl Archived {
    pub fn from_flags(all: bool, only: bool) -> Self {
        match (all, only) {
            (_, true) => Archived::Only,
            (true, false) => Archived::Include,
            (false, false) => Archived::Hide,
        }
    }

    pub fn keeps(self, audit: &Audit) -> bool {
        match self {
            Archived::Hide => !audit.archived,
            Archived::Include => true,
            Archived::Only => audit.archived,
        }
    }
}

pub const LOCAL_ACTOR: &str = "local";

pub fn pick_actor<I>(candidates: I) -> String
where
    I: IntoIterator<Item = Option<String>>,
{
    candidates
        .into_iter()
        .flatten()
        .map(|value| value.trim().to_string())
        .find(|value| !value.is_empty())
        .unwrap_or_else(|| LOCAL_ACTOR.to_string())
}

fn author(by: &str, field: &'static str) -> DomainResult<String> {
    let by = by.trim();
    if by.is_empty() {
        return Err(DomainError::Required { field });
    }
    Ok(by.to_string())
}

pub trait Audited {
    fn audit(&self) -> &Audit;
    fn audit_mut(&mut self) -> &mut Audit;
    fn touch(&mut self, now: DateTime<Utc>);

    fn touched_by(&mut self, by: &str, now: DateTime<Utc>) {
        self.audit_mut().updated_by = by.trim().to_string();
        self.touch(now);
    }

    fn archive(&mut self, by: &str, now: DateTime<Utc>) -> DomainResult<()> {
        let by = author(by, "archived_by")?;
        self.audit().refuse_deleted()?;
        if self.audit().archived {
            return Ok(());
        }
        let audit = self.audit_mut();
        audit.archived = true;
        audit.archived_at = Some(now);
        audit.archived_by = by.clone();
        self.touched_by(&by, now);
        Ok(())
    }

    fn unarchive(&mut self, by: &str, now: DateTime<Utc>) -> DomainResult<()> {
        let by = author(by, "updated_by")?;
        self.audit().refuse_deleted()?;
        if !self.audit().archived {
            return Ok(());
        }
        let audit = self.audit_mut();
        audit.archived = false;
        audit.archived_at = None;
        audit.archived_by.clear();
        self.touched_by(&by, now);
        Ok(())
    }

    fn delete(&mut self, by: &str, now: DateTime<Utc>) -> DomainResult<()> {
        let by = author(by, "deleted_by")?;
        if self.audit().is_deleted() {
            return Ok(());
        }
        let audit = self.audit_mut();
        audit.deleted_at = Some(now);
        audit.deleted_by = by.clone();
        self.touched_by(&by, now);
        Ok(())
    }

    fn restore(&mut self, by: &str, now: DateTime<Utc>) -> DomainResult<()> {
        let by = author(by, "updated_by")?;
        if !self.audit().is_deleted() {
            return Ok(());
        }
        let audit = self.audit_mut();
        audit.deleted_at = None;
        audit.deleted_by.clear();
        self.touched_by(&by, now);
        Ok(())
    }
}

#[macro_export]
macro_rules! audited {
    ($($record:ty),+ $(,)?) => {
        $(
            impl $crate::audit::Audited for $record {
                fn audit(&self) -> &$crate::audit::Audit {
                    &self.audit
                }

                fn audit_mut(&mut self) -> &mut $crate::audit::Audit {
                    &mut self.audit
                }

                fn touch(&mut self, now: chrono::DateTime<chrono::Utc>) {
                    self.updated_at = now;
                }
            }
        )+
    };
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeZone, Utc};

    use super::*;
    use crate::DomainError;

    #[derive(Default)]
    struct Record {
        audit: Audit,
        updated_at: DateTime<Utc>,
    }

    audited!(Record);

    fn at(hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 4, hour, 0, 0).unwrap()
    }

    #[test]
    fn a_new_record_is_neither_archived_nor_deleted() {
        let record = Record::default();
        assert!(!record.audit().archived);
        assert!(!record.audit().is_deleted());
    }

    #[test]
    fn touched_by_records_the_author_and_the_time() {
        let mut record = Record::default();
        record.touched_by("ann@example.com", at(1));
        assert_eq!(record.audit().updated_by, "ann@example.com");
        assert_eq!(record.updated_at, at(1));
    }

    #[test]
    fn archive_records_who_and_when() {
        let mut record = Record::default();
        record.archive("ann@example.com", at(1)).unwrap();
        let audit = record.audit();
        assert!(audit.archived);
        assert_eq!(audit.archived_at, Some(at(1)));
        assert_eq!(audit.archived_by, "ann@example.com");
        assert_eq!(audit.updated_by, "ann@example.com");
        assert_eq!(record.updated_at, at(1));
    }

    #[test]
    fn archiving_again_keeps_the_first_archive() {
        let mut record = Record::default();
        record.archive("ann@example.com", at(1)).unwrap();
        record.archive("bob@example.com", at(2)).unwrap();
        assert_eq!(record.audit().archived_at, Some(at(1)));
        assert_eq!(record.audit().archived_by, "ann@example.com");
        assert_eq!(record.updated_at, at(1));
    }

    #[test]
    fn unarchive_clears_the_archive() {
        let mut record = Record::default();
        record.archive("ann@example.com", at(1)).unwrap();
        record.unarchive("bob@example.com", at(2)).unwrap();
        let audit = record.audit();
        assert!(!audit.archived);
        assert_eq!(audit.archived_at, None);
        assert_eq!(audit.archived_by, "");
        assert_eq!(audit.updated_by, "bob@example.com");
        assert_eq!(record.updated_at, at(2));
    }

    #[test]
    fn unarchive_reads_an_old_archive_with_no_time() {
        let mut record = Record::default();
        record.audit.archived = true;
        record.unarchive("bob@example.com", at(2)).unwrap();
        assert!(!record.audit().archived);
    }

    #[test]
    fn delete_records_who_and_when() {
        let mut record = Record::default();
        record.delete("ann@example.com", at(1)).unwrap();
        let audit = record.audit();
        assert!(audit.is_deleted());
        assert_eq!(audit.deleted_at, Some(at(1)));
        assert_eq!(audit.deleted_by, "ann@example.com");
        assert_eq!(audit.updated_by, "ann@example.com");
    }

    #[test]
    fn deleting_again_keeps_the_first_delete() {
        let mut record = Record::default();
        record.delete("ann@example.com", at(1)).unwrap();
        record.delete("bob@example.com", at(2)).unwrap();
        assert_eq!(record.audit().deleted_at, Some(at(1)));
        assert_eq!(record.audit().deleted_by, "ann@example.com");
    }

    #[test]
    fn restore_clears_the_delete() {
        let mut record = Record::default();
        record.delete("ann@example.com", at(1)).unwrap();
        record.restore("bob@example.com", at(2)).unwrap();
        let audit = record.audit();
        assert!(!audit.is_deleted());
        assert_eq!(audit.deleted_by, "");
        assert_eq!(audit.updated_by, "bob@example.com");
    }

    #[test]
    fn a_deleted_record_cannot_be_archived_or_unarchived() {
        let mut record = Record::default();
        record.delete("ann@example.com", at(1)).unwrap();
        assert!(matches!(
            record.archive("ann@example.com", at(2)),
            Err(DomainError::Conflict(_))
        ));
        assert!(matches!(
            record.unarchive("ann@example.com", at(2)),
            Err(DomainError::Conflict(_))
        ));
    }

    #[test]
    fn the_archived_filter_hides_archived_records_by_default() {
        let live = Audit::default();
        let archived = Audit {
            archived: true,
            ..Audit::default()
        };
        assert!(Archived::default().keeps(&live));
        assert!(!Archived::default().keeps(&archived));
        assert!(Archived::Include.keeps(&live));
        assert!(Archived::Include.keeps(&archived));
        assert!(!Archived::Only.keeps(&live));
        assert!(Archived::Only.keeps(&archived));
    }

    #[test]
    fn the_archived_filter_reads_the_list_flags() {
        assert_eq!(Archived::from_flags(false, false), Archived::Hide);
        assert_eq!(Archived::from_flags(true, false), Archived::Include);
        assert_eq!(Archived::from_flags(false, true), Archived::Only);
    }

    fn audited<T: Audited>() {}

    #[test]
    fn every_record_kind_is_audited() {
        audited::<crate::Project>();
        audited::<crate::Ticket>();
        audited::<crate::Plan>();
        audited::<crate::Entry>();
        audited::<crate::Decision>();
        audited::<crate::Knowledge>();
        audited::<crate::Interview>();
        audited::<crate::Feedback>();
        audited::<crate::Session>();
    }

    fn some(value: &str) -> Option<String> {
        Some(value.to_string())
    }

    #[test]
    fn pick_actor_takes_the_first_value_given() {
        let actor = pick_actor([some("ann@example.com"), some("bob@example.com")]);
        assert_eq!(actor, "ann@example.com");
    }

    #[test]
    fn pick_actor_skips_missing_and_blank_values() {
        let actor = pick_actor([None, some("  "), some(" bob@example.com ")]);
        assert_eq!(actor, "bob@example.com");
    }

    #[test]
    fn pick_actor_falls_back_to_local() {
        assert_eq!(pick_actor([None, some("")]), LOCAL_ACTOR);
        assert_eq!(LOCAL_ACTOR, "local");
    }

    #[test]
    fn the_author_is_required() {
        let mut record = Record::default();
        assert!(matches!(
            record.archive("  ", at(1)),
            Err(DomainError::Required {
                field: "archived_by"
            })
        ));
        assert!(matches!(
            record.delete("", at(1)),
            Err(DomainError::Required {
                field: "deleted_by"
            })
        ));
    }
}
