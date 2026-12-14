//! Keeping a tool's report to what a change adds, for tools with no "new issues only" mode.

use super::Source;
use super::added::{added, covers};
use std::path::Path;

/// `[tool] path:line:…` → the file, relative to the root, and the line.
fn location(root: &Path, cwd: &Path, report_line: &str) -> Option<(String, usize)> {
    let mut parts = report_line.split_once("] ")?.1.split(':');
    let (path, line) = (parts.next()?, parts.next()?.parse().ok()?);
    let file = cwd.join(path);
    let file = file.strip_prefix(root).ok()?.display().to_string();
    Some((file, line))
}

/// The lines of a tool's report that land on what the change adds (a line without a
/// location is kept); None when nothing is left.
pub fn on_added(root: &Path, cwd: &Path, report: &str) -> Option<String> {
    let new = |l: &&str| {
        location(root, cwd, l)
            .is_none_or(|(file, line)| covers(&added(root, &file, Source::Worktree), line))
    };
    let kept: Vec<&str> = report.lines().filter(new).collect();
    (!kept.is_empty()).then(|| kept.join("\n"))
}

#[cfg(test)]
#[path = "report_test.rs"]
mod tests;
