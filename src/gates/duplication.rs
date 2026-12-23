//! An opt-in push and CI gate for projects above their duplication ceiling.
mod changes;
use crate::util::run;
use serde::Deserialize;
use std::collections::BTreeMap;

use std::path::Path;

#[derive(Deserialize)]
struct Report {
    metrics: Metrics,
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Metrics {
    duplication_percentage: f64,
    duplicate_groups: usize,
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
    let out = run(&["km", "dups", "--show-all", "--format", "json"], root, 300);
    if !out.ok() {
        return Err("Kimün failed or rejected the project budget. Check .kimun.toml and run km dups --show-all --format json.".into());
    }
    parse(&out.text)
}

fn parse(text: &str) -> Result<Report, String> {
    let report: Report = serde_json::from_str(text).map_err(|_| "Invalid km dups report.")?;
    if report.groups.iter().any(invalid_group)
        || report.groups.len() != report.metrics.duplicate_groups
        || !(0.0..=100.0).contains(&report.metrics.duplication_percentage)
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
    if !run(&args, root, 300).ok() {
        return Err(format!(
            "Duplication exceeds {limit}% ({ratio:.3}%). Run km dups --fail-on-increase {base} --format short."
        ));
    }
    Ok(())
}

fn check(root: &Path, base: &str, limit: f64) -> Result<(), String> {
    let base = crate::ci::resolve_commit(root, base)?;
    let current = report(root)?;
    let ratio = current.metrics.duplication_percentage;
    if ratio > limit {
        trend(root, &base, ratio, limit)?;
    }
    changes::changed_blocks(root, &base, current)
}

pub(super) fn enforce(res: &mut crate::checks::Findings, root: &Path, base: &str, limit: f64) {
    if let Err(reason) = check(root, base, limit) {
        res.fail(format!("[km dups] {reason}"));
    }
}

#[cfg(test)]
#[path = "duplication_test.rs"]
mod tests;
