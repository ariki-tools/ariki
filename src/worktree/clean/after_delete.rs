//! Recover a branch selected concurrently, or drop obsolete tracking metadata.
use super::Tree;
use crate::util::git_output;
use std::path::Path;

pub(super) fn finish(root: &Path, tree: &Tree, name: &str) -> bool {
    if !unused_after_delete(root, tree, name) {
        return false;
    }
    forget_stack(root, name, &tree.branch);
    true
}

// Unlike branch -D, update-ref leaves tracking settings and ariki-parent behind.
fn forget_stack(root: &Path, name: &str, branch: &str) {
    let check = ["show-ref", "--verify", "--quiet", name];
    if git_output(&check, root, 30).code == 1 {
        let section = format!("branch.{branch}");
        git_output(
            &["config", "--local", "--remove-section", &section],
            root,
            30,
        );
    }
}

// A checkout can switch to the same commit between the usage check and deletion.
// Recreate only a missing ref. A concurrent writer's replacement always wins.
pub(in crate::worktree) fn unused_after_delete(root: &Path, tree: &Tree, name: &str) -> bool {
    let trees = crate::worktree::list(root);
    if !trees.is_empty() && trees.iter().all(|t| t.branch != tree.branch) {
        return true;
    }
    let restore = ["update-ref", "--no-deref", name, &tree.head, ""];
    git_output(&restore, root, 30);
    false
}
