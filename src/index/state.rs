//! The state of the code an index reads: the commit's tree when nothing differs from it on
//! disk, else a digest of that tree and of each changed or untracked file's content. Read
//! only: `git hash-object` without `-w` writes nothing, and only what differs is hashed.

use crate::util::{git, run_with};
use std::path::Path;

/// The paths `git status` shows as differing from HEAD, untracked files included.
fn differing(root: &Path) -> Vec<String> {
    let args = [
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
        "--no-renames",
    ];
    let listed = git(&args, root);
    let entries = listed.split('\0').filter(|e| e.len() > 3);
    entries.map(|e| e[3..].to_string()).collect()
}

/// Each differing path with its content hash, or `gone`.
fn summary(root: &Path, paths: &[String]) -> String {
    let present: Vec<&str> = paths
        .iter()
        .filter(|p| root.join(p).is_file())
        .map(String::as_str)
        .collect();
    let mut args = vec!["hash-object", "--"];
    args.extend(&present);
    let hashes = if present.is_empty() {
        String::new()
    } else {
        git(&args, root)
    };
    let mut hashed = present.iter().zip(hashes.lines());
    let line = |p: &String| match hashed.find(|(q, _)| **q == p.as_str()) {
        Some((_, h)) => format!("{p} {h}\n"),
        None => format!("{p} gone\n"),
    };
    paths.iter().map(line).collect()
}

/// The state of the code on disk; None when git cannot tell.
pub fn state(root: &Path) -> Option<String> {
    let head = git(&["rev-parse", "--verify", "-q", "HEAD^{tree}"], root);
    let paths = differing(root);
    if paths.is_empty() {
        return (!head.is_empty()).then_some(head);
    }
    let digest = format!("{head}\n{}", summary(root, &paths));
    let out = run_with(
        &["git", "hash-object", "--stdin"],
        Some(root),
        Some(&digest),
        30,
    );
    let id = out.text.trim().to_string();
    (out.ok() && !id.is_empty()).then_some(id)
}

#[cfg(test)]
#[path = "state_test.rs"]
mod tests;
