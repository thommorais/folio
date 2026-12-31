use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const OVERRIDE_FILE: &str = ".verify.yaml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Check {
    Types,
    Lint,
    Test,
    Ui,
    Security,
}

impl Check {
    pub const ALL: [Check; 5] = [
        Check::Types,
        Check::Lint,
        Check::Test,
        Check::Ui,
        Check::Security,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Check::Types => "types",
            Check::Lint => "lint",
            Check::Test => "test",
            Check::Ui => "ui",
            Check::Security => "security",
        }
    }

    pub fn parse(name: &str) -> Option<Check> {
        Check::ALL.into_iter().find(|check| check.as_str() == name)
    }

    fn script_names(self) -> &'static [&'static str] {
        match self {
            Check::Types => &["typecheck", "type-check", "types", "check-types", "tsc"],
            Check::Lint => &["lint"],
            Check::Test => &["test"],
            Check::Ui | Check::Security => &[],
        }
    }
}

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub check: Check,
    pub argv: Vec<String>,
    pub source: String,
    pub hash: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub paths: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub skip: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_argv: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiServer {
    pub dev_server: Vec<String>,
    pub url: String,
    pub source: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Profile {
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<UiServer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<Vec<Check>>,
}

impl Profile {
    pub fn entry(&self, check: Check) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.check == check)
    }

    pub fn stale(&self, dir: &Path) -> bool {
        self.entries
            .iter()
            .any(|entry| hash_file(dir, &entry.source).as_deref() != Some(entry.hash.as_str()))
    }

    fn add(&mut self, entry: Entry) {
        if self.entry(entry.check).is_none() {
            self.entries.push(entry);
        }
    }

    fn set(&mut self, entry: Entry) {
        match self.entries.iter_mut().find(|e| e.check == entry.check) {
            Some(slot) => *slot = entry,
            None => self.entries.push(entry),
        }
    }
}

struct Tool {
    check: Check,
    files: &'static [&'static str],
    argv: &'static [&'static str],
    paths: bool,
    in_node: bool,
    file: bool,
}

const TOOLS: &[Tool] = &[
    Tool {
        check: Check::Lint,
        files: &["biome.json", "biome.jsonc"],
        argv: &["biome", "lint", "."],
        paths: true,
        in_node: true,
        file: false,
    },
    Tool {
        check: Check::Lint,
        files: &[
            "eslint.config.js",
            "eslint.config.mjs",
            "eslint.config.cjs",
            "eslint.config.ts",
            "eslint.config.mts",
            "eslint.config.cts",
            ".eslintrc",
            ".eslintrc.js",
            ".eslintrc.cjs",
            ".eslintrc.json",
            ".eslintrc.yml",
            ".eslintrc.yaml",
        ],
        argv: &["eslint", "."],
        paths: true,
        in_node: true,
        file: false,
    },
    Tool {
        check: Check::Lint,
        files: &[
            ".golangci.yml",
            ".golangci.yaml",
            ".golangci.toml",
            ".golangci.json",
        ],
        argv: &["golangci-lint", "run", "./..."],
        paths: false,
        in_node: false,
        file: false,
    },
    Tool {
        check: Check::Types,
        files: &["tsconfig.json"],
        argv: &["tsc", "--noEmit", "-p", "tsconfig.json"],
        paths: false,
        in_node: true,
        file: false,
    },
    Tool {
        check: Check::Test,
        files: &[
            "vitest.config.ts",
            "vitest.config.mts",
            "vitest.config.cts",
            "vitest.config.js",
            "vitest.config.mjs",
            "vitest.config.cjs",
        ],
        argv: &["vitest", "run"],
        paths: false,
        in_node: true,
        file: true,
    },
    Tool {
        check: Check::Test,
        files: &[
            "jest.config.js",
            "jest.config.ts",
            "jest.config.mjs",
            "jest.config.cjs",
            "jest.config.json",
        ],
        argv: &["jest"],
        paths: false,
        in_node: true,
        file: true,
    },
];

#[derive(Clone, Copy)]
struct Manager {
    run: &'static str,
    exec: &'static [&'static str],
}

fn manager(name: &str) -> Option<Manager> {
    match name {
        "npm" => Some(Manager {
            run: "npm",
            exec: &["npm", "exec", "--no", "--"],
        }),
        "pnpm" => Some(Manager {
            run: "pnpm",
            exec: &["pnpm", "exec"],
        }),
        "yarn" => Some(Manager {
            run: "yarn",
            exec: &["yarn", "run"],
        }),
        "bun" => Some(Manager {
            run: "bun",
            exec: &["bun", "run"],
        }),
        _ => None,
    }
}

