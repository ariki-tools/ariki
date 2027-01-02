//! Why a worktree must stay: anything that would be lost or interrupted without it.

use super::landed::landed;
use super::rules::Rules;
use super::{Tree, dirty};
use crate::util::git;
use std::path::Path;

/// What stops a worktree from going before its history is even looked at.
fn blocker(tree: &Tree, base: &str) -> Option<&'static str> {
    if tree.branch.is_empty() {
        return Some("detached HEAD");
    }
    if tree.branch == base {
        return Some("it is the base");
    }
    if !tree.path.is_dir() {
        return Some("checkout directory unavailable");
    }
    if dirty(&tree.path) {
        return Some("uncommitted changes");
    }
    (!ever_committed(&tree.path, &tree.branch)).then_some("nothing committed yet")
}

/// A fresh branch looks "merged" (its tip is in the base); its reflog tells it never had a
/// commit of its own. Syncs and rebases do not count.
fn ever_committed(path: &Path, branch: &str) -> bool {
    let log = git(
        &[
            "reflog",
            "show",
            "--format=%gs",
            &format!("refs/heads/{branch}"),
        ],
        path,
    );
    log.lines()
        .any(|l| l.starts_with("commit") || l.starts_with("cherry-pick"))
}

/// None when its work is safe in the base, nobody uses it and no local file would be lost.
pub(super) fn keep_reason(root: &Path, tree: &Tree, rules: &Rules) -> Option<String> {
    if let Some(why) = blocker(tree, &rules.base) {
        return Some(why.into());
    }
    if !landed(root, &tree.head, &rules.base_ref) {
        return Some(format!("not merged into {}", rules.base_ref));
    }
    rules.at_risk(&tree.path)
}
