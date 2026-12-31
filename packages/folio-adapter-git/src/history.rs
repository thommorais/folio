use std::path::PathBuf;

use folio_application::ports::{CommitHistory, FileChange};

use crate::git_output;

pub struct GitHistory {
    directory: PathBuf,
}

impl GitHistory {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    fn succeeds(&self, args: &[&str]) -> bool {
        git_output(&self.directory, args).is_ok()
    }

    fn lines(&self, args: &[&str]) -> Vec<String> {
        let args = [&["-c", "core.quotepath=off"][..], args].concat();
        git_output(&self.directory, &args)
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }
}

impl CommitHistory for GitHistory {
    fn has_commit(&self, commit: &str) -> bool {
        self.succeeds(&["cat-file", "-e", &format!("{commit}^{{commit}}")])
    }

    fn head_contains(&self, commit: &str) -> bool {
        self.succeeds(&["merge-base", "--is-ancestor", commit, "HEAD"])
    }

    fn commits_since(&self, base: &str) -> Vec<String> {
        self.lines(&["log", "--format=%h %s", &format!("{base}..HEAD")])
    }

    fn changes_since(&self, base: &str) -> Vec<FileChange> {
        self.lines(&["diff", "--numstat", base])
            .iter()
            .filter_map(|line| {
                let mut fields = line.splitn(3, '\t');
                let added: u64 = fields.next()?.parse().unwrap_or(0);
                let removed: u64 = fields.next()?.parse().unwrap_or(0);
                Some(FileChange {
                    path: fields.next()?.to_string(),
                    lines: added + removed,
                })
            })
            .collect()
    }
}
