//! Stacked branches (f0 → f1 → f2, one pull request per level): each branch is brought up to
//! date with its parent, not with the base. The parent is, in order:
//!
//! 1. `branch.<b>.ariki-parent`, set by `ariki wt new <b> --from <parent>`;
//! 2. the branch's upstream when it is another branch (`branch.<b>.merge`);
//! 3. the base of its pull request on GitHub (`gh`), when sync may ask, remembered in (1).
//!
//! A parent whose work already landed in the base no longer counts: the branch follows the base.

use super::landed::landed;
use crate::util::{git, run, which};
use std::path::Path;

fn key(branch: &str) -> String {
    format!("branch.{branch}.ariki-parent")
}

pub fn set_parent(root: &Path, branch: &str, parent: &str) {
    git(&["config", "--local", &key(branch), parent], root);
}

fn configured(root: &Path, branch: &str) -> Option<String> {
    Some(git(&["config", "--local", &key(branch)], root)).filter(|p| !p.is_empty())
}

/// `branch.<b>.merge = refs/heads/<other>`: tracking another branch, not its own remote copy.
fn upstream_parent(root: &Path, branch: &str) -> Option<String> {
    let merge = git(&["config", &format!("branch.{branch}.merge")], root);
    let name = merge.strip_prefix("refs/heads/")?;
    (name != branch).then(|| name.to_string())
}

fn pull_request_base(root: &Path, branch: &str) -> Option<String> {
    if !which("gh") {
        return None;
    }
    let argv = [
        "gh",
        "pr",
        "view",
        branch,
        "--json",
        "baseRefName",
        "-q",
        ".baseRefName",
    ];
    let out = run(&argv, root, 15);
    let base = out.text.trim().to_string();
    (out.ok() && !base.is_empty()).then(|| {
        set_parent(root, branch, &base);
        base
    })
}

pub(crate) fn local_branch(root: &Path, name: &str) -> bool {
    let reference = format!("refs/heads/{name}");
    run(&["git", "show-ref", "--verify", "-q", &reference], root, 10).ok()
}

/// What a branch should be brought up to date with: its live parent, or the base.
pub fn parent(root: &Path, branch: &str, base: &str, base_ref: &str, ask_github: bool) -> String {
    let found = configured(root, branch)
        .or_else(|| upstream_parent(root, branch))
        .or_else(|| {
            ask_github
                .then(|| pull_request_base(root, branch))
                .flatten()
        });
    let live = |p: &String| p != base && local_branch(root, p) && !landed(root, p, base_ref);
    found.filter(live).unwrap_or_else(|| base_ref.to_string())
}

/// How many parents above a branch before the base: parents sync first.
pub fn depth(root: &Path, branch: &str, base: &str, base_ref: &str) -> usize {
    let mut current = branch.to_string();
    for level in 0..16 {
        let up = parent(root, &current, base, base_ref, false);
        if up == base_ref {
            return level;
        }
        current = up;
    }
    16
}
