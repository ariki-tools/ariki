//! Git config that a branch can change: an `include.path` (or `includeIf`) in `.git/config`
//! pointing at a file inside the working tree. Whatever that file says is applied as local
//! config, so a pull request could add `core.fsmonitor` and run code on the next
//! `git status`. `ariki doctor` names every such include, ariki's own old one too.

use crate::util::{git, home};
use crate::worktree::{list, tidy};
use std::path::{Path, PathBuf};

fn resolve(value: &str, config_dir: &Path) -> PathBuf {
    let path = match value.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => config_dir.join(value),
    };
    tidy(&path)
}

/// A path inside some checkout of the repository, but not inside its git directory.
fn in_working_tree(path: &Path, trees: &[PathBuf], git_dir: &Path) -> bool {
    trees.iter().any(|t| path.starts_with(t)) && !path.starts_with(git_dir)
}

/// `(key, file)` for every local include that reads a file a branch can change.
pub(super) fn versioned_includes(root: &Path) -> Vec<(String, String)> {
    let common = git(
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        root,
    );
    let git_dir = PathBuf::from(&common);
    let trees: Vec<PathBuf> = list(root).into_iter().map(|t| t.path).collect();
    let pattern = r"^include(if\..*)?\.path$";
    let entries = git(&["config", "--local", "--get-regexp", pattern], root);
    entries
        .lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(_, value)| in_working_tree(&resolve(value, &git_dir), &trees, &git_dir))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[cfg(test)]
#[path = "exposure_test.rs"]
mod tests;
