//! Resolve the commits once and discard the verdict if HEAD moves.
use crate::{
    gates,
    util::{git, git_output},
};
use std::path::Path;
const DIRTY: &str =
    "uncommitted changes: commit them first (ariki ci checks HEAD, and what it signs off is HEAD)";

fn resolve(root: &Path, reference: &str, kind: &str) -> Result<String, String> {
    let sha = git(
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{reference}^{{{kind}}}"),
        ],
        root,
    );
    if matches!(sha.len(), 40 | 64) && sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(sha)
    } else {
        Err("Cannot resolve the CI range. Commit your work and use ariki ci --base <existing-branch>.".into())
    }
}

pub(crate) fn resolve_commit(root: &Path, reference: &str) -> Result<String, String> {
    resolve(root, reference, "commit")
}

pub(super) fn require_clean(root: &Path) -> Result<(), String> {
    let status = git_output(&["status", "--porcelain"], root, 60);
    if !status.ok() || !status.text.is_empty() {
        return Err(DIRTY.into());
    }
    Ok(())
}

pub(crate) fn snapshot(root: &Path, base: &str) -> Result<(String, String), String> {
    require_clean(root)?;
    Ok((resolve_commit(root, base)?, resolve_commit(root, "HEAD")?))
}

pub(super) fn tree(root: &Path, head: &str) -> Result<String, String> {
    resolve(root, head, "tree")
}

pub(super) fn check_head(root: &Path, expected: &str, actual: &str) -> Result<(), String> {
    if actual != expected {
        gates::clear_status(root, "ci");
        return Err("HEAD changed during CI".into());
    }
    Ok(())
}
