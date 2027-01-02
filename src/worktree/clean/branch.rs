use super::Tree;
use crate::util::git_output;
use std::path::Path;

// Git can accept another commit between our last check and removal of the directory.
// Delete only the inspected ref, and only if no checkout now reports it in use.
pub(crate) fn delete_if_unchanged(root: &Path, tree: &Tree) -> bool {
    let name = format!("refs/heads/{}", tree.branch);
    if !available(root, &name, &tree.head) || !delete_ref(root, &name, &tree.head) {
        return false;
    }
    forget_stack(root, &name, &tree.branch);
    true
}

pub(in crate::worktree) fn delete_ref(root: &Path, name: &str, expected: &str) -> bool {
    let delete = ["update-ref", "--no-deref", "-d", name, expected];
    git_output(&delete, root, 30).ok()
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

fn available(root: &Path, name: &str, head: &str) -> bool {
    let check = [
        "for-each-ref",
        "--format=%(objectname)%(worktreepath)%(symref)",
        name,
    ];
    let usage = git_output(&check, root, 30);
    usage.ok() && !head.is_empty() && usage.text == head
}
