//! Remove the worktrees whose work has landed in the base (merged, rebased or squashed).
//! What makes one stay is in `keep`.

pub(super) mod after_delete;
pub(super) mod branch;

use super::keep::keep_reason;
use super::rules::Rules;
use super::{Tree, dirty, list};
use crate::config::Config;
use crate::util::run;
pub(super) use branch::delete_if_unchanged;
use std::path::Path;

pub(super) fn remove_if_safe(root: &Path, tree: &Tree, rules: &mut Rules) -> String {
    let late = || dirty(&tree.path).then(|| "uncommitted changes".into());
    match rules.at_risk_now(&tree.path).or_else(late) {
        Some(why) => format!("· kept {}: {why}", tree.branch),
        None if list(root).contains(tree) => remove(root, tree),
        None => format!("· kept {}: checkout changed or unavailable", tree.branch),
    }
}

fn remove(root: &Path, tree: &Tree) -> String {
    let path = tree.path.to_string_lossy();
    let out = run(&["git", "worktree", "remove", &path], root, 60);
    if !out.ok() {
        return format!("✗ {}: {}", tree.branch, out.text);
    }
    if delete_if_unchanged(root, tree) {
        return format!("✓ removed {} ({path})", tree.branch);
    }
    format!(
        "· removed {path}. Verify branch {} before continuing. Last inspected commit: {}",
        tree.branch, tree.head
    )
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
    if others.is_empty() {
        return vec!["no worktrees besides the main checkout".into()];
    }
    others
        .iter()
        .map(|tree| decide(root, tree, &mut rules, apply))
        .collect()
}
