//! Work happens in worktrees, never on the base branch. `ariki wt new` starts one from the
//! freshest base, `sync` keeps the base and the branches current, `clean` removes the
//! worktrees whose work has landed, and never one in use or with work that exists nowhere else.

mod catch_up;
mod clean;
mod in_use;
mod keep;
mod landed;
mod local_files;
mod rules;
mod stack;
mod sync;

pub use clean::clean;
pub use stack::parent;
pub use sync::{behind, sync, sync_base};

use crate::config::Config;
use crate::util::{git, git_output, run};
use std::path::{Path, PathBuf};

/// One checkout of the repository.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Tree {
    pub path: PathBuf,
    pub branch: String,
    pub head: String,
}

fn field<'a>(block: &'a str, key: &str) -> &'a str {
    block
        .lines()
        .find_map(|l| l.strip_prefix(key))
        .unwrap_or("")
}

fn parse_block(block: &str) -> Tree {
    Tree {
        path: PathBuf::from(field(block, "worktree ")),
        branch: field(block, "branch refs/heads/").into(),
        head: field(block, "HEAD ").into(),
    }
}

/// Parse `git worktree list --porcelain`.
pub(crate) fn parse_list(text: &str) -> Vec<Tree> {
    let blocks = text.split("\n\n").filter(|b| !b.trim().is_empty());
    blocks.map(parse_block).collect()
}

pub fn list(root: &Path) -> Vec<Tree> {
    parse_list(&git(&["worktree", "list", "--porcelain"], root))
}

/// The main checkout: the first worktree git lists.
pub fn main_root(root: &Path) -> PathBuf {
    list(root)
        .first()
        .map_or_else(|| root.to_path_buf(), |t| t.path.clone())
}

pub(crate) fn has_remote(root: &Path) -> bool {
    !git(&["remote", "get-url", "origin"], root).is_empty()
}

fn local_branch_exists(root: &Path, name: &str) -> bool {
    run(
        &[
            "git",
            "show-ref",
            "--verify",
            "-q",
            &format!("refs/heads/{name}"),
        ],
        root,
        10,
    )
    .ok()
}

/// The branch work starts from: configured, else the remote's default, else main or master.
pub fn base_branch(root: &Path, cfg: &Config) -> String {
    if !cfg.worktree.base.is_empty() {
        return cfg.worktree.base.clone();
    }
    let remote_head = git(
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
        root,
    );
    if let Some(name) = remote_head.strip_prefix("origin/") {
        return name.to_string();
    }
    let protected = cfg.guard.protected_branches.iter();
    let found = protected.clone().find(|b| local_branch_exists(root, b));
    found
        .or(protected.clone().next())
        .cloned()
        .unwrap_or_else(|| "main".into())
}

/// The ref the base is compared with: `origin/<base>` when there is a remote copy.
pub fn base_ref(root: &Path, base: &str) -> String {
    let remote = format!("origin/{base}");
    let exists = run(&["git", "rev-parse", "--verify", "-q", &remote], root, 10).ok();
    if exists { remote } else { base.to_string() }
}

/// Where a new worktree goes: `dir` from the config, `{repo}` replaced, relative to the main
/// checkout; branch slashes become dashes in the folder name.
pub fn path_for(root: &Path, cfg: &Config, name: &str) -> PathBuf {
    let main = main_root(root);
    let repo = main
        .file_name()
        .map_or("repo".into(), |n| n.to_string_lossy());
    let dir = cfg.worktree.dir.replace("{repo}", &repo);
    tidy(&main.join(dir)).join(name.replace('/', "-"))
}

/// `a/b/../c` → `a/c`, without touching the filesystem (the folder may not exist yet).
pub(crate) fn tidy(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Where a new branch starts: its parent when stacked (local, else the remote copy), or the
/// freshest base.
fn start_point(root: &Path, base: &str, from: Option<&str>) -> String {
    match from {
        Some(parent) if stack::local_branch(root, parent) => parent.to_string(),
        Some(parent) => format!("origin/{parent}"),
        None => base_ref(root, base),
    }
}

/// A new branch in a new worktree, from the freshest base or, stacked, from `from`.
pub fn create(
    root: &Path,
    cfg: &Config,
    name: &str,
    from: Option<&str>,
) -> Result<PathBuf, String> {
    let base = base_branch(root, cfg);
    sync_base(root, &base);
    let path = path_for(root, cfg, name);
    let start = start_point(root, &base, from);
    let target = path.to_string_lossy();
    let argv = [
        "git",
        "worktree",
        "add",
        "--no-track",
        "-b",
        name,
        &target,
        &start,
    ];
    let out = run(&argv, root, 120);
    if !out.ok() {
        return Err(out.text);
    }
    if let Some(parent) = from {
        stack::set_parent(root, name, parent);
    }
    Ok(path)
}

/// Whether a checkout has changes git would lose: modified, staged or untracked files.
/// Changes to tracked files only: what a fast-forward, merge or rebase could clash with.
/// Untracked files (an editor's or the Finder's) never stop a sync; they do stop a clean.
pub(crate) fn modified(path: &Path) -> bool {
    !git(&["status", "--porcelain", "--untracked-files=no"], path).is_empty()
}

/// Untracked files count even when the user hides them (`status.showUntrackedFiles = no`), as git
/// would then remove them without a word. A status that fails is not a clean one.
pub(crate) fn dirty(path: &Path) -> bool {
    let argv = ["status", "--porcelain", "--untracked-files=normal"];
    let out = git_output(&argv, path, 60);
    !out.ok() || !out.text.is_empty()
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
