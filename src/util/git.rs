//! Read Git data without mixing diagnostics into paths and refs.
use super::{Output, command, execute};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Run a Git query with optional stdin, reading stdout alone.
pub fn git_with(args: &[&str], cwd: &Path, stdin: Option<&str>, secs: u64) -> Output {
    // Git may warn even on success. Only stdout contains paths, refs and file contents.
    let mut query = command(&["git"], Some(cwd), stdin.is_some());
    query.args(args).stderr(Stdio::null());
    execute(query, "git", stdin.map(str::as_bytes), secs)
}

/// Run a Git query reading stdout alone, keeping exit status separate from diagnostics.
pub fn git_output(args: &[&str], cwd: &Path, secs: u64) -> Output {
    git_with(args, cwd, None, secs)
}

/// The commits being merged into HEAD while a merge waits for its commit.
pub fn merge_heads(root: &Path) -> Vec<String> {
    let path = git(&["rev-parse", "--git-path", "MERGE_HEAD"], root);
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}

/// git output, or "" when git fails: callers treat both as "nothing there".
pub fn git(args: &[&str], cwd: &Path) -> String {
    let out = git_output(args, cwd, 60);
    if out.ok() { out.text } else { String::new() }
}

/// A failed or incomplete batch cannot identify the code on disk.
pub(crate) fn hash_objects(
    root: &Path,
    mode: &str,
    input: &str,
    count: usize,
    secs: u64,
) -> Option<String> {
    let out = git_with(&["hash-object", mode], root, Some(input), secs);
    (out.ok() && out.text.lines().count() == count).then_some(out.text)
}

pub fn repo_root(cwd: &Path) -> Option<PathBuf> {
    let out = git(&["rev-parse", "--show-toplevel"], cwd);
    (!out.is_empty()).then(|| PathBuf::from(out))
}

pub fn has_head(root: &Path) -> bool {
    !git(&["rev-parse", "--verify", "-q", "HEAD"], root).is_empty()
}

fn paths(text: &str) -> Vec<String> {
    text.split('\0')
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Files changed against HEAD, plus untracked ones, relative to the root.
pub fn changed_files(root: &Path) -> Vec<String> {
    let tracked = if has_head(root) {
        git(&["diff", "--name-only", "-z", "HEAD"], root)
    } else {
        git(&["diff", "--name-only", "-z", "--cached"], root)
    };
    let untracked = git(&["ls-files", "--others", "-z", "--exclude-standard"], root);
    let mut files = paths(&tracked);
    files.extend(paths(&untracked));
    files.sort();
    files.dedup();
    files
}

pub fn staged_files(root: &Path) -> Vec<String> {
    paths(&git(
        &[
            "diff",
            "--cached",
            "--name-only",
            "-z",
            "--diff-filter=ACMR",
        ],
        root,
    ))
}
