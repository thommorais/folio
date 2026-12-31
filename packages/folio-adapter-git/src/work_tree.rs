use folio_application::capture_service::WorkTree;
use folio_application::snapshots::WorkTreeState;

use crate::git::git_output;

pub struct GitWorkTree;

impl WorkTree for GitWorkTree {
    fn state(&self, directory: &str) -> Option<WorkTreeState> {
        if directory.is_empty() {
            return None;
        }
        let status = git_output(directory, &["status", "--porcelain=v1"]).ok()?;
        Some(WorkTreeState {
            head: git_output(directory, &["rev-parse", "HEAD"]).unwrap_or_default(),
            files: status
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(ToString::to_string)
                .collect(),
        })
    }
}
