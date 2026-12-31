use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::gojson;

pub const DEFAULT_EXCLUDE: &[&str] = &[
    ".env",
    ".env.*",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "id_rsa",
    "id_ecdsa",
    "id_ed25519",
];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rename {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Snapshot {
    pub base: String,
    pub head: String,
    pub diff_hash: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub untracked: Vec<File>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub renames: Vec<Rename>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub deletions: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
}

impl Snapshot {
    pub fn id(&self) -> String {
        let data = gojson::to_vec(self).unwrap_or_default();
        let sum = Sha256::digest(&data);
        format!("snap_{}", hex(&sum[..8]))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    #[error("the code changed after the snapshot: snapshot {was} is now {now}")]
    Stale { was: String, now: String },
    #[error("the base {base:?} is not a commit in {root}{hint}")]
    UnknownBase {
        base: String,
        root: String,
        hint: &'static str,
    },
    #[error("the base {base:?} and HEAD have no common commit{hint}")]
    NoMergeBase { base: String, hint: &'static str },
    #[error("the copy folder {0} is not empty")]
    NotEmpty(String),
    #[error("git {command}: {status}: {stderr}")]
    Git {
        command: String,
        status: String,
        stderr: String,
    },
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Walk(#[from] walkdir::Error),
}

const SHALLOW: &str = ". This clone is shallow: run git fetch --unshallow and fetch the base";

fn shallow_hint(root: &Path) -> &'static str {
    match run(root, &[], &["rev-parse", "--is-shallow-repository"]) {
        Ok(answer) if text(&answer) == "true" => SHALLOW,
        _ => "",
    }
}

fn resolve(root: &Path, base: &str) -> Result<String, SnapshotError> {
    run(
        root,
        &[],
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{base}^{{commit}}"),
        ],
    )
    .map(|out| text(&out))
    .map_err(|_| SnapshotError::UnknownBase {
        base: base.to_string(),
        root: root.display().to_string(),
        hint: shallow_hint(root),
    })
}

pub fn merge_base(dir: &Path, base: &str) -> Result<String, SnapshotError> {
    let root = toplevel(dir)?;
    let commit = resolve(&root, base)?;
    run(&root, &[], &["merge-base", &commit, "HEAD"])
        .map(|out| text(&out))
        .map_err(|_| SnapshotError::NoMergeBase {
            base: base.to_string(),
            hint: shallow_hint(&root),
        })
}

pub fn capture(dir: &Path, base: &str, exclude: &[&str]) -> Result<Snapshot, SnapshotError> {
    let root = toplevel(dir)?;
    let mut s = Snapshot {
        base: resolve(&root, base)?,
        head: text(&run(
            &root,
            &[],
            &["rev-parse", "--verify", "HEAD^{commit}"],
        )?),
        ..Snapshot::default()
    };

    let status = run(
        &root,
        &[],
        &[
            "diff",
            "--name-status",
            "-z",
            "-M",
            "--no-ext-diff",
            &s.base,
        ],
    )?;
    let fields = split_nul(&status);
    let mut i = 0;
    while i + 1 < fields.len() {
        let (code, file) = (&fields[i], &fields[i + 1]);
        if code.starts_with('R') && i + 2 < fields.len() {
            let to = &fields[i + 2];
            if secret(file, exclude) || secret(to, exclude) {
                s.excluded.push(file.clone());
                s.excluded.push(to.clone());
            } else {
                s.renames.push(Rename {
                    from: file.clone(),
                    to: to.clone(),
                });
            }
            i += 3;
            continue;
        }
        if secret(file, exclude) {
            s.excluded.push(file.clone());
        } else if code == "D" {
            s.deletions.push(file.clone());
        }
        i += 2;
    }

    s.diff_hash = hash(&diff(&root, &s.base, exclude)?);

    let others = run(
        &root,
        &[],
        &["ls-files", "--others", "--exclude-standard", "-z"],
    )?;
    for file in split_nul(&others) {
        if secret(&file, exclude) {
            s.excluded.push(file);
            continue;
        }
        let content = read(&root.join(&file))?;
        s.untracked.push(File {
            path: file,
            hash: hash(&content),
        });
    }

    s.excluded.sort();
    s.excluded.dedup();
    s.untracked.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(s)
}

pub fn diff(dir: &Path, base: &str, exclude: &[&str]) -> Result<Vec<u8>, SnapshotError> {
    let root = toplevel(dir)?;
    let mut args: Vec<String> = [
        "diff",
        "--binary",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "-M",
        base,
        "--",
        ".",
    ]
    .map(String::from)
    .to_vec();
    args.extend(exclude.iter().map(|p| format!(":(exclude,glob)**/{p}")));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run(&root, &[], &args)
}

pub fn copy(dir: &Path, s: &Snapshot, dest: &Path, exclude: &[&str]) -> Result<(), SnapshotError> {
    if fs::read_dir(dest).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(SnapshotError::NotEmpty(dest.display().to_string()));
    }
    fresh(dir, s, exclude)?;
    let dest = std::path::absolute(dest)?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dest)?;
    let result = fill(dir, s, &dest, exclude).and_then(|()| fresh(dir, s, exclude));
    if result.is_err() {
        let _ = fs::remove_dir_all(&dest);
    }
    result
}

