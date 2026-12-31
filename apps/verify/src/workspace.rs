use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use glob::{MatchOptions, Pattern};
use regex::Regex;
use serde::{Deserialize, Serialize};

const MANIFESTS: [&str; 4] = ["package.json", "go.mod", "Makefile", "justfile"];

const SHARED: [&str; 32] = [
    "package.json",
    "pnpm-workspace.yaml",
    "pnpm-lock.yaml",
    "package-lock.json",
    "npm-shrinkwrap.json",
    "yarn.lock",
    "bun.lock",
    "bun.lockb",
    ".npmrc",
    ".yarnrc.yml",
    ".pnpmfile.cjs",
    ".nvmrc",
    ".node-version",
    ".tool-versions",
    "nx.json",
    "turbo.json",
    "go.work",
    "go.work.sum",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain",
    "rust-toolchain.toml",
    "clippy.toml",
    "tsconfig*.json",
    "eslint.config.*",
    ".eslintrc*",
    ".oxlintrc.json*",
    "biome.json*",
    ".golangci.*",
    "babel.config.*",
    "jest.config.*",
    "vitest.*",
];

static GO_REPLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"=>\s*(\.\.?/\S+)").unwrap());

const STRICT: MatchOptions = MatchOptions {
    case_sensitive: true,
    require_literal_separator: true,
    require_literal_leading_dot: false,
};

