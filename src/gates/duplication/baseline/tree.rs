//! Read a local Git tree into an isolated directory shared by the progressive checks.
use super::batch;
use crate::util::OfflineGit;
use std::path::Path;
use tempfile::TempDir;

// Invalid path encoding can also yield empty output. Confirm the tree size.
fn empty_tree(git: &OfflineGit, base: &str) -> bool {
    let tree = format!("{base}^{{tree}}");
    let size = git.output(&["cat-file", "-s", &tree]);
    size.ok() && size.text == "0"
}

pub(in crate::gates) fn committed(root: &Path, base: &str) -> Result<Option<TempDir>, String> {
    let git = OfflineGit::new(root).map_err(snapshot_error)?;
    read(&git, base)
}

pub(super) fn read(git: &OfflineGit, base: &str) -> Result<Option<TempDir>, String> {
    let args = ["ls-tree", "-rz", "--full-tree", base];
    let listing = git.output(&args);
    if !listing.ok() {
        return Err("Cannot list committed files for duplication. Ensure the revision and its trees are available locally.".into());
    }
    if listing.text.is_empty() && empty_tree(git, base) {
        return Ok(None);
    }
    if !listing.text.ends_with('\0') {
        return Err("Cannot read the duplication baseline tree.".into());
    }
    snapshot(git, &listing.text)
        .map(Some)
        .map_err(snapshot_error)
}

fn snapshot(git: &OfflineGit, records: &str) -> std::io::Result<TempDir> {
    let tmp = tempfile::tempdir()?;
    batch::materialize(git, tmp.path(), records)?;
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