const LOCKFILES: &[(&str, &str)] = &[
    ("pnpm-lock.yaml", "pnpm"),
    ("yarn.lock", "yarn"),
    ("bun.lock", "bun"),
    ("bun.lockb", "bun"),
    ("package-lock.json", "npm"),
];

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

type TargetParser = fn(&str) -> HashSet<String>;

pub fn discover(dir: &Path) -> Profile {
    let mut profile = Profile::default();
    let pm = package_manager(dir);
    if let Some(pm) = pm {
        let (scripts, hash) = package_scripts(dir);
        let declared: HashSet<&str> = scripts.keys().map(String::as_str).collect();
        for check in Check::ALL {
            if let Some(name) = first_name(check, &declared) {
                let argv = strings(&[pm.run, "run", name]);
                let mut file_argv = Vec::new();
                if check == Check::Test && runs_one_file(&scripts[name]) {
                    file_argv = argv.clone();
                    if pm.run == "npm" {
                        file_argv.push("--".into());
                    }
                }
                profile.add(Entry {
                    check,
                    argv,
                    source: "package.json".into(),
                    hash: hash.clone(),
                    paths: false,
                    skip: false,
                    file_argv,
                });
            }
        }
    }
    let sources: [(&str, &str, TargetParser); 2] = [
        ("Makefile", "make", make_targets),
        ("justfile", "just", just_recipes),
    ];
    for (file, runner, parse) in sources {
        let Ok(raw) = fs::read(dir.join(file)) else {
            continue;
        };
        let targets = parse(&String::from_utf8_lossy(&raw));
        let declared: HashSet<&str> = targets.iter().map(String::as_str).collect();
        for check in Check::ALL {
            if let Some(name) = first_name(check, &declared) {
                profile.add(Entry {
                    check,
                    argv: strings(&[runner, name]),
                    source: file.into(),
                    hash: digest(&raw),
                    paths: false,
                    skip: false,
                    file_argv: Vec::new(),
                });
            }
        }
    }
    for tool in TOOLS {
        if tool.in_node && pm.is_none() {
            continue;
        }
        for file in tool.files {
            let Some(hash) = hash_file(dir, file) else {
                continue;
            };
            let mut argv = Vec::new();
            if let (true, Some(pm)) = (tool.in_node, pm) {
                argv.extend(strings(pm.exec));
            }
            argv.extend(strings(tool.argv));
            profile.add(Entry {
                check: tool.check,
                file_argv: if tool.file { argv.clone() } else { Vec::new() },
                argv,
                source: file.to_string(),
                hash,
                paths: tool.paths,
                skip: false,
            });
            break;
        }
    }
    profile
}

fn package_manager(dir: &Path) -> Option<Manager> {
    if !dir.join("package.json").exists() {
        return None;
    }
    let mut level = dir;
    loop {
        if let Some(found) = declared_manager(level) {
            return Some(found);
        }
        match level.parent() {
            Some(parent) if !level.join(".git").exists() => level = parent,
            _ => return manager("npm"),
        }
    }
}

fn declared_manager(dir: &Path) -> Option<Manager> {
    if let Ok(raw) = fs::read(dir.join("package.json")) {
        #[derive(Deserialize, Default)]
        #[serde(default, rename_all = "camelCase")]
        struct Package {
            package_manager: String,
        }
        let pkg: Package = serde_json::from_slice(&raw).unwrap_or_default();
        let name = pkg.package_manager.split('@').next().unwrap_or_default();
        if let Some(found) = manager(name) {
            return Some(found);
        }
    }
    LOCKFILES
        .iter()
        .find(|(file, _)| dir.join(file).exists())
        .and_then(|(_, name)| manager(name))
}

fn runs_one_file(script: &str) -> bool {
    matches!(script.split_whitespace().next(), Some("vitest" | "jest"))
}

fn package_scripts(dir: &Path) -> (HashMap<String, String>, String) {
    let Ok(raw) = fs::read(dir.join("package.json")) else {
        return (HashMap::new(), String::new());
    };
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Package {
        scripts: HashMap<String, String>,
    }
    let pkg: Package = serde_json::from_slice(&raw).unwrap_or_default();
    (pkg.scripts, digest(&raw))
}

static MAKE_TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z0-9][A-Za-z0-9_.-]*)\s*:([^=]|$)").unwrap());

static JUST_RECIPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^@?([A-Za-z_][A-Za-z0-9_-]*)(\s[^:=]*)?:([^=]|$)").unwrap());

fn make_targets(content: &str) -> HashSet<String> {
    content
        .lines()
        .filter_map(|line| MAKE_TARGET.captures(line))
        .map(|captures| captures[1].to_string())
        .collect()
}

