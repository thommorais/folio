use std::io::Read;
use std::path::PathBuf;

use folio_application::{Finding, ReviewImport};

use crate::cli::ReviewCommand;
use crate::{output, runtime, scope};

pub(super) fn run(
    root: Option<PathBuf>,
    project: Option<String>,
    command: ReviewCommand,
) -> anyhow::Result<()> {
    let ReviewCommand::Import {
        ticket,
        review,
        all,
    } = command;
    let root = scope::workspace_root(root)?;
    let project = scope::require(&root, project)?;
    let _lock = runtime::lock(root.clone())?;
    let folio = runtime::build(root);
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let findings: Vec<serde_json::Value> = serde_json::from_str(&input)?;
    let created = folio.import_review(
        &project,
        &ticket,
        ReviewImport {
            review,
            findings: findings.iter().map(finding).collect(),
            include_closed: all,
        },
    )?;
    output::ticket_list(&created);
    Ok(())
}

fn finding(value: &serde_json::Value) -> Finding {
    let text = |key: &str| value.get(key)?.as_str().map(str::to_string);
    let stances = value
        .get("stances")
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flatten()
        .map(|(actor, stance)| {
            let stance = stance.as_str().unwrap_or_default();
            (actor.clone(), stance.to_string())
        })
        .collect();
    Finding {
        id: text("id").unwrap_or_default(),
        state: text("state"),
        severity: text("severity"),
        claim: text("claim").unwrap_or_default(),
        category: text("category").unwrap_or_default(),
        location: text("location").unwrap_or_default(),
        author: text("author").unwrap_or_default(),
        stances,
    }
}
