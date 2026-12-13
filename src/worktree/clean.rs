//! Remove the worktrees whose work has landed in the base (merged, rebased or squashed).
//! A worktree stays when it has uncommitted changes or any commit the base lacks.

use super::landed::landed;
use super::{Tree, base_branch, base_ref, dirty, list, main_root};
use crate::config::Config;
use crate::util::{git, run};
use std::path::Path;

/// What stops a worktree from going before its history is even looked at.
fn blocker(tree: &Tree, base: &str) -> Option<&'static str> {
    if tree.branch.is_empty() {
        return Some("detached HEAD");
    }
    if tree.branch == base {
        return Some("it is the base");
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

/// Why a worktree must stay, or None when its work is safe in the base.
fn keep_reason(root: &Path, tree: &Tree, base: &str, base_ref: &str) -> Option<String> {
    if let Some(why) = blocker(tree, base) {
        return Some(why.into());
    }
    let landed = landed(root, &tree.branch, base_ref);
    (!landed).then(|| format!("not merged into {base_ref}"))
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

struct Plan {
    base: String,
    base_ref: String,
    apply: bool,
}

fn decide(root: &Path, tree: &Tree, plan: &Plan) -> String {
    match keep_reason(root, tree, &plan.base, &plan.base_ref) {
        Some(why) => format!("· kept {}: {why}", tree.branch),
        None if plan.apply => remove(root, tree),
        None => format!("→ would remove {} ({})", tree.branch, tree.path.display()),
    }
}

/// Remove what has landed (`apply`), or say what would go and what stays and why.
pub fn clean(root: &Path, cfg: &Config, apply: bool) -> Vec<String> {
    let main = main_root(root);
    let base = base_branch(root, cfg);
    let plan = Plan {
        base_ref: base_ref(root, &base),
        base,
        apply,
    };
    let others = list(root).into_iter().filter(|t| t.path != main);
    let mut report: Vec<String> = others.map(|t| decide(root, &t, &plan)).collect();
    git(&["worktree", "prune"], root);
    if report.is_empty() {
        report.push("no worktrees besides the main checkout".into());
    }
    report
}
