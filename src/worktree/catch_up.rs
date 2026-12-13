//! Bringing one clean branch up to date with its target: merge or rebase, and on a conflict
//! abort and say so, never leave a checkout half-done.

use super::Tree;
use crate::util::run;
use std::path::Path;

fn has_upstream(path: &Path) -> bool {
    run(&["git", "rev-parse", "--verify", "-q", "@{u}"], path, 10).ok()
}

/// `merge` never rewrites history; `rebase` keeps it linear; `auto` rebases only what was
/// never pushed.
fn merges(path: &Path, mode: &str) -> bool {
    match mode {
        "merge" => true,
        "rebase" => false,
        _ => has_upstream(path),
    }
}

fn strategy<'a>(
    path: &Path,
    mode: &str,
    target: &'a str,
) -> (&'static str, &'static str, Vec<&'a str>) {
    if merges(path, mode) {
        let argv = vec!["git", "merge", "--no-edit", "--signoff", "--quiet", target];
        ("merged", "merge", argv)
    } else {
        (
            "rebased onto",
            "rebase",
            vec!["git", "rebase", "--quiet", target],
        )
    }
}

pub(super) fn catch_up(tree: &Tree, mode: &str, target: &str, behind_by: usize) -> String {
    let (verb, op, argv) = strategy(&tree.path, mode, target);
    if run(&argv, &tree.path, 300).ok() {
        return format!("{verb} {target} (+{behind_by})");
    }
    run(&["git", op, "--abort"], &tree.path, 60);
    format!("conflicts with {target}: left as it was; resolve with `git {op} {target}`")
}
