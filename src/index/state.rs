//! The state of the code an index reads: the commit's tree when nothing differs from it on
//! disk, else a digest of that tree and of each changed or untracked file's content. Read
//! only: `git hash-object` without `-w` writes nothing, and only what differs is hashed.

use crate::util::{git, run_with};
use std::collections::HashMap;
use std::path::Path;

fn names(listed: &str) -> impl Iterator<Item = String> + '_ {
    listed
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
}

/// The paths that differ from HEAD (deleted ones included) and the untracked ones, sorted.
fn differing(root: &Path, head: &str) -> Vec<String> {
    let tracked = match head.is_empty() {
        true => git(&["ls-files", "-z"], root),
        false => git(&["diff", "--name-only", "-z", "HEAD"], root),
    };
    let untracked = git(&["ls-files", "-o", "--exclude-standard", "-z"], root);
    let mut paths: Vec<String> = names(&tracked).chain(names(&untracked)).collect();
    paths.sort();
    paths.dedup();
    paths
}

/// Each path that still exists with its content hash, read through stdin: no limit on how
/// many.
fn hashes<'a>(root: &Path, present: &[&'a str]) -> HashMap<&'a str, String> {
    let stdin = present.join("\n");
    let argv = ["git", "hash-object", "--stdin-paths"];
    let out = run_with(&argv, Some(root), Some(&stdin), 60);
    let lines = out.text.lines().map(str::to_string);
    present.iter().copied().zip(lines).collect()
}

/// Each differing path with its content hash, or `gone`.
fn summary(root: &Path, paths: &[String]) -> String {
    let present: Vec<&str> = paths
        .iter()
        .filter(|p| root.join(p).is_file())
        .map(String::as_str)
        .collect();
    let hashed = hashes(root, &present);
    let line = |p: &String| {
        let hash = hashed.get(p.as_str()).map_or("gone", String::as_str);
        format!("{p} {hash}\n")
    };
    paths.iter().map(line).collect()
}

/// The state of the code on disk; None when git cannot tell.
pub fn state(root: &Path) -> Option<String> {
    let head = git(&["rev-parse", "--verify", "-q", "HEAD^{tree}"], root);
    let paths = differing(root, &head);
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
