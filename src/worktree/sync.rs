//! Keep the base and the branches current: fetch, fast-forward the base, and bring a clean
//! branch up to date (rebase when it was never pushed, merge when others may have it).

use super::{Tree, base_branch, base_ref, catch_up, has_remote, list, modified, stack};
use crate::config::Config;
use crate::util::{git, run};
use std::path::Path;

fn count(root: &Path, range: &str) -> usize {
    git(&["rev-list", "--count", range], root)
        .parse()
        .unwrap_or(0)
}

/// Commits the base has that this checkout does not.
pub fn behind(root: &Path, base_ref: &str) -> usize {
    count(root, &format!("HEAD..{base_ref}"))
}

fn fetch(root: &Path) -> Result<(), String> {
    if !has_remote(root) {
        return Err("no remote, nothing to fetch".into());
    }
    let fetched = run(&["git", "fetch", "--prune", "--quiet", "origin"], root, 60).ok();
    fetched
        .then_some(())
        .ok_or_else(|| "fetch failed (offline?): working from what is here".into())
}

/// Move the local base to `remote`: in the checkout that holds it, or as a plain ref.
fn move_base(root: &Path, base: &str, remote: &str) -> String {
    let holder = list(root).into_iter().find(|t| t.branch == base);
    let Some(tree) = holder else {
        git(&["branch", "-f", base, remote], root);
        return format!("{base} → {remote}");
    };
    if modified(&tree.path) {
        return format!(
            "{base} has local changes in {}: not updated",
            tree.path.display()
        );
    }
    let out = run(
        &["git", "merge", "--ff-only", "--quiet", remote],
        &tree.path,
        60,
    );
    if out.ok() {
        format!("{base} up to date with {remote}")
    } else {
        format!("{base}: could not fast-forward: {}", out.text)
    }
}

/// Fetch, then move the local base to the remote's when that is a fast-forward.
pub fn sync_base(root: &Path, base: &str) -> String {
    if let Err(why) = fetch(root) {
        return format!("{base}: {why}");
    }
    let remote = format!("origin/{base}");
    match count(root, &format!("{remote}..{base}")) {
        0 => move_base(root, base, &remote),
        ahead => format!(
            "{base} has {ahead} local commits not on origin: never commit to {base}; move them to a branch"
        ),
    }
}

/// The base, as one sync sees it.
struct Base {
    name: String,
    reference: String,
    mode: String,
}

/// Bring one branch up to date with its parent (or the base), or say why not.
fn update(root: &Path, tree: &Tree, base: &Base) -> Option<String> {
    let name = &tree.branch;
    if name.is_empty() || *name == base.name {
        return None;
    }
    let target = stack::parent(root, name, &base.name, &base.reference, true);
    let behind_by = behind(&tree.path, &target);
    let status = if behind_by == 0 {
        format!("up to date with {target}")
    } else if modified(&tree.path) {
        format!(
            "{behind_by} behind {target}, has uncommitted changes: commit, then `ariki wt sync`"
        )
    } else {
        catch_up::catch_up(tree, &base.mode, &target, behind_by)
    };
    Some(format!("{name}: {status}"))
}

/// Fetch, fast-forward the base, update this checkout's branch (or every clean one, parents
/// before the branches stacked on them).
pub fn sync(root: &Path, cfg: &Config, all: bool) -> Vec<String> {
    let name = base_branch(root, cfg);
    let mut report = vec![sync_base(root, &name)];
    let base = Base {
        reference: base_ref(root, &name),
        name,
        mode: cfg.worktree.update.clone(),
    };
    let here = git(&["rev-parse", "--show-toplevel"], root);
    let mut trees: Vec<Tree> = list(root)
        .into_iter()
        .filter(|t| all || t.path.to_string_lossy() == here)
        .collect();
    trees.sort_by_cached_key(|t| stack::depth(root, &t.branch, &base.name, &base.reference));
    report.extend(trees.iter().filter_map(|t| update(root, t, &base)));
    report
}
