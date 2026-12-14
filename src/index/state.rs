//! The state of the code an index reads: the tree of the working directory as it is,
//! untracked files included, written through a throwaway index so the stage is never touched.

use std::path::Path;
use std::process::Command;

/// `git` with a throwaway index; its output when it succeeds.
fn git_scratch(root: &Path, index: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_INDEX_FILE", index)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    out.status.success().then_some(text)
}

/// The tree of the code on disk, tracked or not; None when git cannot tell.
pub fn state(root: &Path) -> Option<String> {
    let scratch = tempfile::tempdir().ok()?;
    let index = scratch.path().join("index");
    git_scratch(root, &index, &["add", "-A", "."])?;
    git_scratch(root, &index, &["write-tree"]).filter(|t| !t.is_empty())
}

#[cfg(test)]
#[path = "state_test.rs"]
mod tests;
