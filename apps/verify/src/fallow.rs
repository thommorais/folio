use std::path::Path;
use std::time::Duration;

use claude_runner::{Call, execute};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::detect;

pub const MAX_FINDINGS: usize = 20;

const TOOL: &str = "fallow";
const TIMEOUT: Duration = Duration::from_secs(120);
const CONFIGS: [&str; 4] = [
    ".fallowrc.json",
    ".fallowrc.jsonc",
    "fallow.toml",
    ".fallow.toml",
];
const EXTENSIONS: [&str; 15] = [
    "js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts", "vue", "svelte", "astro", "css", "scss",
    "sass", "less",
];
const SUBJECTS: [&str; 5] = [
    "export_name",
    "name",
    "package_name",
    "specifier",
    "member_name",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Commentary {
    pub tool: String,
    pub verdict: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub findings: Vec<String>,
    #[serde(skip_serializing_if = "is_zero")]
    pub omitted: usize,
}

fn is_zero(count: &usize) -> bool {
    *count == 0
}

pub fn applies(dir: &Path, changed: &[String]) -> bool {
    let declared =
        CONFIGS.iter().any(|name| dir.join(name).exists()) || detect::depends_on(dir, TOOL);
    declared && changed.iter().any(|file| reads(Path::new(file)))
}

fn reads(file: &Path) -> bool {
    file.file_name().is_some_and(|name| name == "package.json")
        || file
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| EXTENSIONS.contains(&extension))
}

pub fn audit(dir: &Path, base: &str) -> Result<Commentary, String> {
    let local = dir.join("node_modules/.bin").join(TOOL);
    let bin = if local.exists() {
        local.display().to_string()
    } else {
        TOOL.to_string()
    };
    let mut argv = vec![bin];
    argv.extend(["audit", "--base", base, "--format", "json", "--quiet"].map(String::from));
    parse(&execute(&Call {
        argv,
        dir: dir.to_path_buf(),
        env: Vec::new(),
        stdin: String::new(),
        timeout: TIMEOUT,
    })?)
}

pub fn parse(raw: &[u8]) -> Result<Commentary, String> {
    let audit: Value = serde_json::from_slice(raw).map_err(|err| err.to_string())?;
    let Some(verdict) = audit["verdict"].as_str() else {
        return Err(text(&audit, "message")
            .unwrap_or("fallow gave no verdict")
            .to_string());
    };
    let dead_code = audit["dead_code"]
        .as_object()
        .into_iter()
        .flat_map(|groups| groups.values())
        .flat_map(items)
        .map(dead_code);
    let complexity = items(&audit["complexity"]["findings"]).map(complexity);
    let duplication = items(&audit["duplication"]["clone_groups"]).map(duplication);
    let mut findings: Vec<String> = dead_code.chain(complexity).chain(duplication).collect();
    let omitted = findings.len().saturating_sub(MAX_FINDINGS);
    findings.truncate(MAX_FINDINGS);
    Ok(Commentary {
        tool: TOOL.into(),
        verdict: verdict.into(),
        findings,
        omitted,
    })
}

fn items(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["introduced"] == true || worsened(item))
}

fn worsened(item: &Value) -> bool {
    item["attribution"] == "worsened"
}

fn text<'a>(item: &'a Value, key: &str) -> Option<&'a str> {
    item[key].as_str()
}

fn place(path: &str, line: &Value) -> String {
    match line.as_u64() {
        Some(line) => format!("{path}:{line}"),
        None => path.to_string(),
    }
}

fn dead_code(item: &Value) -> String {
    let files: Vec<&str> = item["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let importer = &item["imported_from"][0];
    let at = if let Some(path) = text(item, "path") {
        place(path, &item["line"])
    } else if let Some(path) = text(importer, "path") {
        place(path, &importer["line"])
    } else {
        place(files.first().unwrap_or(&"."), &item["line"])
    };
    let kind = text(item, "finding_id")
        .and_then(|id| id.split(':').nth(1))
        .unwrap_or("dead-code");
    let subject = SUBJECTS
        .iter()
        .find_map(|key| text(item, key))
        .map(String::from)
        .unwrap_or_else(|| files.join(", "));
    if subject.is_empty() {
        format!("{at} {kind}")
    } else {
        format!("{at} {kind}: {subject}")
    }
}

fn complexity(item: &Value) -> String {
    let at = place(text(item, "path").unwrap_or("."), &item["line"]);
    let kind = if worsened(item) {
        "complexity, worse than before"
    } else {
        "complexity"
    };
    let scores: Vec<String> = [
        ("cyclomatic", "cyclomatic"),
        ("cognitive", "cognitive"),
        ("crap", "CRAP"),
    ]
    .into_iter()
    .filter_map(|(key, label)| Some(format!("{label} {}", item[key].as_f64()?)))
    .collect();
    format!(
        "{at} {kind}: {} ({})",
        text(item, "name").unwrap_or("unnamed"),
        scores.join(", ")
    )
}

fn duplication(item: &Value) -> String {
    let places: Vec<String> = item["instances"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|copy| place(text(copy, "file").unwrap_or("."), &copy["start_line"]))
        .collect();
    let (first, rest) = places
        .split_first()
        .map_or((".", &[][..]), |(first, rest)| (first.as_str(), rest));
    let lines = item["line_count"].as_u64().unwrap_or_default();
    format!(
        "{first} duplication: {lines} lines, also at {}",
        rest.join(", ")
    )
}
