//! What git ignores in a checkout.

use crate::util::command;
use std::path::Path;

/// NUL-separated paths. None when one is not UTF-8: a name that cannot be told is not "no files".
pub(super) fn paths(stdout: Vec<u8>) -> Option<Vec<String>> {
    let text = String::from_utf8(stdout).ok()?;
    let found = text.split('\0').filter(|p| !p.is_empty());
    Some(found.map(String::from).collect())
}

/// A folder ignored as a whole is one path ending in `/` when `collapsed`. None when git fails.
pub(super) fn ignored(tree: &Path, under: &str, collapsed: bool) -> Option<Vec<String>> {
    let mut argv = vec!["git", "--literal-pathspecs", "ls-files", "-z", "--others"];
    argv.extend(["--ignored", "--exclude-standard"]);
    if collapsed {
        argv.extend(["--directory", "--no-empty-directory"]);
    }
    argv.extend(["--", under]);
    let out = command(&argv, Some(tree), false).output().ok()?;
    out.status.success().then(|| paths(out.stdout))?
}

/// The files of an ignored path: itself, or what a folder ignored as a whole holds.
pub(super) fn files(tree: &Path, path: String) -> Option<Vec<String>> {
    match path.ends_with('/') {
        true => ignored(tree, &path, false),
        false => Some(vec![path]),
    }
}
