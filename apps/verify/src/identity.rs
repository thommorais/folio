use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::runner::{self, Cancel, Command};

const VERSION_TIMEOUT: Duration = Duration::from_secs(5);
const VERSION_CHARS: usize = 100;
const PATHS_AT_ONCE: usize = 500;

const KNOWN: [&str; 12] = [
    "node", "pnpm", "npm", "yarn", "bun", "go", "cargo", "rustc", "ruby", "bundle", "make", "just",
];
const MARKERS: [(&str, &[&str]); 4] = [
    ("package.json", &["node"]),
    ("go.mod", &["go"]),
    ("Cargo.toml", &["cargo", "rustc"]),
    ("Gemfile", &["ruby"]),
];

pub type Tools = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Files {
    pub head: String,
    pub tree: String,
    pub changed: BTreeMap<String, String>,
}

#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error("git {command}: {message}")]
    Git { command: String, message: String },
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub fn files(dir: &Path) -> Result<Files, IdentityError> {
    let root = toplevel(dir)?;
    let scratch = tempfile::Builder::new()
        .prefix("folio-verify-files-")
        .tempdir()?;
    let objects = scratch.path().join("objects");
    fs::create_dir(&objects)?;
    let index = scratch.path().join("index");
    copy_index(&git_path(&root, "index")?, &index)?;
    let env = [
        ("GIT_INDEX_FILE", index.into_os_string()),
        ("GIT_OBJECT_DIRECTORY", objects.into_os_string()),
        (
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            git_path(&root, "objects")?.into_os_string(),
        ),
    ];
    git(
        &root,
        &env,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.safecrlf=false",
            "-c",
            "core.looseCompression=0",
            "-c",
            "advice.addEmbeddedRepo=false",
            "add",
            "--all",
        ],
    )?;
    let tree = line(&git(&root, &env, &["write-tree"])?);
    let head = match git(
        &root,
        &[],
        &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"],
    ) {
        Ok(head) => line(&head),
        Err(_) => line(&git(
            &root,
            &[],
            &["hash-object", "-t", "tree", "/dev/null"],
        )?),
    };
    let raw = git(
        &root,
        &env,
        &[
            "diff-index",
            "--cached",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "-z",
            &head,
        ],
    )?;
    let fields = nul(&raw);
    let changed = fields
        .as_chunks::<2>()
        .0
        .iter()
        .filter_map(|[meta, path]| {
            let mut meta = meta.split(' ').skip(1);
            let (mode, _, object) = (meta.next()?, meta.next()?, meta.next()?);
            Some((path.clone(), format!("{mode} {object}")))
        })
        .collect();
    Ok(Files {
        head,
        tree,
        changed,
    })
}

pub fn differences(dir: &Path, then: &Files, now: &Files) -> Result<Vec<String>, IdentityError> {
    if then.tree == now.tree {
        return Ok(Vec::new());
    }
    let root = toplevel(dir)?;
    let mut paths: BTreeSet<String> = then
        .changed
        .keys()
        .chain(now.changed.keys())
        .cloned()
        .collect();
    if then.head != now.head {
        let moved = git(
            &root,
            &[],
            &[
                "diff-tree",
                "-r",
                "--name-only",
                "--no-renames",
                "-z",
                &then.head,
                &now.head,
            ],
        )?;
        paths.extend(nul(&moved));
    }
    let paths: Vec<String> = paths.into_iter().collect();
    let before = contents(&root, then, &paths)?;
    let after = contents(&root, now, &paths)?;
    Ok(paths
        .into_iter()
        .filter(|path| before.get(path) != after.get(path))
        .collect())
}

fn contents(
    root: &Path,
    files: &Files,
    paths: &[String],
) -> Result<BTreeMap<String, String>, IdentityError> {
    let mut found = BTreeMap::new();
    let committed: Vec<&str> = paths
        .iter()
        .filter(|path| !files.changed.contains_key(*path))
        .map(String::as_str)
        .collect();
    for some in committed.chunks(PATHS_AT_ONCE) {
        let mut args = vec![
            "--literal-pathspecs",
            "ls-tree",
            "-r",
            "-z",
            &files.head,
            "--",
        ];
        args.extend(some);
        for entry in nul(&git(root, &[], &args)?) {
            if let Some((meta, path)) = entry.split_once('\t') {
                let mut meta = meta.split(' ');
                let (mode, _, object) = (meta.next(), meta.next(), meta.next());
                found.insert(
                    path.to_string(),
                    format!("{} {}", mode.unwrap_or(""), object.unwrap_or("")),
                );
            }
        }
    }
    for path in paths {
        if let Some(content) = files.changed.get(path)
            && !content.starts_with("000000 ")
        {
            found.insert(path.clone(), content.clone());
        }
    }
    Ok(found)
}

pub fn programs<'a>(units: impl IntoIterator<Item = (&'a Path, &'a [String])>) -> Vec<String> {
    let mut found = BTreeSet::new();
    for (dir, argv) in units {
        let program = argv
            .first()
            .and_then(|program| Path::new(program).file_name()?.to_str());
        found.extend(program.filter(|program| KNOWN.contains(program)));
        for (marker, programs) in MARKERS {
            if dir.join(marker).exists() {
                found.extend(programs);
            }
        }
    }
    found.into_iter().map(String::from).collect()
}

pub fn tools(dir: &Path, programs: &[String]) -> Tools {
    thread::scope(|scope| {
        let asked: Vec<_> = programs
            .iter()
            .map(|program| (program, scope.spawn(|| version(dir, program))))
            .collect();
        asked
            .into_iter()
            .map(|(program, handle)| (program.clone(), handle.join().unwrap_or_default()))
            .collect()
    })
}

fn version(dir: &Path, program: &str) -> String {
    let argument = if program == "go" {
        "version"
    } else {
        "--version"
    };
    let ran = runner::run(
        &Command {
            argv: vec![program.into(), argument.into()],
            dir: dir.to_path_buf(),
            timeout: VERSION_TIMEOUT,
        },
        &Cancel::default(),
    );
    if ran.exit_code != 0 {
        return "not available".into();
    }
    ran.complete
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .chars()
        .take(VERSION_CHARS)
        .collect()
}

fn copy_index(from: &Path, to: &Path) -> io::Result<()> {
    let modified = match fs::metadata(from) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        found => found?.modified()?,
    };
    fs::write(to, fs::read(from)?)?;
    fs::File::options()
        .write(true)
        .open(to)?
        .set_modified(modified)
}

fn toplevel(dir: &Path) -> Result<PathBuf, IdentityError> {
    git(dir, &[], &["rev-parse", "--show-toplevel"]).map(|root| PathBuf::from(line(&root)))
}

fn git_path(root: &Path, name: &str) -> Result<PathBuf, IdentityError> {
    git(root, &[], &["rev-parse", "--git-path", name]).map(|path| root.join(line(&path)))
}

fn git(dir: &Path, env: &[(&str, OsString)], args: &[&str]) -> Result<Vec<u8>, IdentityError> {
    let out = process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .envs(env.iter().map(|(name, value)| (name, value)))
        .output()?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    Err(IdentityError::Git {
        command: args
            .iter()
            .find(|arg| !arg.starts_with('-') && !arg.contains('='))
            .copied()
            .unwrap_or_default()
            .into(),
        message: line(&out.stderr),
    })
}

fn line(out: &[u8]) -> String {
    String::from_utf8_lossy(out).trim().to_string()
}

fn nul(out: &[u8]) -> Vec<String> {
    out.split(|&byte| byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}
