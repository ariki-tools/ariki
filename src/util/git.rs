//! Read Git data without mixing diagnostics into paths and refs.
use super::{command, execute};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// git output, or "" when git fails: callers treat both as "nothing there".
pub fn git(args: &[&str], cwd: &Path) -> String {
    // Git may warn even on success. Only stdout contains paths, refs and file contents.
    let mut query = command(&["git"], Some(cwd), false);
    query.args(args).stderr(Stdio::null());
    let out = execute(query, "git", None, 60);
    if out.ok() { out.text } else { String::new() }
}

pub fn repo_root(cwd: &Path) -> Option<PathBuf> {
    let out = git(&["rev-parse", "--show-toplevel"], cwd);
    (!out.is_empty()).then(|| PathBuf::from(out))
}

pub fn has_head(root: &Path) -> bool {
    !git(&["rev-parse", "--verify", "-q", "HEAD"], root).is_empty()
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Files changed against HEAD, plus untracked ones, relative to the root.
pub fn changed_files(root: &Path) -> Vec<String> {
    let tracked = if has_head(root) {
        git(&["diff", "--name-only", "HEAD"], root)
    } else {
        git(&["diff", "--name-only", "--cached"], root)
    };
    let untracked = git(&["ls-files", "--others", "--exclude-standard"], root);
    let mut files = lines(&tracked);
    files.extend(lines(&untracked));
    files.sort();
    files.dedup();
    files
}

pub fn staged_files(root: &Path) -> Vec<String> {
    lines(&git(
        &["diff", "--cached", "--name-only", "--diff-filter=ACMR"],
        root,
    ))
}
