//! Whether an ignored file is a copy of one in the main checkout.

use std::fs;
use std::path::Path;

fn size(file: &Path) -> Option<u64> {
    fs::metadata(file).ok().map(|m| m.len())
}

/// Compared by size first: a local database can be large. What cannot be read is not a copy.
fn same(ours: &Path, theirs: &Path) -> bool {
    size(ours) == size(theirs)
        && matches!((fs::read(ours), fs::read(theirs)), (Ok(a), Ok(b)) if a == b)
}

pub(super) fn copied(main: &Path, tree: &Path, path: &str) -> bool {
    same(&tree.join(path), &main.join(path))
}
