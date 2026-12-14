//! The newest states are kept, the one in use always; a state that holds no index goes.

use super::store::{base, has_index, used};
use std::path::{Path, PathBuf};

/// States kept; older ones are removed after each run.
const KEPT: usize = 3;

/// The states other than `current`, the most recently used first.
fn others(root: &Path, current: &str) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(base(root))
        .into_iter()
        .flatten()
        .flatten();
    let dirs = entries.map(|e| e.path()).filter(|p| p.is_dir());
    let other = dirs.filter(|p| p.file_name().is_some_and(|n| n != current));
    let mut dated: Vec<_> = other.filter_map(|p| Some((used(&p)?, p))).collect();
    dated.sort_by_key(|d| std::cmp::Reverse(d.0));
    dated.into_iter().map(|d| d.1).collect()
}

/// Keep the newest states, the current one always; drop states that hold no index.
pub fn prune(root: &Path, current: &str) {
    let old = others(root, current).into_iter().skip(KEPT - 1);
    old.for_each(|p| drop(std::fs::remove_dir_all(p)));
    let current = base(root).join(current);
    if current.is_dir() && !has_index(&current) {
        let _ = std::fs::remove_dir_all(current);
    }
}

#[cfg(test)]
#[path = "prune_test.rs"]
mod tests;
