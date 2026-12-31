use std::fs;
use std::path::Path;

use anyhow::{Context, bail};
use folio_adapter_markdown::{MarkdownStore, check_project_folder};
use folio_application::ports::{
    DecisionStore, EntryStore, FeedbackStore, InterviewEventStore, InterviewStore, PlanStore,
    ProjectStore, SessionStore, TicketStore,
};
use folio_domain::DomainError;

use crate::failure::Failure;
use crate::runtime;

pub fn export(root: &Path, slug: &str, dir: &Path) -> anyhow::Result<usize> {
    let source = root.join("projects").join(slug);
    if dir.exists() && fs::read_dir(dir)?.next().is_some() {
        bail!(Failure::rejected(format!("{} is not empty", dir.display())));
    }
    let existing = dir
        .ancestors()
        .find(|path| path.exists())
        .unwrap_or(Path::new("."));
    if fs::canonicalize(existing)?.starts_with(fs::canonicalize(root)?) {
        bail!(Failure::rejected("export outside the workspace"));
    }
    let created = !dir.exists();
    let copied = copy(&source, dir);
    if copied.is_err() && created && dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    copied
}

pub struct Imported {
    pub project: String,
    pub files: usize,
    pub held_rules: Vec<String>,
}

pub fn import(root: &Path, dir: &Path) -> anyhow::Result<Imported> {
    if !dir.join("project.md").is_file() {
        bail!(Failure::rejected(format!(
            "{} holds no project.md",
            dir.display()
        )));
    }
    let staging = root.join(".folio").join("import");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    let imported = staged(root, dir, &staging);
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    imported
}

fn staged(root: &Path, dir: &Path, staging: &Path) -> anyhow::Result<Imported> {
    let held = staging.join("projects").join("incoming");
    let count = copy(dir, &held)?;
    check_project_folder(&held, root)?;
    let incoming = MarkdownStore::new(staging.to_path_buf());
    let project = ProjectStore::list(&incoming)?
        .into_iter()
        .next()
        .context("cannot read project.md")?;
    TicketStore::list(&incoming, &project.id)?;
    PlanStore::list(&incoming, &project.id)?;
    EntryStore::list(&incoming, &project.id)?;
    DecisionStore::list(&incoming, &project.id)?;
    SessionStore::list(&incoming, &project.id)?;
    FeedbackStore::list(&incoming, &project.id)?;
    for interview in InterviewStore::list(&incoming, &project.id)? {
        InterviewEventStore::list(&incoming, &project.id, &interview.id)?;
    }
    let held_rules = runtime::build(staging.to_path_buf())
        .hold_rules(&project.id)?
        .iter()
        .map(|rule| {
            rule.slug
                .as_ref()
                .map_or_else(|| rule.id.to_string(), ToString::to_string)
        })
        .collect();

    let slug = project.slug.to_string();
    let target = root.join("projects").join(&slug);
    let taken = ProjectStore::list(&MarkdownStore::new(root.to_path_buf()))?
        .iter()
        .any(|known| known.id == project.id || known.slug == project.slug);
    if taken || target.exists() {
        bail!(DomainError::Conflict(format!(
            "project {slug} is already in this workspace"
        )));
    }
    fs::create_dir_all(root.join("projects"))?;
    fs::rename(&held, &target)?;
    Ok(Imported {
        project: slug,
        files: count,
        held_rules,
    })
}

fn copy(source: &Path, target: &Path) -> anyhow::Result<usize> {
    fs::create_dir_all(target)?;
    let mut count = 0;
    for entry in fs::read_dir(source).with_context(|| format!("read {}", source.display()))? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let kind = entry.file_type()?;
        let to = target.join(&name);
        if kind.is_dir() {
            count += copy(&entry.path(), &to)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &to)?;
            count += 1;
        } else {
            bail!(Failure::rejected(format!(
                "{} is not a regular file",
                entry.path().display()
            )));
        }
    }
    Ok(count)
}
