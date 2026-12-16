//! Worktree commands.

use super::{load, root};
use ariki::config::Config;
use ariki::util::git;
use ariki::worktree::{self, Tree};
use std::path::Path;

fn tree_line(tree: &Tree, base_ref: &str) -> String {
    let lag = match worktree::behind(&tree.path, base_ref) {
        0 => String::new(),
        n => format!("↓{n}"),
    };
    let branch = if tree.branch.is_empty() {
        "(detached)"
    } else {
        &tree.branch
    };
    format!("{branch:30} {lag:5} {}", tree.path.display())
}

pub(crate) fn cmd_wt_new(name: &str, from: Option<&str>) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let path = worktree::create(&root, &cfg, name, from)?;
    println!(
        "worktree {} on branch {name}\ncd {}",
        path.display(),
        path.display()
    );
    Ok(0)
}

pub(crate) fn cmd_wt_list() -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let base = worktree::base_branch(&root, &cfg);
    let base_ref = worktree::base_ref(&root, &base);
    for tree in worktree::list(&root) {
        println!("{}", tree_line(&tree, &base_ref));
    }
    Ok(0)
}

pub(crate) fn cmd_wt_lines(f: impl Fn(&Path, &Config) -> Vec<String>) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    for line in f(&root, &cfg) {
        println!("{line}");
    }
    Ok(0)
}

/// After `init`: where the wiring can be committed.
pub(crate) fn how_to_commit(root: &Path, cfg: &Config) -> String {
    let branch = git(&["symbolic-ref", "--short", "-q", "HEAD"], root);
    let on_base = cfg.worktree.protect_base && cfg.guard.protected_branches.contains(&branch);
    if on_base {
        format!(
            "you are on {branch}, where commits fail: `git switch -c chore/ariki` (the files come along), then commit"
        )
    } else {
        "commit .ariki.toml, justfile and the agent hook files".into()
    }
}
