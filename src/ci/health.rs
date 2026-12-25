//! Report scanner coverage alongside the progressive health trends.
use super::Outcome;
use crate::{config::Config, gates, util::which};
use std::path::Path;
pub(super) fn health(root: &Path, cfg: &Config, base: &str) -> Outcome {
    // Security and mandatory documentation checks must run even without km.
    let res = gates::health(root, cfg, base);
    let mut notes: Vec<_> = res
        .notes
        .iter()
        .filter(|line| trend(line))
        .cloned()
        .collect();
    if !res.ok() {
        notes.extend(res.problems);
        Outcome::Failed(notes.join("\n"))
    } else if !which("km") {
        Outcome::Unavailable("km")
    } else if let Some(tool) = res.unavailable.first() {
        Outcome::Unavailable(tool)
    } else {
        summary(notes)
    }
}

fn trend(line: &str) -> bool {
    line.starts_with("[km dups] base ") || line.starts_with("[km score] base ")
}

fn summary(notes: Vec<String>) -> Outcome {
    if notes.is_empty() {
        Outcome::Passed
    } else {
        Outcome::Summary(notes.join("\n"))
    }
}
