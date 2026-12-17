//! Read Git data without mixing diagnostics into paths and refs.
use super::{Output, command, execute};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Git may warn on success. Preserve the exit code and parse only stdout.
pub fn git_output(args: &[&str], cwd: &Path, stdin: Option<&str>, secs: u64) -> Output {
    let mut query = command(&["git"], Some(cwd), stdin.is_some());
    query.args(args).stderr(Stdio::null());
    execute(query, "git", stdin, secs)
}

/// Git output, or "" when a caller can treat failure as missing data.
pub fn git(args: &[&str], cwd: &Path) -> String {
    let out = git_output(args, cwd, None, 60);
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
    let out = git_output(&["hash-object", mode], root, Some(input), secs);
    (out.ok() && out.text.lines().count() == count).then_some(out.text)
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
