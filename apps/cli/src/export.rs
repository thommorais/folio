use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, bail};
use folio_domain::{Decision, DecisionStatus, Id};

use crate::failure::Failure;

const INDEX_NAME: &str = "README.md";
const INDEX_MARKER: &str =
    "<!-- written by folio decision export; it is rewritten on each export -->";
const GO_INDEX_MARKER: &str =
    "<!-- written by folio adr export; it is rewritten on each export -->";

pub fn write(folder: &Path, decisions: &[Decision]) -> anyhow::Result<Vec<String>> {
    if decisions.is_empty() {
        return Ok(Vec::new());
    }
    let files = render(decisions);
    refuse_foreign_files(folder, &files)?;
    fs::create_dir_all(folder).with_context(|| format!("create {}", folder.display()))?;
    for (name, content) in &files {
        let path = folder.join(name);
        fs::write(&path, content).with_context(|| format!("write {}", path.display()))?;
    }
    Ok(files.into_keys().collect())
}

fn render(decisions: &[Decision]) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut index = format!(
        "{INDEX_MARKER}\n# Architecture decision records\n\n| ADR | Title | Status |\n| --- | --- | --- |\n"
    );
    for decision in decisions {
        let name = format!("{:04}-{}.md", decision.number, decision.slug);
        let _ = writeln!(
            index,
            "| [{}]({name}) | {} | {} |",
            decision.reference(),
            decision.content.title.replace('|', "\\|"),
            status(decision, decisions)
        );
        files.insert(name, madr(decision, decisions));
    }
    files.insert(INDEX_NAME.to_string(), index);
    files
}

fn refuse_foreign_files(folder: &Path, files: &BTreeMap<String, String>) -> anyhow::Result<()> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).with_context(|| format!("read {}", folder.display())),
    };
    let mut clashes = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name == INDEX_NAME {
            let text = fs::read(entry.path())?;
            let owned = [INDEX_MARKER, GO_INDEX_MARKER]
                .iter()
                .any(|marker| text.starts_with(marker.as_bytes()));
            if !owned {
                clashes.push(format!("{name} was not written by folio"));
            }
            continue;
        }
        let Some(number) = record_number(&name) else {
            continue;
        };
        let owner = files
            .keys()
            .find(|file| record_number(file) == Some(number) && **file != name);
        if let Some(owner) = owner {
            clashes.push(format!("{name} holds the number of {owner}"));
        }
    }
    if clashes.is_empty() {
        return Ok(());
    }
    clashes.sort();
    bail!(Failure::rejected(format!(
        "nothing exported to {}: {}; move these files or pass --dir",
        folder.display(),
        clashes.join(", ")
    )))
}

fn record_number(name: &str) -> Option<u32> {
    let (number, rest) = name.strip_suffix(".md")?.split_once('-')?;
    if number.len() < 4 || rest.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

fn reference(id: &Id, decisions: &[Decision]) -> Option<String> {
    decisions
        .iter()
        .find(|decision| &decision.id == id)
        .map(Decision::reference)
}

fn status(decision: &Decision, decisions: &[Decision]) -> String {
    if decision.status == DecisionStatus::Superseded
        && let Some(id) = &decision.superseded_by
        && let Some(reference) = reference(id, decisions)
    {
        return format!("superseded by {reference}");
    }
    decision.status.as_str().to_string()
}

fn madr(decision: &Decision, decisions: &[Decision]) -> String {
    let content = &decision.content;
    let date = decision.decided_at.unwrap_or(decision.created_at);
    let mut text = format!(
        "# {}\n\n- Status: {}\n- Date: {}\n",
        content.title,
        status(decision, decisions),
        date.format("%Y-%m-%d")
    );
    if !content.context.is_empty() {
        let _ = write!(
            text,
            "\n## Context and Problem Statement\n\n{}\n",
            content.context
        );
    }
    list(&mut text, "## Decision Drivers", &content.drivers);
    let options: Vec<String> = content
        .options
        .iter()
        .map(|option| option.text.clone())
        .collect();
    list(&mut text, "## Considered Options", &options);

    text.push_str("\n## Decision Outcome\n");
    let chosen = content
        .options
        .iter()
        .find(|option| option.key == content.chosen)
        .map(|option| option.text.as_str());
    if let Some(chosen) = chosen {
        let _ = write!(text, "\nChosen option: \"{chosen}\".\n");
    }
    for part in [&content.outcome, &content.why] {
        if !part.is_empty() && chosen != Some(part.as_str()) {
            let _ = write!(text, "\n{part}\n");
        }
    }
    list(&mut text, "### Positive Consequences", &content.positive);
    list(&mut text, "### Negative Consequences", &content.negative);

    let weighed: Vec<_> = content
        .options
        .iter()
        .filter(|option| !option.pros.is_empty() || !option.cons.is_empty())
        .collect();
    if !weighed.is_empty() {
        text.push_str("\n## Pros and Cons of the Options\n");
    }
    for option in weighed {
        let _ = write!(text, "\n### {}\n\n", option.text);
        for pro in &option.pros {
            let _ = writeln!(text, "- Good, because {pro}");
        }
        for con in &option.cons {
            let _ = writeln!(text, "- Bad, because {con}");
        }
    }

    let mut links: Vec<String> = decisions
        .iter()
        .filter(|other| {
            decision.supersedes.as_ref() == Some(&other.id)
                || other.superseded_by.as_ref() == Some(&decision.id)
        })
        .map(|other| format!("Supersedes {}", other.reference()))
        .collect();
    links.extend(content.links.iter().cloned());
    list(&mut text, "## Links", &links);
    text
}

fn list(text: &mut String, heading: &str, items: &[String]) {
    if items.is_empty() {
        return;
    }
    let _ = write!(text, "\n{heading}\n\n");
    for item in items {
        let _ = writeln!(text, "- {item}");
    }
}
