//! What git ignores in a checkout.

use crate::util::run_data;
use std::path::Path;

/// Ignored paths, NUL-separated by git so any name survives. A folder ignored as a whole ends in
/// `/` when `collapsed`. None when git fails.
pub(super) fn ignored(tree: &Path, under: &str, collapsed: bool) -> Option<Vec<String>> {
    let mut argv = vec!["git", "--literal-pathspecs", "ls-files", "-z", "--others"];
    argv.extend(["--ignored", "--exclude-standard"]);
    if collapsed {
        argv.extend(["--directory", "--no-empty-directory"]);
    }
    argv.extend(["--", under]);
    let out = run_data(&argv, tree, None, 60);
    let paths = out.text.split('\0').filter(|p| !p.trim().is_empty());
    out.ok().then(|| paths.map(String::from).collect())
}

/// The files of an ignored path: itself, or what a folder ignored as a whole holds.
pub(super) fn files(tree: &Path, path: String) -> Option<Vec<String>> {
    match path.ends_with('/') {
        true => ignored(tree, &path, false),
        false => Some(vec![path]),
    }
}