fn just_recipes(content: &str) -> HashSet<String> {
    content
        .lines()
        .filter(|line| {
            !line.starts_with("set ") && !line.starts_with("export ") && !line.starts_with("alias ")
        })
        .filter_map(|line| JUST_RECIPE.captures(line))
        .map(|captures| captures[1].to_string())
        .collect()
}

fn first_name(check: Check, declared: &HashSet<&str>) -> Option<&'static str> {
    check
        .script_names()
        .iter()
        .copied()
        .find(|name| declared.contains(name))
}

fn hash_file(dir: &Path, name: &str) -> Option<String> {
    fs::read(dir.join(name)).ok().map(|raw| digest(&raw))
}

pub fn digest(raw: &[u8]) -> String {
    Sha256::digest(raw)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("{OVERRIDE_FILE}: {0}")]
    Invalid(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

#[derive(Debug, Default)]
struct Run {
    argv: Vec<String>,
    shell: bool,
}

impl<'de> Deserialize<'de> for Run {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde_yaml_ng::Value;
        let scalar = |value: &Value| match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            _ => None,
        };
        match Value::deserialize(deserializer)? {
            Value::Null => Ok(Run::default()),
            Value::String(text) if text.trim().is_empty() => Ok(Run::default()),
            Value::String(text) => Ok(Run {
                argv: strings(&["sh", "-c", &text]),
                shell: true,
            }),
            Value::Sequence(items) => items
                .iter()
                .map(scalar)
                .collect::<Option<Vec<_>>>()
                .map(|argv| Run { argv, shell: false })
                .ok_or_else(|| serde::de::Error::custom("run must be a list of strings")),
            _ => Err(serde::de::Error::custom("run must be a string or a list")),
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct CheckOverride {
    run: Run,
    paths: bool,
    skip: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UiOverride {
    #[serde(default)]
    dev_server: Run,
    #[serde(default)]
    url: String,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Overrides {
    checks: BTreeMap<String, CheckOverride>,
    ui: Option<UiOverride>,
    required: Option<Vec<String>>,
}

pub fn load(dir: &Path) -> Result<Profile, ProfileError> {
    let mut profile = discover(dir);
    let raw = match fs::read(dir.join(OVERRIDE_FILE)) {
        Ok(raw) => raw,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(profile),
        Err(err) => return Err(err.into()),
    };
    let invalid = |message: String| ProfileError::Invalid(message);
    let overrides: Overrides = if String::from_utf8_lossy(&raw).trim().is_empty() {
        Overrides::default()
    } else {
        serde_yaml_ng::from_slice::<Option<Overrides>>(&raw)
            .map_err(|err| invalid(err.to_string()))?
            .unwrap_or_default()
    };
    let hash = digest(&raw);
    for check in Check::ALL {
        let Some(c) = overrides.checks.get(check.as_str()) else {
            continue;
        };
        if check == Check::Ui {
            return Err(invalid(
                "configure the UI check under ui:, not checks:".into(),
            ));
        }
        if c.skip && !c.run.argv.is_empty() {
            return Err(invalid(format!("{check}: use run or skip, not both")));
        }
        if !c.skip && c.run.argv.is_empty() {
            return Err(invalid(format!("{check}: needs run or skip")));
        }
        if c.paths && c.run.shell {
            return Err(invalid(format!("{check}: paths needs run as a list")));
        }
        profile.set(Entry {
            check,
            argv: c.run.argv.clone(),
            source: OVERRIDE_FILE.into(),
            hash: hash.clone(),
            paths: c.paths,
            skip: c.skip,
            file_argv: if check == Check::Test && c.paths {
                c.run.argv.clone()
            } else {
                Vec::new()
            },
        });
    }
    if let Some(name) = overrides
        .checks
        .keys()
        .find(|name| Check::parse(name).is_none())
    {
        return Err(invalid(format!("unknown check {name:?}")));
    }
    if let Some(names) = overrides.required {
        let mut required = Vec::new();
        for name in names {
            let check = Check::parse(&name)
                .ok_or_else(|| invalid(format!("required: unknown check {name:?}")))?;
            if overrides.checks.get(&name).is_some_and(|c| c.skip) {
                return Err(invalid(format!(
                    "{check}: is required, so it cannot be skipped"
                )));
            }
            if !required.contains(&check) {
                required.push(check);
            }
        }
        profile.required = Some(required);
    }
    if let Some(ui) = overrides.ui {
        if ui.dev_server.argv.is_empty() || ui.url.is_empty() {
            return Err(invalid("ui: needs dev_server and url".into()));
        }
        profile.ui = Some(UiServer {
            dev_server: ui.dev_server.argv,
            url: ui.url,
            source: OVERRIDE_FILE.into(),
            hash,
        });
    }
    Ok(profile)
}
