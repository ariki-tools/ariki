//! Distinguish a new project from a checkout that Git cannot inspect.
use ariki::util::{git_output, which};
use std::path::{Path, PathBuf};

pub(super) fn locate() -> Result<Option<PathBuf>, String> {
    if !which("git") {
        return Err("Install Git, then run ariki guide in your project folder.".into());
    }
    let here = super::super::cwd();
    let git = git_output(&["rev-parse", "--show-toplevel"], &here, 30);
    if git.code == 128 && outside(&here) {
        return Ok(None);
    }
    verified_root(&here, git).map(Some)
}

fn verified_root(here: &Path, git: ariki::util::Output) -> Result<PathBuf, String> {
    // Git output is trimmed. Never inspect a sibling whose name lost a trailing space.
    let path = PathBuf::from(&git.text);
    if !git.ok() || !path.is_absolute() || !here.starts_with(&path) {
        return Err("Cannot verify the current checkout path. Check git status.".into());
    }
    Ok(path)
}

fn outside(here: &Path) -> bool {
    // A bare repo, inaccessible metadata or a broken worktree is not a new project.
    ["GIT_DIR", "GIT_WORK_TREE"]
        .iter()
        .all(|key| std::env::var_os(key).is_none())
        && git_output(&["rev-parse", "--git-dir"], here, 30).code == 128
        && here.ancestors().all(missing_metadata)
}

fn missing_metadata(dir: &Path) -> bool {
    dir.join(".git")
        .symlink_metadata()
        .is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
}
