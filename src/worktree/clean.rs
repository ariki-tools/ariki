//! Remove the worktrees whose work has landed in the base (merged, rebased or squashed).
//! What makes one stay is in `keep`.

use super::keep::{Rules, keep_reason};
use super::{Tree, in_use, list};
use crate::config::Config;
use crate::util::{git, run};
use std::path::Path;

/// Removing the others takes time, and somebody may have moved in since the first look.
fn remove_if_free(root: &Path, tree: &Tree) -> String {
    match in_use::reason(&tree.path, in_use::processes().as_deref()) {
        Some(why) => format!("· kept {}: {why}", tree.branch),
        None => remove(root, tree),
    }
}

fn remove(root: &Path, tree: &Tree) -> String {
    let path = tree.path.to_string_lossy();
    let out = run(&["git", "worktree", "remove", &path], root, 60);
    if !out.ok() {
        return format!("✗ {}: {}", tree.branch, out.text);
    }
    git(&["branch", "-D", &tree.branch], root);
    format!("✓ removed {} ({path})", tree.branch)
}

fn decide(root: &Path, tree: &Tree, rules: &Rules, apply: bool) -> String {
    match keep_reason(root, tree, rules) {
        Some(why) => format!("· kept {}: {why}", tree.branch),
        None if apply => remove_if_free(root, tree),
        None => format!("→ would remove {} ({})", tree.branch, tree.path.display()),
    }
}

/// Remove what has landed (`apply`), or say what would go and what stays and why.
pub fn clean(root: &Path, cfg: &Config, apply: bool) -> Vec<String> {
    let rules = Rules::new(root, cfg);
    let others = list(root).into_iter().filter(|t| t.path != rules.main);
    let mut report: Vec<String> = others.map(|t| decide(root, &t, &rules, apply)).collect();
    git(&["worktree", "prune"], root);
    if report.is_empty() {
        report.push("no worktrees besides the main checkout".into());
    }
    report
}
