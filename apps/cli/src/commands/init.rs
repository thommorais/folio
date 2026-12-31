use std::path::{Path, PathBuf};
use std::{env, fs};

use anyhow::{Context, bail};
use folio_domain::{DomainError, Slug};

use super::setup::{install_agent_block, install_claude_hooks, install_git_hook};
use crate::failure::Failure;
use crate::scope::{self, resolve_project};
use crate::{integrations, output, runtime};

pub(super) struct Init {
    pub(super) root: Option<PathBuf>,
    pub(super) name: Option<String>,
    pub(super) path: Option<PathBuf>,
    pub(super) agent: Option<String>,
    pub(super) hooks: bool,
    pub(super) project: Option<String>,
    pub(super) git: bool,
    pub(super) force: bool,
    pub(super) connect: bool,
}

pub(super) fn run(request: Init) -> anyhow::Result<()> {
    let Init {
        root,
        name,
        path,
        agent,
        hooks,
        project,
        git,
        force,
        connect,
    } = request;
    let hosts = match agent {
        _ if connect => integrations::detected()?,
        Some(agent) => integrations::named(&agent)?,
        None => Vec::new(),
    };
    let hooks = hooks || (connect && hosts.iter().any(|host| host.install.hooks));
    let root = path
        .or(root)
        .map(Ok)
        .unwrap_or_else(env::current_dir)
        .context("cannot resolve workspace path")?;
    std::fs::create_dir_all(&root).context("cannot create workspace directory")?;
    let info = runtime::build(root.clone()).init_workspace(name.as_deref().unwrap_or("folio"))?;
    let root = fs::canonicalize(&root)?;
    let mut report = Vec::new();
    let mut checkout = None;
    let mut bound = None;
    if let Some(reference) = project {
        let directory = fs::canonicalize(env::current_dir()?)?;
        let _lock = runtime::lock(root.clone())?;
        let (slug, created) = find_or_create_project(&root, &reference)?;
        let outcome = if created { "created" } else { "found" };
        report.push(format!("project {slug}: {outcome}"));
        scope::bind(&root, &directory, &slug)?;
        report.push(format!("folder {}: bound to {slug}", directory.display()));
        if !directory.starts_with(&root) {
            checkout = Some(directory);
        }
        bound = Some(slug);
    }
    let target = checkout.as_deref().unwrap_or(&root);
    for host in &hosts {
        report.push(install_agent_block(target, &host.install.instructions)?);
    }
    if hooks {
        report.push(install_claude_hooks(&root, checkout.as_deref())?);
    }
    if git {
        report.push(install_git_hook(&root, &env::current_dir()?, force)?);
    }
    if output::is_json() {
        output::workspace_info(&info);
        return Ok(());
    }
    println!("workspace {} at {}", info.name, root.display());
    for line in report {
        println!("{line}");
    }
    if let Some(slug) = bound {
        println!(
            "next: folio --root \"{}\" ticket list -p {slug}",
            root.display()
        );
    }
    Ok(())
}

fn find_or_create_project(root: &Path, reference: &str) -> anyhow::Result<(String, bool)> {
    let folio = runtime::build(root.to_path_buf());
    if let Ok(project) = folio.project_ref(reference) {
        return Ok((project.slug.to_string(), false));
    }
    let wanted = reference.trim().to_lowercase();
    let mut named: Vec<String> = folio
        .list_projects()?
        .into_iter()
        .filter(|project| !project.audit.archived && project.name.to_lowercase() == wanted)
        .map(|project| project.slug.to_string())
        .collect();
    named.sort();
    match named.len() {
        0 => {}
        1 => return Ok((named.remove(0), false)),
        _ => bail!(Failure::rejected(format!(
            "several projects are named {reference}: {}; pass the slug",
            named.join(", ")
        ))),
    }
    let slug = Slug::from_title(reference)?;
    match folio.project_ref(slug.as_str()) {
        Ok(project) => Ok((project.slug.to_string(), false)),
        Err(DomainError::NotFound(_)) => {
            let project = folio.create_project(reference, "")?;
            Ok((project.slug.to_string(), true))
        }
        Err(error) => Err(error.into()),
    }
}

pub(super) fn select_project(
    root: Option<PathBuf>,
    project: Option<String>,
    clear: bool,
    here: bool,
) -> anyhow::Result<()> {
    let root = scope::workspace_root(root)?;
    let directory = env::current_dir().context("cannot read current directory")?;
    if clear && here {
        let _lock = runtime::lock(root.clone())?;
        let (folder, removed) = scope::unbind(&root, &directory)?;
        if removed {
            eprintln!("removed the binding of {}", folder.display());
        } else {
            eprintln!("{} has no binding", folder.display());
        }
        return Ok(());
    }
    if clear {
        println!("unset {}", scope::PROJECT_VARIABLE);
        return Ok(());
    }
    let Some(reference) = project else {
        if here {
            bail!(Failure::usage("give the project to bind, or --clear"));
        }
        output::selection(scope::select(&root, &directory)?.as_ref());
        return Ok(());
    };
    let project = resolve_project(&runtime::build(root.clone()), &reference)?;
    if !here {
        println!("export {}={}", scope::PROJECT_VARIABLE, project.slug);
        return Ok(());
    }
    let _lock = runtime::lock(root.clone())?;
    let folder = scope::bind(&root, &directory, project.slug.as_str())?;
    eprintln!("bound {} to {}", folder.display(), project.slug);
    if let Some(current) = scope::select(&root, &directory)?
        && current.project != project.slug.as_str()
    {
        eprintln!(
            "{}={} in this shell still wins",
            scope::PROJECT_VARIABLE,
            current.project
        );
    }
    Ok(())
}
