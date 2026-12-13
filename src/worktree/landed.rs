//! Whether a branch's work is in the base: merged or rebased (its commits are ancestors), or
//! squashed (its whole change, as one commit, is already there).

use crate::util::{git, run};
use std::path::Path;

fn merged(root: &Path, branch: &str, base_ref: &str) -> bool {
    let argv = ["git", "merge-base", "--is-ancestor", branch, base_ref];
    run(&argv, root, 30).ok()
}

/// Squash-merged: the branch's whole change, as one commit, is already in the base. A
/// branch with any commit beyond what was merged does not match and stays.
fn squash_merged(root: &Path, branch: &str, base_ref: &str) -> bool {
    let fork = git(&["merge-base", base_ref, branch], root);
    let tree = git(&["rev-parse", &format!("{branch}^{{tree}}")], root);
    if fork.is_empty() || tree.is_empty() {
        return false;
    }
    let probe = git(
        &[
            "commit-tree",
            &tree,
            "-p",
            &fork,
            "-m",
            "ariki squash probe",
        ],
        root,
    );
    !probe.is_empty() && git(&["cherry", base_ref, &probe], root).starts_with('-')
}

pub(super) fn landed(root: &Path, branch: &str, base_ref: &str) -> bool {
    merged(root, branch, base_ref) || squash_merged(root, branch, base_ref)
}
