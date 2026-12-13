//! Keep the base and the branches current: fetch, fast-forward the base, and bring a clean
//! branch up to date (rebase when it was never pushed, merge when others may have it).

use super::{Tree, base_branch, base_ref, dirty, has_remote, list};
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
    if dirty(&tree.path) {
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

fn has_upstream(path: &Path) -> bool {
    run(&["git", "rev-parse", "--verify", "-q", "@{u}"], path, 10).ok()
}

/// Merge when the branch is pushed (others may have it), rebase when it is only here.
fn strategy<'a>(path: &Path, base_ref: &'a str) -> (&'static str, &'static str, Vec<&'a str>) {
    if has_upstream(path) {
        let argv = vec![
            "git",
            "merge",
            "--no-edit",
            "--signoff",
            "--quiet",
            base_ref,
        ];
        ("merged", "merge", argv)
    } else {
        (
            "rebased onto",
            "rebase",
            vec!["git", "rebase", "--quiet", base_ref],
        )
    }
}

fn catch_up(tree: &Tree, base_ref: &str, behind_by: usize) -> String {
    let (verb, op, argv) = strategy(&tree.path, base_ref);
    if run(&argv, &tree.path, 300).ok() {
        return format!("{verb} {base_ref} (+{behind_by})");
    }
    run(&["git", op, "--abort"], &tree.path, 60);
    format!("conflicts with {base_ref}: left as it was; resolve with `git {op} {base_ref}`")
}

/// Bring one branch up to date with the base, or say why not.
fn update(tree: &Tree, base: &str, base_ref: &str) -> Option<String> {
    let name = &tree.branch;
    if name.is_empty() || name == base {
        return None;
    }
    let behind_by = behind(&tree.path, base_ref);
    let status = if behind_by == 0 {
        "up to date".to_string()
    } else if dirty(&tree.path) {
        format!(
            "{behind_by} behind {base_ref}, has uncommitted changes: commit, then `ariki wt sync`"
        )
    } else {
        catch_up(tree, base_ref, behind_by)
    };
    Some(format!("{name}: {status}"))
}

/// Fetch, fast-forward the base, update this checkout's branch (or every clean one).
pub fn sync(root: &Path, cfg: &Config, all: bool) -> Vec<String> {
    let base = base_branch(root, cfg);
    let mut report = vec![sync_base(root, &base)];
    let base_ref = base_ref(root, &base);
    let here = git(&["rev-parse", "--show-toplevel"], root);
    let trees = list(root).into_iter();
    let chosen = trees.filter(|t| all || t.path.to_string_lossy() == here);
    report.extend(chosen.filter_map(|t| update(&t, &base, &base_ref)));
    report
}
