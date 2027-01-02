//! Remove the worktrees whose work has landed in the base (merged, rebased or squashed).
//! What makes one stay is in `keep`.

use super::keep::keep_reason;
use super::rules::Rules;
use super::{Tree, dirty, list};
use crate::config::Config;
use crate::util::{git, run};
use std::path::Path;

pub(super) fn remove_if_safe(root: &Path, tree: &Tree, rules: &mut Rules) -> String {
    let late = || dirty(&tree.path).then(|| "uncommitted changes".into());
    match rules.at_risk_now(&tree.path).or_else(late) {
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

fn decide(root: &Path, tree: &Tree, rules: &mut Rules, apply: bool) -> String {
    match keep_reason(root, tree, rules) {
        Some(why) => format!("· kept {}: {why}", tree.branch),
        None if apply => remove_if_safe(root, tree, rules),
        None => format!("→ would remove {} ({})", tree.branch, tree.path.display()),
    }
}

/// Remove what has landed (`apply`), or say what would go and what stays and why.
pub fn clean(root: &Path, cfg: &Config, apply: bool) -> Vec<String> {
    let mut rules = Rules::new(root, cfg);
    let mut others = list(root);
    others.retain(|t| t.path != rules.main);
    let trees = others.iter();
    let mut report: Vec<String> = trees.map(|t| decide(root, t, &mut rules, apply)).collect();
    git(&["worktree", "prune"], root);
    if report.is_empty() {
        report.push("no worktrees besides the main checkout".into());
    }
    report
}
