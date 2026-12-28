//! Measure committed bytes without checking out branches, running filters or following links.
use super::{Report, report};
use crate::util::git_output;
mod batch;
mod clone;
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

// Invalid path encoding can also yield empty output. Confirm the tree size.
fn empty_tree(root: &Path, base: &str) -> bool {
    let tree = format!("{base}^{{tree}}");
    crate::util::git(&["cat-file", "-s", &tree], root) == "0"
}

pub(super) fn measure(root: &Path, base: &str) -> Result<Report, String> {
    let Some(tmp) = committed(root, base)? else {
        return Ok(Report::default());
    };
    report(tmp.path())
}

pub(in crate::gates) fn committed(
    root: &Path,
    base: &str,
) -> Result<Option<tempfile::TempDir>, String> {
    let listing = git_output(&["ls-tree", "-rz", "--full-tree", base], root, 60);
    if !listing.ok() {
        return Err("Cannot list committed files for duplication.".into());
    }
    if listing.text.is_empty() && empty_tree(root, base) {
        return Ok(None);
    }
    if !listing.text.ends_with('\0') {
        return Err("Cannot read the duplication baseline tree.".into());
    }
    snapshot(root, &listing.text)
        .map(Some)
        .map_err(snapshot_error)
}

fn snapshot(root: &Path, records: &str) -> std::io::Result<tempfile::TempDir> {
    let tmp = tempfile::tempdir()?;
    batch::materialize(root, tmp.path(), records)?;
    // Kimün needs a repository boundary to honor tracked .gitignore rules.
    // Never copy repository metadata or initialize hooks in the snapshot.
    std::fs::create_dir(tmp.path().join(".git"))?;
    Ok(tmp)
}

fn snapshot_error(error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::AlreadyExists {
        return "Git paths collide. Use a case-sensitive filesystem for temporary files.".into();
    }
    format!("Cannot read committed files: {error}")
}

pub(super) fn current(root: &Path) -> Result<Report, String> {
    let status = git_output(
        &["status", "--porcelain", "--untracked-files=normal"],
        root,
        60,
    );
    if !status.ok() {
        return Err("Cannot determine the duplication scope.".into());
    }
    // Keep dirty push checks and independently enforced local Kimün limits.
    let live = report(root)?;
    if !status.text.is_empty() {
        return Ok(live);
    }
    let committed = measure(root, "HEAD")?;
    if live.metrics != committed.metrics {
        return Err("Working tree and HEAD duplication counts differ. Check generated files, filters and local settings.".into());
    }
    Ok(committed)
}