fn fill(dir: &Path, s: &Snapshot, dest: &Path, exclude: &[&str]) -> Result<(), SnapshotError> {
    let root = toplevel(dir)?;
    let scratch = tempfile::Builder::new()
        .prefix("folio-review-index-")
        .tempdir()?;
    let index = scratch.path().join("index");
    let env = [("GIT_INDEX_FILE", index.as_os_str())];
    run(&root, &env, &["read-tree", &s.head])?;
    let prefix = format!("--prefix={}/", dest.display());
    run(
        &root,
        &env,
        &["checkout-index", "--all", "--force", &prefix],
    )?;

    let changed = run(
        &root,
        &[],
        &[
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "HEAD",
        ],
    )?;
    let mut paths = split_nul(&changed);
    paths.extend(s.untracked.iter().map(|f| f.path.clone()));
    for file in paths {
        mirror(&root.join(&file), &dest.join(&file))?;
    }

    for entry in walkdir::WalkDir::new(dest) {
        let entry = entry?;
        if !entry.file_type().is_dir() && secret(&entry.path().to_string_lossy(), exclude) {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn fresh(dir: &Path, s: &Snapshot, exclude: &[&str]) -> Result<(), SnapshotError> {
    let now = capture(dir, &s.base, exclude)?;
    if now.id() != s.id() {
        return Err(SnapshotError::Stale {
            was: s.id(),
            now: now.id(),
        });
    }
    Ok(())
}

fn mirror(from: &Path, to: &Path) -> Result<(), SnapshotError> {
    let info = match from.symlink_metadata() {
        Ok(info) => info,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return match fs::remove_file(to) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err.into()),
                _ => Ok(()),
            };
        }
        Err(err) => return Err(err.into()),
    };
    if let Some(parent) = to.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)?;
    }
    let _ = fs::remove_file(to);
    if info.file_type().is_symlink() {
        symlink(fs::read_link(from)?, to)?;
        return Ok(());
    }
    fs::write(to, fs::read(from)?)?;
    fs::set_permissions(
        to,
        fs::Permissions::from_mode(info.permissions().mode() & 0o777),
    )?;
    Ok(())
}

pub fn secret(file: &str, exclude: &[&str]) -> bool {
    let name = Path::new(file)
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or(file);
    exclude
        .iter()
        .any(|pattern| glob::Pattern::new(pattern).is_ok_and(|p| p.matches(name)))
}

fn read(file: &Path) -> io::Result<Vec<u8>> {
    if file.symlink_metadata()?.file_type().is_symlink() {
        let target = fs::read_link(file)?;
        return Ok(format!("symlink:{}", target.display()).into_bytes());
    }
    fs::read(file)
}

pub fn hash(data: &[u8]) -> String {
    format!("sha256:{}", hex(&Sha256::digest(data)))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out).trim().to_string()
}

fn split_nul(out: &[u8]) -> Vec<String> {
    out.split(|&b| b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

pub fn toplevel(dir: &Path) -> Result<PathBuf, SnapshotError> {
    Ok(PathBuf::from(text(&run(
        dir,
        &[],
        &["rev-parse", "--show-toplevel"],
    )?)))
}

pub(crate) fn run(
    dir: &Path,
    env: &[(&str, &OsStr)],
    args: &[&str],
) -> Result<Vec<u8>, SnapshotError> {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .envs(env.iter().copied())
        .output()?;
    if !out.status.success() {
        return Err(SnapshotError::Git {
            command: args.first().copied().unwrap_or_default().to_string(),
            status: out.status.to_string(),
            stderr: text(&out.stderr),
        });
    }
    Ok(out.stdout)
}