#[derive(Debug, Clone)]
struct Member {
    dir: String,
    name: String,
    deps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    pub package: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Workspace {
    root: PathBuf,
    members: Vec<Member>,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    #[error("pnpm-workspace.yaml: {0}")]
    Yaml(#[from] serde_yaml_ng::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl Workspace {
    pub fn load(root: &Path) -> Result<Workspace, WorkspaceError> {
        let mut include = Vec::new();
        let mut exclude = Vec::new();
        for pattern in patterns_of(root)? {
            match pattern.strip_prefix('!') {
                Some(rest) => exclude.push(rest.trim_end_matches('/').to_string()),
                None => include.push(pattern.trim_end_matches('/').to_string()),
            }
        }
        let mut seen = HashSet::new();
        let mut members = Vec::new();
        for pattern in &include {
            for dir in expand(root, pattern) {
                if seen.contains(&dir)
                    || excluded(&dir, &exclude)
                    || !root.join(&dir).join("package.json").exists()
                {
                    continue;
                }
                seen.insert(dir.clone());
                members.push(read(root, dir));
            }
        }
        members.sort_by(|a, b| a.dir.cmp(&b.dir));
        let by_name: HashMap<String, String> = members
            .iter()
            .filter(|m| !m.name.is_empty())
            .map(|m| (m.name.clone(), m.dir.clone()))
            .collect();
        for member in &mut members {
            member.deps = member
                .deps
                .iter()
                .filter_map(|dep| match by_name.get(dep) {
                    Some(dir) => Some(dir.clone()),
                    None if seen.contains(dep) => Some(dep.clone()),
                    None => None,
                })
                .collect();
        }
        Ok(Workspace {
            root: root.to_path_buf(),
            members,
        })
    }

    pub fn dirs(&self) -> Vec<String> {
        self.members.iter().map(|m| m.dir.clone()).collect()
    }

    pub fn all(&self, reason: &str) -> Vec<Pick> {
        self.members
            .iter()
            .map(|member| Pick {
                package: member.dir.clone(),
                reason: reason.to_string(),
            })
            .collect()
    }

    pub fn select(&self, changed: &[String]) -> Vec<Pick> {
        let mut picked: BTreeMap<String, String> = changed
            .iter()
            .filter_map(|file| self.owner(&file.replace('\\', "/")))
            .map(|dir| (dir, "changed files".to_string()))
            .collect();
        if let Some(file) = changed.iter().find(|file| self.shared(file)) {
            for pick in self.all(&format!("{file} changed")) {
                picked.entry(pick.package).or_insert(pick.reason);
            }
        }
        let mut grew = true;
        while grew {
            grew = false;
            for member in &self.members {
                if picked.contains_key(&member.dir) {
                    continue;
                }
                if let Some(dep) = member.deps.iter().find(|dep| picked.contains_key(*dep)) {
                    picked.insert(member.dir.clone(), format!("depends on {dep}"));
                    grew = true;
                }
            }
        }
        picked
            .into_iter()
            .map(|(package, reason)| Pick { package, reason })
            .collect()
    }

    fn shared(&self, file: &str) -> bool {
        if !file.contains('/') {
            return SHARED
                .iter()
                .any(|name| Pattern::new(name).is_ok_and(|pattern| pattern.matches(file)));
        }
        file.ends_with("/package.json")
            && !self.root.join(file).exists()
            && self.owner(file).is_none()
    }

    pub fn owner(&self, file: &str) -> Option<String> {
        let best = self
            .members
            .iter()
            .filter(|m| file.starts_with(&format!("{}/", m.dir)))
            .max_by_key(|m| m.dir.len());
        if let Some(member) = best {
            return Some(member.dir.clone());
        }
        let mut dir = Path::new(file).parent();
        while let Some(current) = dir {
            if current.as_os_str().is_empty() || current == Path::new("/") {
                break;
            }
            if MANIFESTS
                .iter()
                .any(|name| self.root.join(current).join(name).exists())
            {
                return Some(slash(current));
            }
            dir = current.parent();
        }
        None
    }
}

fn patterns_of(root: &Path) -> Result<Vec<String>, WorkspaceError> {
    match fs::read(root.join("pnpm-workspace.yaml")) {
        Ok(raw) => {
            #[derive(Deserialize, Default)]
            #[serde(default)]
            struct Config {
                packages: Vec<String>,
            }
            let config: Option<Config> = serde_yaml_ng::from_slice(&raw)?;
            return Ok(config.unwrap_or_default().packages);
        }
        Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err.into()),
        Err(_) => {}
    }
    let raw = match fs::read(root.join("package.json")) {
        Ok(raw) => raw,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Workspaces {
        List(Vec<String>),
        Object {
            #[serde(default)]
            packages: Vec<String>,
        },
    }
    #[derive(Deserialize)]
    struct Package {
        workspaces: Option<Workspaces>,
    }
    Ok(
        match serde_json::from_slice::<Package>(&raw).map(|pkg| pkg.workspaces) {
            Ok(Some(Workspaces::List(list))) => list,
            Ok(Some(Workspaces::Object { packages })) => packages,
            _ => Vec::new(),
        },
    )
}

fn expand(root: &Path, pattern: &str) -> Vec<String> {
    if let Some(prefix) = pattern.strip_suffix("/**") {
        let base = root.join(prefix);
        return walkdir::WalkDir::new(&base)
            .into_iter()
            .filter_entry(|entry| {
                let name = entry.file_name().to_string_lossy();
                entry.depth() == 0 || (name != "node_modules" && !name.starts_with('.'))
            })
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_dir())
            .filter_map(|entry| entry.path().strip_prefix(root).ok().map(slash))
            .collect();
    }
    let full = root.join(pattern).to_string_lossy().into_owned();
    let Ok(paths) = glob::glob_with(&full, STRICT) else {
        return Vec::new();
    };
    paths
        .filter_map(Result::ok)
        .filter(|path| path.is_dir())
        .filter_map(|path| path.strip_prefix(root).ok().map(slash))
        .collect()
}

fn excluded(dir: &str, patterns: &[String]) -> bool {
    patterns
        .iter()
        .any(|pattern| Pattern::new(pattern).is_ok_and(|pattern| pattern.matches_with(dir, STRICT)))
}

fn read(root: &Path, dir: String) -> Member {
    let mut member = Member {
        dir,
        name: String::new(),
        deps: Vec::new(),
    };
    if let Ok(raw) = fs::read(root.join(&member.dir).join("package.json")) {
        #[derive(Deserialize, Default)]
        #[serde(default, rename_all = "camelCase")]
        struct Package {
            name: String,
            dependencies: HashMap<String, serde_json::Value>,
            dev_dependencies: HashMap<String, serde_json::Value>,
            peer_dependencies: HashMap<String, serde_json::Value>,
            optional_dependencies: HashMap<String, serde_json::Value>,
        }
        if let Ok(pkg) = serde_json::from_slice::<Package>(&raw) {
            member.name = pkg.name;
            for deps in [
                pkg.dependencies,
                pkg.dev_dependencies,
                pkg.peer_dependencies,
                pkg.optional_dependencies,
            ] {
                member.deps.extend(deps.into_keys());
            }
        }
    }
    if let Ok(raw) = fs::read(root.join(&member.dir).join("go.mod")) {
        let text = String::from_utf8_lossy(&raw);
        for captures in GO_REPLACE.captures_iter(&text) {
            member
                .deps
                .push(clean(&Path::new(&member.dir).join(&captures[1])));
        }
    }
    member.deps.sort();
    member
}

fn clean(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if parts.last().is_some_and(|last| last != "..") => {
                parts.pop();
            }
            other => parts.push(other.as_os_str().to_string_lossy().into_owned()),
        }
    }
    if parts.is_empty() {
        ".".into()
    } else {
        parts.join("/")
    }
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
