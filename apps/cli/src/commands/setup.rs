use std::path::{Path, PathBuf};
use std::{env, fs};

use anyhow::{Context, bail};
use folio_adapter_git::git_output;

use crate::capture::POST_TOOL;
use crate::failure::Failure;

pub(super) fn install_git_hook(
    root: &Path,
    directory: &Path,
    force: bool,
) -> anyhow::Result<String> {
    let directory = fs::canonicalize(directory)?;
    let folder = directory.display().to_string();
    let found = |args: &[&str]| -> anyhow::Result<PathBuf> {
        let answer = git_output(&folder, &[&["rev-parse"][..], args].concat())
            .map_err(|_| Failure::rejected(format!("{folder} is not a git repository")))?;
        Ok(directory.join(answer))
    };
    let toplevel = fs::canonicalize(found(&["--show-toplevel"])?)?;
    let common = fs::canonicalize(found(&["--git-common-dir"])?)?;
    let hooks = found(&["--git-path", "hooks"])?;
    fs::create_dir_all(&hooks)?;
    let hooks = fs::canonicalize(hooks)?;
    if !hooks.starts_with(&toplevel) && !hooks.starts_with(&common) {
        bail!(Failure::rejected(format!(
            "git hooks are in {}, outside this repository; unset core.hooksPath to use --git",
            hooks.display()
        )));
    }
    let path = hooks.join("post-commit");
    let ours = fs::read_to_string(&path).map_or(!path.exists(), |text| text.contains(GIT_HOOK));
    if !ours && !force {
        return Ok(format!(
            "{}: left alone, not written by folio; pass --force to replace it",
            path.display()
        ));
    }
    let script = format!(
        "#!/bin/sh\n\"{}\" --root \"{}\" hook post-commit </dev/null || true\n",
        env::current_exe()?.display(),
        root.display()
    );
    let report = write_if_changed(&path, &script)?;
    make_executable(&path)?;
    Ok(report)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> anyhow::Result<()> {
    Ok(())
}

fn write_if_changed(path: &Path, text: &str) -> anyhow::Result<String> {
    let outcome = if fs::read_to_string(path).is_ok_and(|existing| existing == text) {
        "unchanged"
    } else {
        fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))?;
        "written"
    };
    Ok(format!("{}: {outcome}", path.display()))
}

const CLAUDE_HOOKS: [(&str, &str); 4] = [
    ("SessionStart", "session-start"),
    ("Stop", "stop"),
    ("PreCompact", "pre-compact"),
    ("PostToolUse", POST_TOOL),
];

const POST_TOOL_SECONDS: u64 = 2;

const GIT_HOOK: &str = " hook post-commit";

const BLOCK_START: &str = "<!-- folio:start -->";

pub(super) fn install_claude_hooks(root: &Path, checkout: Option<&Path>) -> anyhow::Result<String> {
    let directory = checkout.unwrap_or(root).join(".claude");
    fs::create_dir_all(&directory)?;
    let path = directory.join(match checkout {
        Some(_) => "settings.local.json",
        None => "settings.json",
    });
    let workspace = match checkout {
        Some(_) => format!(" --root \"{}\"", root.display()),
        None => String::new(),
    };
    let mut settings: serde_json::Value = if path.exists() {
        serde_json::from_str(&fs::read_to_string(&path)?)?
    } else {
        serde_json::json!({})
    };
    let object = settings
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!(".claude/settings.json is not an object"))?;
    let hooks = object
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!(".claude/settings.json hooks is not an object"))?;
    let executable = std::env::current_exe()?;
    for (event, action) in CLAUDE_HOOKS {
        let command = format!("\"{}\"{workspace} hook {action}", executable.display());
        let entries = hooks
            .entry(event)
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()
            .ok_or_else(|| anyhow::anyhow!("hooks.{event} is not an array"))?;
        entries.retain(|entry| {
            entry
                .get("hooks")
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    !items.iter().any(|item| {
                        item.get("command")
                            .and_then(serde_json::Value::as_str)
                            .map(|value| is_folio_hook(value, &executable, action))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(true)
        });
        let mut hook = serde_json::json!({"type": "command", "command": command});
        if action == POST_TOOL {
            hook["timeout"] = POST_TOOL_SECONDS.into();
        }
        entries.push(serde_json::json!({"hooks": [hook]}));
    }
    write_if_changed(&path, &serde_json::to_string_pretty(&settings)?)
}

fn is_folio_hook(command: &str, executable: &Path, action: &str) -> bool {
    let name = executable
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("folio");
    command.contains("capture hook")
        || command == format!("folio hook {action}")
        || command.ends_with(&format!("{name}\" hook {action}"))
        || (command.contains(&format!("{name}\" --root "))
            && command.ends_with(&format!(" hook {action}")))
}

pub(super) fn install_agent_block(root: &Path, file: &str) -> anyhow::Result<String> {
    let block = "<!-- folio:start -->\n## folio\nBefore your first action, read `folio skills`.\nBefore you finish, write a handoff with `folio handoff write`.\n<!-- folio:end -->";
    let path = root.join(file);
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let next = if let (Some(start), Some(end)) = (
        existing.find(BLOCK_START),
        existing.find("<!-- folio:end -->"),
    ) {
        let end = end + "<!-- folio:end -->".len();
        format!("{}{}{}", &existing[..start], block, &existing[end..])
    } else {
        let mut next = existing;
        if !next.is_empty() && !next.ends_with('\n') {
            next.push('\n');
        }
        next.push_str(&format!("\n{block}\n"));
        next
    };
    write_if_changed(&path, &next)
}

pub(super) fn has_agent_block(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| text.contains(BLOCK_START))
}

pub(super) fn installed_hooks(folder: &Path) -> anyhow::Result<Vec<String>> {
    let executable = env::current_exe()?;
    let settings: Vec<serde_json::Value> = ["settings.json", "settings.local.json"]
        .iter()
        .filter_map(|file| fs::read_to_string(folder.join(".claude").join(file)).ok())
        .filter_map(|text| serde_json::from_str(&text).ok())
        .collect();
    let mut installed: Vec<String> = CLAUDE_HOOKS
        .iter()
        .filter(|(event, action)| {
            settings
                .iter()
                .filter_map(|value| value["hooks"][event].as_array())
                .flatten()
                .filter_map(|entry| entry["hooks"].as_array())
                .flatten()
                .filter_map(|item| item["command"].as_str())
                .any(|command| is_folio_hook(command, &executable, action))
        })
        .map(|(_, action)| action.to_string())
        .collect();
    let directory = folder.display().to_string();
    if let Ok(hooks) = git_output(&directory, &["rev-parse", "--git-path", "hooks"])
        && fs::read_to_string(folder.join(hooks).join("post-commit"))
            .is_ok_and(|text| text.contains(GIT_HOOK))
    {
        installed.push("post-commit".to_string());
    }
    Ok(installed)
}
