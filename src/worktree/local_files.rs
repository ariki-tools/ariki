//! Files git ignores are in no commit, so a landed branch says nothing about them: a local
//! database or an `.env` would be lost with the worktree. What a tool rebuilds
//! (`worktree.regenerable`) and exact copies of the main checkout's files may go.

mod copied;
mod ignored;
mod regenerable;

use copied::copied;
use ignored::{files, ignored};
use regenerable::regenerable;
use std::path::Path;

const SHOWN: usize = 3;

/// The ignored files that exist only in this worktree. None when git cannot tell.
fn only_here(main: &Path, tree: &Path, names: &[String]) -> Option<Vec<String>> {
    let mut paths = ignored(tree, ".", true)?;
    paths.retain(|path| !regenerable(path, names));
    let listed: Option<Vec<_>> = paths.into_iter().map(|p| files(tree, p)).collect();
    let mut found = listed?.concat();
    found.retain(|file| !regenerable(file, names) && !copied(main, tree, file));
    Some(found)
}

fn describe(files: &[String]) -> String {
    let shown = files[..files.len().min(SHOWN)].join(", ");
    let more = match files.len().saturating_sub(SHOWN) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    format!("ignored files found nowhere else: {shown}{more}")
}

/// Why the ignored files stop a worktree from going, or None when none would be lost.
pub(super) fn reason(main: &Path, tree: &Path, names: &[String]) -> Option<String> {
    match only_here(main, tree, names) {
        None => Some("could not list the files git ignores".into()),
        Some(files) => (!files.is_empty()).then(|| describe(&files)),
    }
}

#[cfg(test)]
#[path = "local_files_test.rs"]
mod tests;
