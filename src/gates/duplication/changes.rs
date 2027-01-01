//! Intersect Kimün locations with added lines in the working tree.
use super::Report;
use super::overlap::{Span, check_file};
use crate::checks::added_ranges;
use crate::util::OfflineGit;
use std::collections::BTreeSet;

fn paths(git: &OfflineGit, args: &[&str]) -> Result<BTreeSet<String>, String> {
    let out = git.output(args);
    if !out.ok() {
        return Err("Cannot list changes for duplication check.".into());
    }
    Ok(out.text.split_terminator('\0').map(String::from).collect())
}

fn additions(git: &OfflineGit, base: &str, file: &str) -> Result<Vec<Span>, String> {
    let args = [
        "--literal-pathspecs",
        "diff",
        "--no-color",
        "--merge-base",
        "--no-ext-diff",
        "--no-textconv",
        "--no-renames",
        "--text",
        "-U0",
        base,
        "--",
        file,
    ];
    let diff = git.output(&args);
    if !diff.ok() {
        return Err(format!("Cannot compare {file:?}."));
    }
    Ok(added_ranges(&diff.text))
}

pub(super) fn changed_blocks(git: &OfflineGit, base: &str, report: Report) -> Result<(), String> {
    let args = [
        "diff",
        "--merge-base",
        "--name-only",
        "-z",
        "--no-renames",
        base,
        "--",
    ];
    let tracked = paths(git, &args)?;
    let args = ["ls-files", "--others", "--exclude-standard", "-z"];
    let untracked = paths(git, &args)?;
    let files = report.by_file();
    for file in untracked.iter().filter(|file| files.contains_key(*file)) {
        check_file(file, &files[file], &[(1, usize::MAX)])?;
    }
    for file in tracked.iter().filter(|file| files.contains_key(*file)) {
        check_file(file, &files[file], &additions(git, base, file)?)?;
    }
    Ok(())
}
