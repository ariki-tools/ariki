//! Read blobs without fetching, on any Git this project supports.
use crate::util::git_output;
use std::io;
use std::path::Path;

// Only a partial clone can fetch a missing object. Elsewhere, omit the flag so
// that Git older than 2.45, which rejects it, can still read the baseline.
pub(super) fn cat_file(root: &Path) -> io::Result<&'static [&'static str]> {
    const PROMISOR: &str =
        r"^(extensions\.partialclone|remote\..*\.(promisor|partialclonefilter))$";
    let found = git_output(&["config", "--get-regexp", PROMISOR], root, 30);
    match found.code {
        1 => Ok(&["git", "cat-file", "--batch"]),
        0 if git_output(&["--no-lazy-fetch", "version"], root, 30).ok() => {
            Ok(&["git", "--no-lazy-fetch", "cat-file", "--batch"])
        }
        0 => Err(io::Error::other(
            "a partial clone needs Git 2.45 or newer. Upgrade Git or use a full clone",
        )),
        _ => Err(io::Error::other("cannot read the Git configuration")),
    }
}
