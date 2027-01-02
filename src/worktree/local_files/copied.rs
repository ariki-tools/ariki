//! Whether an ignored file is a copy of one in the main checkout.

use std::fs;
use std::path::Path;

fn size(file: &Path) -> Option<u64> {
    fs::metadata(file).ok().map(|m| m.len())
}

/// Compared by size first: a local database can be large.
fn same(ours: &Path, theirs: &Path) -> bool {
    size(ours).is_some()
        && size(ours) == size(theirs)
        && fs::read(ours).ok() == fs::read(theirs).ok()
}

pub(super) fn copied(main: &Path, tree: &Path, path: &str) -> bool {
    same(&tree.join(path), &main.join(path))
}
