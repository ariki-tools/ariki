//! Intersect Kimün locations with added lines in the working tree.
use super::{Location, Report};
use crate::checks::added_ranges;
use crate::util::git_output;
use std::collections::HashSet;
use std::path::Path;

fn paths(root: &Path, args: &[&str]) -> Result<HashSet<String>, String> {
    let out = git_output(args, root, 60);
    if !out.ok() {
        return Err("Cannot list changes for duplication check.".into());
    }
    Ok(out.text.split_terminator('\0').map(String::from).collect())
}

pub(super) fn overlaps(loc: &Location, ranges: &[(usize, usize)]) -> bool {
    ranges
        .iter()
        .any(|&(start, end)| start <= loc.end_line && end >= loc.start_line)
}

fn additions(root: &Path, base: &str, file: &str) -> Result<Vec<(usize, usize)>, String> {
    let options = [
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
    let diff = git_output(&options, root, 60);
    if !diff.ok() {
        return Err(format!("Cannot compare {file:?}."));
    }
    Ok(added_ranges(&diff.text))
}

fn check_file(file: &str, locations: &[Location], ranges: &[(usize, usize)]) -> Result<(), String> {
    if let Some(loc) = locations.iter().find(|loc| overlaps(loc, ranges)) {
        return Err(format!(
            "Added lines overlap a duplicate block at {file:?}:{}-{}.",
            loc.start_line, loc.end_line
        ));
    }
    Ok(())
}

pub(super) fn changed_blocks(root: &Path, base: &str, report: Report) -> Result<(), String> {
    let tracked = paths(
        root,
        &[
            "diff",
            "--merge-base",
            "--name-only",
            "-z",
            "--no-renames",
            base,
            "--",
        ],
    )?;
    let untracked = paths(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    let files = report.by_file();
    for file in untracked.iter().filter(|file| files.contains_key(*file)) {
        check_file(file, &files[file], &[(1, usize::MAX)])?;
    }
    for file in tracked.iter().filter(|file| files.contains_key(*file)) {
        check_file(file, &files[file], &additions(root, base, file)?)?;
    }
    Ok(())
}
