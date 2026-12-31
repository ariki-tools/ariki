//! What a merge brings in unchanged was written and checked elsewhere. Only what differs
//! from every parent is this commit's work, and only the published default branch counts
//! as already reviewed at push.

use crate::util::{git, git_output, merge_heads};
use std::collections::BTreeSet;
use std::path::Path;

const PUBLISHED: [&str; 3] = ["origin/HEAD", "origin/main", "origin/master"];

/// The staged paths that differ from `rev`, or None when Git cannot tell.
fn differs(root: &Path, rev: &str) -> Option<BTreeSet<String>> {
    let args = ["diff", "--cached", "--name-only", "-z", "--no-renames", rev];
    let out = git_output(&args, root, 60);
    out.ok()
        .then(|| out.text.split_terminator('\0').map(String::from).collect())
}

/// During a merge, the staged paths that match neither side. None outside a merge or
/// when Git cannot tell, so that everything staged stays checked.
pub(super) fn own_paths(root: &Path) -> Option<BTreeSet<String>> {
    let heads = merge_heads(root);
    if heads.is_empty() {
        return None;
    }
    let mut own = differs(root, "HEAD")?;
    for head in heads {
        let other = differs(root, &head)?;
        own.retain(|path| other.contains(path));
    }
    Some(own)
}

/// Where a push starts when it brings in new commits of the published default branch:
/// where `local` now meets it, as a pull request would be measured.
pub(super) fn past_default(root: &Path, local: &str, base: String) -> String {
    let met = PUBLISHED
        .iter()
        .map(|name| git(&["merge-base", local, name], root))
        .find(|sha| !sha.is_empty());
    let known = |sha: &String| git_output(&["merge-base", "--is-ancestor", sha, &base], root, 30);
    match met {
        Some(sha) if known(&sha).code == 1 => sha,
        _ => base,
    }
}
