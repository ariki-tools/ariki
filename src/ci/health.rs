//! Report scanner coverage alongside the duplication trend.
use super::Outcome;
use crate::{config::Config, gates, util::which};
use std::path::Path;
pub(super) fn health(root: &Path, cfg: &Config, base: &str) -> Outcome {
    // Security and mandatory documentation checks must run even without km.
    let res = gates::health(root, cfg, base);
    let summary = res.notes.iter().find(|s| s.starts_with("[km dups] base "));
    if !res.ok() {
        Outcome::Failed(
            summary
                .into_iter()
                .chain(&res.problems)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
        )
    } else if !which("km") {
        Outcome::Unavailable("km")
    } else if let Some(tool) = res.unavailable.first() {
        Outcome::Unavailable(tool)
    } else {
        summary.cloned().map_or(Outcome::Passed, Outcome::Summary)
    }
}
