//! Whether an ignored file is a copy of one in the main checkout.
mod content;
mod regular;

use regular::Candidate;
use std::path::Path;

fn compare(main: &Path, tree: &Path, path: &Path) -> Option<bool> {
    let ours = Candidate::inspect(tree, path)?;
    let theirs = Candidate::inspect(main, path)?;
    Some(
        ours.size() == theirs.size()
            && theirs.independent_of(&ours)?
            && content::same(&ours, &theirs)?
            && ours.unchanged()?
            && theirs.unchanged()?,
    )
}

pub(super) fn copied(main: &Path, tree: &Path, path: &str) -> bool {
    compare(main, tree, Path::new(path)).unwrap_or(false)
}
