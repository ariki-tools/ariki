//! The lines a change adds to each file, from git's diff: checks that read whole files report
//! only what lands on these lines, so nobody pays for the code they did not touch.

use super::Source;
use crate::util::git;
use std::path::Path;

/// Inclusive 1-based line ranges, or `None` for "the whole file" (new or untracked).
pub type Added = Option<Vec<(usize, usize)>>;

/// `@@ -a,b +c,d @@` → the range `c..=c+d-1`; `d = 0` adds nothing; a missing `d` means 1.
pub(super) fn hunk(line: &str) -> Option<(usize, usize)> {
    let plus = line.split_whitespace().find(|w| w.starts_with('+'))?;
    let mut parts = plus[1..].split(',');
    let start: usize = parts.next()?.parse().ok()?;
    let count: usize = parts.next().map_or(Some(1), |c| c.parse().ok())?;
    (count > 0).then(|| (start, start + count - 1))
}

pub(super) fn parse(diff: &str) -> Vec<(usize, usize)> {
    diff.lines()
        .filter(|l| l.starts_with("@@"))
        .filter_map(hunk)
        .collect()
}

/// What `file` adds, as the stage or the working tree has it against HEAD.
pub fn added(root: &Path, file: &str, source: Source) -> Added {
    let diff = match source {
        Source::Index => git(&["diff", "-U0", "--cached", "--", file], root),
        _ => git(&["diff", "-U0", "HEAD", "--", file], root),
    };
    (!diff.is_empty()).then(|| parse(&diff))
}

pub fn covers(added: &Added, line: usize) -> bool {
    added
        .as_ref()
        .is_none_or(|ranges| ranges.iter().any(|(a, b)| (*a..=*b).contains(&line)))
}

#[cfg(test)]
#[path = "added_test.rs"]
mod tests;
