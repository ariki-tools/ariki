//! Measure committed bytes without checking out branches, running filters or following links.
use super::{Report, report};
use crate::util::{OfflineGit, git_output};
mod batch;
mod objects;
mod tree;
use std::path::Path;
pub(in crate::gates) use tree::committed;

pub(super) fn fork(root: &Path, target: &str) -> Result<String, String> {
    let target = crate::ci::resolve_commit(root, target)?;
    let out = git_output(&["merge-base", "--all", "HEAD", &target], root, 30);
    if !out.ok() || out.text.lines().count() != 1 {
        return Err("Need one merge base. Fetch the target and complete history first.".into());
    }
    Ok(out.text)
}

pub(super) fn measure(git: &OfflineGit, base: &str) -> Result<Report, String> {
    let Some(tmp) = tree::read(git, base)? else {
        return Ok(Report::default());
    };
    report(tmp.path())
}

pub(super) fn current(git: &OfflineGit) -> Result<Report, String> {
    let args = ["status", "--porcelain", "--untracked-files=normal"];
    let status = git.output(&args);
    if !status.ok() {
        return Err("Cannot determine the duplication scope.".into());
    }
    // Keep dirty push checks and independently enforced local Kimün limits.
    let live = report(git.root)?;
    if !status.text.is_empty() {
        return Ok(live);
    }
    let committed = measure(git, "HEAD")?;
    if live.metrics != committed.metrics {
        return Err("Working tree and HEAD duplication counts differ. Check generated files, filters and local settings.".into());
    }
    Ok(committed)
}
