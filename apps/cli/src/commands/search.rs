use std::path::PathBuf;

use folio_domain::SearchKind;
use folio_search::{SearchFilter, SearchIndex};

use super::input::{day_or_time, paged};
use crate::cli::Page;
use crate::{output, runtime, scope};

const SEARCH_LIMIT: u32 = 100;

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    root: Option<PathBuf>,
    query: String,
    project: Option<String>,
    all: bool,
    as_of: Option<String>,
    kind: Vec<String>,
    tags: Vec<String>,
    page: Page,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let folio = runtime::build(root.clone());
    let index = SearchIndex::build(&folio)?;
    let project = if all {
        None
    } else {
        scope::optional(&root, project)?
    };
    let at = as_of.map(|date| day_or_time(&date, true)).transpose()?;
    let without = match at {
        Some(at) => folio.replaced_by(project.as_deref(), at)?,
        None => Vec::new(),
    };
    let filter = SearchFilter {
        project,
        kinds: kind
            .iter()
            .map(|value| SearchKind::parse(value))
            .collect::<folio_domain::DomainResult<Vec<_>>>()?,
        tags,
        created_until: at.map(|at| at.timestamp()),
        without,
    };
    let page = Page {
        limit: page.limit.or(Some(SEARCH_LIMIT)),
        offset: page.offset,
    };
    output::search_hits(&paged(index.query(&query, &filter, usize::MAX), &page));
    Ok(())
}

pub(super) fn tags(root: Option<PathBuf>, project: Option<String>) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    output::tag_counts(&runtime::build(root).tag_counts(&project)?);
    Ok(())
}
