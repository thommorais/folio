use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, bail};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use folio_adapter_git::GitSync;
use folio_application::Target;
use folio_domain::classification::classification;

use crate::cli::{Classify, Page};
use crate::failure::Failure;
use crate::{runtime, scope};

pub(super) fn ticket_or_plan<'a>(
    ticket: Option<&'a str>,
    plan: Option<&'a str>,
) -> Option<(Target, &'a str)> {
    ticket
        .map(|ticket| (Target::Ticket, ticket))
        .or(plan.map(|plan| (Target::Plan, plan)))
}

pub(super) fn project_of(
    root: &Path,
    flag: Option<String>,
    reference: Option<(Target, &str)>,
) -> anyhow::Result<String> {
    let Some((target, reference)) = reference.filter(|_| flag.is_none()) else {
        return scope::require(root, flag);
    };
    let selected = scope::optional(root, None)?;
    let project =
        runtime::build(root.to_path_buf()).locate(selected.as_deref(), target, reference)?;
    Ok(project.slug.to_string())
}

pub(super) fn paged<T>(mut rows: Vec<T>, page: &Page) -> Vec<T> {
    let total = rows.len();
    let start = (page.offset as usize).min(total);
    rows.drain(..start);
    if let Some(limit) = page.limit {
        rows.truncate(limit as usize);
    }
    let end = start + rows.len();
    if end < total {
        eprintln!(
            "folio: {} of {total} rows; for the next page pass --offset {end}",
            rows.len()
        );
    }
    rows
}

pub(super) fn day_or_time(value: &str, end_of_day: bool) -> anyhow::Result<DateTime<Utc>> {
    if let Ok(time) = DateTime::parse_from_rfc3339(value) {
        return Ok(time.to_utc());
    }
    let Ok(day) = value.parse::<NaiveDate>() else {
        bail!(Failure::rejected(format!(
            "{value} is not a date such as 2026-01-31 or an RFC 3339 time"
        )));
    };
    let start = day.and_time(NaiveTime::MIN).and_utc();
    Ok(if end_of_day {
        start + chrono::Duration::days(1) - chrono::Duration::nanoseconds(1)
    } else {
        start
    })
}

pub(super) fn classified(
    mut meta: BTreeMap<String, String>,
    classify: &Classify,
) -> anyhow::Result<BTreeMap<String, String>> {
    meta.extend(classification(
        classify.unit_type.as_deref(),
        classify.importance.as_deref(),
    )?);
    Ok(meta)
}

pub(super) fn read_text(value: &str) -> anyhow::Result<String> {
    if value == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .context("cannot read stdin")?;
        Ok(text)
    } else {
        Ok(value.to_string())
    }
}

pub(super) fn read_optional(value: Option<String>) -> anyhow::Result<Option<String>> {
    match value {
        Some(value) => Ok(Some(read_text(&value)?)),
        None => Ok(None),
    }
}

pub(super) fn person(workspace: &Path, name: String) -> String {
    if name == "me" {
        GitSync::new(workspace).user()
    } else {
        name
    }
}

pub(super) fn refuse_empty<T: Default + PartialEq>(update: &T) -> anyhow::Result<()> {
    if *update == T::default() {
        bail!(Failure::rejected(
            "nothing to update: pass at least one field"
        ));
    }
    Ok(())
}

pub(super) fn archived_flag(archive: bool, unarchive: bool) -> anyhow::Result<Option<bool>> {
    match (archive, unarchive) {
        (true, true) => bail!(Failure::rejected(
            "--archive and --unarchive are mutually exclusive"
        )),
        (true, false) => Ok(Some(true)),
        (false, true) => Ok(Some(false)),
        (false, false) => Ok(None),
    }
}

pub(super) fn reference_or_none(value: String) -> Option<String> {
    (!value.trim().is_empty()).then_some(value)
}
