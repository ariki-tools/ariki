//! Read committed files and compare revisions without fetching missing blobs.
use super::{Output, command, git_output};
use std::io;
use std::path::Path;

/// Resolve support once per comparison, including when it needs a diff per file.
pub(crate) struct OfflineGit<'a> {
    pub root: &'a Path,
    options: &'static [&'static str],
}

impl<'a> OfflineGit<'a> {
    pub fn new(root: &'a Path) -> io::Result<Self> {
        Ok(Self {
            root,
            options: offline_options(root)?,
        })
    }

    pub fn output(&self, args: &[&str]) -> Output {
        git_output(&[self.options, args].concat(), self.root, 60)
    }

    pub fn batch(&self) -> std::process::Command {
        let mut git = command(&["git"], Some(self.root), true);
        git.args(self.options).args(["cat-file", "--batch"]);
        git
    }
}

// Older Git rejects the flag. Only omit it after ruling out a partial clone.
fn offline_options(root: &Path) -> io::Result<&'static [&'static str]> {
    if git_output(&["--no-lazy-fetch", "version"], root, 30).ok() {
        return Ok(&["--no-lazy-fetch"]);
    }
    if partial_clone(root)? {
        return Err(io::Error::other(
            "a partial clone needs Git 2.45 or newer. Upgrade Git or use a full clone",
        ));
    }
    Ok(&[])
}

fn partial_clone(root: &Path) -> io::Result<bool> {
    const FILTER: &str = r"^(extensions\.partialclone|remote\..*\.partialclonefilter)$";
    let filter = git_output(&["config", "--get-regexp", FILTER], root, 30);
    // Let Git interpret boolean spellings, including a bare promisor and explicit false.
    let flags = [
        "config",
        "--bool",
        "--get-regexp",
        r"^remote\..*\.promisor$",
    ];
    let remotes = git_output(&flags, root, 30);
    match (filter.code, remotes.code) {
        (0, _) => Ok(true),
        (1, 1) => Ok(false),
        (1, 0) => {
            Ok(remotes.text.is_empty()
                || remotes.text.lines().any(|line| !line.ends_with(" false")))
        }
        _ => Err(io::Error::other("cannot read the Git configuration")),
    }
}

#[cfg(test)]
#[path = "offline_test.rs"]
mod tests;
