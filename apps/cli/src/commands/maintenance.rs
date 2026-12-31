use std::path::PathBuf;

use anyhow::bail;
use folio_application::PurgeFilter;

use crate::failure::Failure;
use crate::{output, runtime, scope};

pub(super) fn backfill(root: Option<PathBuf>, dry_run: bool) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let _lock = runtime::lock(root.clone())?;
    let tickets = runtime::build(root).backfill_audit(!dry_run)?;
    output::backfilled(tickets, dry_run);
    Ok(())
}

pub(super) fn purge(
    root: Option<PathBuf>,
    project: Option<String>,
    older_than: Option<String>,
    yes: bool,
) -> anyhow::Result<()> {
    if !yes {
        bail!(Failure::rejected(
            "refusing to purge deleted records for good without --yes"
        ));
    }
    let root = scope::workspace_root(root)?;
    let deleted_before = older_than
        .as_deref()
        .map(age)
        .transpose()?
        .map(|age| chrono::Utc::now() - age);
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root.clone());
    let filter = PurgeFilter {
        project,
        deleted_before,
    };
    output::purged(&folio.purge(&filter)?);
    Ok(())
}

fn age(value: &str) -> anyhow::Result<chrono::Duration> {
    let value = value.trim();
    let split = value.len().saturating_sub(1);
    let (amount, unit) = value.split_at(split);
    let amount: i64 = amount
        .parse()
        .map_err(|_| Failure::rejected(format!("age {value} is not like 12h, 30d or 2w")))?;
    match unit {
        "h" => Ok(chrono::Duration::hours(amount)),
        "d" => Ok(chrono::Duration::days(amount)),
        "w" => Ok(chrono::Duration::weeks(amount)),
        _ => bail!(Failure::rejected(format!(
            "age {value} is not like 12h, 30d or 2w"
        ))),
    }
}
