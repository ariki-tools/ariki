//! An opt-in push and CI gate for projects above their duplication ceiling.
pub(super) mod baseline;
mod changes;
mod metrics;
use crate::util::{OfflineGit, run_data};
use metrics::Metrics;
use serde::Deserialize;
use std::collections::BTreeMap;

use std::path::Path;

#[derive(Default, Deserialize)]
struct Report {
    metrics: Metrics,
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    locations: Vec<Location>,
}

#[derive(Deserialize)]
struct Location {
    file_path: String,
    start_line: usize,
    end_line: usize,
}

impl Report {
    fn by_file(self) -> BTreeMap<String, Vec<Location>> {
        let mut files = BTreeMap::<String, Vec<Location>>::new();
        for loc in self.groups.into_iter().flat_map(|group| group.locations) {
            let file = loc.file_path.strip_prefix("./").unwrap_or(&loc.file_path);
            files.entry(file.to_owned()).or_default().push(loc);
        }
        files
    }
}

fn invalid_group(group: &Group) -> bool {
    group.locations.len() < 2
        || group
            .locations
            .iter()
            .any(|l| l.file_path.is_empty() || l.start_line == 0 || l.end_line < l.start_line)
}

fn report(root: &Path) -> Result<Report, String> {
    let args = ["km", "dups", "--show-all", "--format", "json"];
    let out = run_data(&args, root, None, 300);
    if !out.ok() {
        return Err("Kimün failed or rejected the project budget. Check .kimun.toml and run km dups --show-all --format json.".into());
    }
    parse(&out.text)
}

fn parse(text: &str) -> Result<Report, String> {
    let report: Report = serde_json::from_str(text).map_err(|_| "Invalid km dups report. Use Kimün with duplicated_lines and total_code_lines (tested with 0.54.0).")?;
    if !report.metrics.consistent()
        || report.groups.iter().any(invalid_group)
        || report.groups.len() != report.metrics.duplicate_groups
    {
        return Err("Incomplete km dups report.".into());
    }
    Ok(report)
}

fn trend(root: &Path, base: &str, ratio: f64, limit: f64) -> Result<(), String> {
    if base == crate::ci::resolve_commit(root, "HEAD")? {
        return Err("Above the duplication limit, compare against a distinct base commit.".into());
    }
    let args = [
        "km",
        "dups",
        "--fail-on-increase",
        base,
        "--format",
        "short",
    ];
    if !run_data(&args, root, None, 300).ok() {
        return Err(format!(
            "Duplication exceeds {limit}% ({ratio:.3}%). Run km dups --fail-on-increase {base} --format short."
        ));
    }
    Ok(())
}

fn check(
    res: &mut crate::checks::Findings,
    root: &Path,
    base: &str,
    limit: f64,
) -> Result<(), String> {
    let git = OfflineGit::new(root)
        .map_err(|error| format!("Cannot verify duplication offline: {error}"))?;
    let current = baseline::current(&git)?;
    let head = &current.metrics;
    let before = baseline::measure(&git, base)?.metrics;
    res.note(head.summary(base, &before, limit));
    if head.ratio() > limit {
        trend(root, base, head.ratio(), limit)?;
    }
    let regression = head.regression(&before, limit);
    changes::changed_blocks(&git, base, current)?;
    regression
}

/// Kimün score checks absolute duplicate growth too. Compare it with the
/// same branch point even when the target subsequently removed duplicates.
pub(super) fn score_base(
    res: &mut crate::checks::Findings,
    root: &Path,
    target: &str,
    gate: &crate::config::Gate,
) -> String {
    if !gate.progressive_duplication && !gate.progressive_health() {
        return target.into();
    }
    let base = baseline::fork(root, target).unwrap_or_else(|reason| {
        res.fail(format!("[km health] {reason}"));
        target.to_owned()
    });
    if gate.progressive_duplication
        && let Err(reason) = check(res, root, &base, gate.max_dup_ratio)
    {
        res.fail(format!("[km dups] {reason}"));
    }
    base
}

#[cfg(test)]
#[path = "duplication_test.rs"]
mod tests;
