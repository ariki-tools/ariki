//! Measure committed bytes without checking out branches, running filters or following links.
use super::{Metrics, report};
use crate::util::git_output;
mod batch;
mod objects;
use std::path::Path;

pub(super) fn fork(root: &Path, target: &str) -> Result<String, String> {
    let target = crate::ci::resolve_commit(root, target)?;
    let out = git_output(&["merge-base", "--all", "HEAD", &target], root, 30);
    if !out.ok() || out.text.lines().count() != 1 {
        return Err("Need one merge base. Fetch the target and complete history first.".into());
    }
    Ok(out.text)
}

pub(super) fn measure(root: &Path, base: &str) -> Result<Metrics, String> {
    let listing = git_output(&["ls-tree", "-rz", "--full-tree", base], root, 60);
    if !listing.ok() || !listing.text.ends_with('\0') {
        return Err("Cannot read the duplication baseline tree.".into());
    }
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    batch::materialize(root, tmp.path(), &listing.text)
        .map_err(|e| format!("Cannot read baseline: {e}"))?;
    report(tmp.path()).map(|r| r.metrics)
}
