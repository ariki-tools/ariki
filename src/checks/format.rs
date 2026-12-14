//! Formatting without the agent: right after an edit, each file goes through the project's
//! formatter, so no tokens are spent on layout and the agent never hears about it. A file
//! that was not formatted before the edit is left alone: one changed line must not become a
//! whole-file diff.

use super::formatters::{CHECKS, Formatter, formatted, formatter};
use super::lint::file_kind;
use crate::project::Style;
use crate::util::git;
use std::collections::BTreeSet;
use std::path::Path;

/// Formatted as of HEAD, or new: formatting it now keeps the diff to what the agent changed.
fn was_formatted(root: &Path, argv: Formatter, file: &str) -> bool {
    let before = git(&["show", &format!("HEAD:{file}")], root);
    before.is_empty() || formatted(root, argv, file, &before).is_some_and(|f| f.trim() == before)
}

/// Format one file in place. True when it changed. Already formatted costs one run; a file
/// that needs it is first checked as of HEAD.
fn format_file(root: &Path, argv: Formatter, file: &str) -> bool {
    let path = root.join(file);
    let now = std::fs::read_to_string(&path).unwrap_or_default();
    let new = formatted(root, argv, file, &now)
        .filter(|new| *new != now && was_formatted(root, argv, file));
    new.is_some_and(|new| std::fs::write(&path, new).is_ok())
}

/// Format the files the agent just wrote; returns the ones that changed.
fn format_files(root: &Path, files: &[String]) -> Vec<String> {
    let style = Style::detect(root);
    let with_formatter = files
        .iter()
        .filter_map(|f| formatter(file_kind(f), &style).map(|argv| (f, argv)));
    with_formatter
        .filter(|(f, argv)| format_file(root, argv, f))
        .map(|(f, _)| f.clone())
        .collect()
}

/// When `enabled`, format the files and return the format checks the linters can skip.
pub fn format(root: &Path, files: &[String], enabled: bool) -> BTreeSet<&'static str> {
    enabled
        .then(|| format_files(root, files))
        .map_or_else(BTreeSet::new, |_| CHECKS.into())
}

#[cfg(test)]
#[path = "format_test.rs"]
mod tests;
